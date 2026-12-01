//! The pull of an issue whose pull request was merged on the host, started by the screen itself (SUM-8): at a read
//! that shows one while no task runs, the task of `f` on it, the pull of SUM-5 then the end of SUE-1, at most once per
//! issue in a run of the screen, so a refusal (a dirty main worktree) is shown once and never retried in a loop.

use std::collections::HashSet;

use crate::keys::Task;
use crate::screen::View;

/// The issues the screen already pulled by itself in this run.
#[derive(Default)]
pub struct PullByItself {
    tried: HashSet<String>,
}

impl PullByItself {
    /// The task `job` the user started in the read `view`: an issue they pull with `f`, its pull request read merged,
    /// is not pulled again by itself, as a read that started before their pull ended still shows it merged (SUM-8);
    /// one whose `f` only starts the merge of its pull request (SUM-7) is still pulled once merged.
    pub fn pressed(
        &mut self,
        job: (Task, String, String),
        view: Option<&View>,
    ) -> (Task, String, String) {
        let pulled = view.is_some_and(|v| v.keys.pulled.contains(&job.2));
        if job.0 == Task::Merge && pulled {
            self.tried.insert(job.2.clone());
        }
        job
    }

    /// The task to start at the read `view` (see [`Self::next`]).
    pub fn at_read(&mut self, view: Option<&View>, busy: bool) -> Option<(Task, String, String)> {
        self.next(view.map(|v| &v.keys.pulled[..]), busy)
    }

    /// The task to start at a read whose issues to pull are `pulled` (`Keys::pulled`, SUM-8), none before the first
    /// read, while a task runs when `busy`: the first issue not tried yet, then tried, with the line of the status
    /// line while it runs.
    fn next(&mut self, pulled: Option<&[String]>, busy: bool) -> Option<(Task, String, String)> {
        if busy {
            return None;
        }
        let stem = pulled?.iter().find(|s| !self.tried.contains(*s))?.clone();
        self.tried.insert(stem.clone());
        Some((Task::Merge, format!("pulling {stem}…"), stem))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the pull and the end it starts are those of `f`, proven by SUM-H4
    // spec: SUM-8, SUM-H5 (internal: the loop of the screen needs a real terminal)
    #[test]
    fn a_merged_pull_request_is_pulled_once_by_itself_one_issue_per_read_never_during_a_task() {
        let mut pull = PullByItself::default();
        let pulled = ["a".to_string(), "b".to_string()];
        assert_eq!(pull.next(Some(&pulled), true), None, "a task runs");
        assert_eq!(
            pull.next(Some(&pulled), false),
            Some((Task::Merge, "pulling a…".to_string(), "a".to_string()))
        );
        assert_eq!(
            pull.next(Some(&pulled), false),
            Some((Task::Merge, "pulling b…".to_string(), "b".to_string())),
            "the next read pulls the next issue"
        );
        assert_eq!(pull.next(Some(&pulled), false), None, "each issue once");
        assert_eq!(pull.next(Some(&[]), false), None);
        assert_eq!(pull.next(None, false), None, "before the first read");
        // an issue the user pulled with `f` is not pulled again by a read that started before it ended
        let mut pull = PullByItself::default();
        let pressed = (Task::Merge, "merging a…".to_string(), "a".to_string());
        let mut v = crate::keys::tests::view(&["a", "b"], &[]);
        v.keys.pulled = pulled.to_vec();
        assert_eq!(pull.pressed(pressed.clone(), Some(&v)), pressed);
        assert_eq!(
            pull.next(Some(&pulled), false).map(|t| t.2),
            Some("b".to_string())
        );
        // one whose `f` only started the merge of its pull request is pulled once merged (SUM-7)
        let mut pull = PullByItself::default();
        v.keys.pulled = Vec::new();
        pull.pressed(pressed, Some(&v));
        assert_eq!(
            pull.next(Some(&pulled), false).map(|t| t.2),
            Some("a".to_string())
        );
    }
}
