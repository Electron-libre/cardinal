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

    // spec: SUM-8 (internal: the loop of the screen needs a real terminal)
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
    }
}
