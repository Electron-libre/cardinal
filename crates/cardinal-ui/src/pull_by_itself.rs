//! The tasks the screen starts by itself (SUM-8, SUM-10): at a read that shows one while no task runs, the task of `f`
//! on an issue whose pull request was merged on the host, the pull of SUM-5 then the end of SUE-1, at most once per
//! issue in a run of the screen, so a refusal (a dirty main worktree) is shown once and never retried in a loop; then
//! the rebase of SUM-9 on one whose pull request is in conflict with its base, at most once per head of that pull
//! request, so a conflict the tool cannot settle is shown once and a head pushed since is rebased again.

use std::collections::HashSet;

use crate::keys::Task;
use crate::screen::View;

/// What a read asks the screen to do by itself: the issues to pull (`Keys::pulled`) and the pull requests to rebase,
/// each as its stem and its head (`Keys::rebased`).
type ByItself<'a> = (&'a [String], &'a [(String, String)]);

/// The issues the screen already pulled by itself in this run, and the heads of pull requests it already rebased.
#[derive(Default)]
pub struct PullByItself {
    tried: HashSet<String>,
    rebased: HashSet<(String, String)>,
}

impl PullByItself {
    /// The task `job` the user started in the read `view`: an issue they pull with `f`, its pull request read merged,
    /// is not pulled again by itself, as a read that started before their pull ended still shows it merged (SUM-8);
    /// one whose `f` only starts the merge of its pull request (SUM-7) is still pulled once merged; one whose `f`
    /// starts the merge of a pull request in conflict leaves that head to the skill (SUM-10).
    pub fn pressed(
        &mut self,
        job: (Task, String, String),
        view: Option<&View>,
    ) -> (Task, String, String) {
        if job.0 == Task::Merge {
            if let Some(v) = view {
                if v.keys.pulled.contains(&job.2) {
                    self.tried.insert(job.2.clone());
                }
                self.rebased
                    .extend(v.keys.rebased.iter().filter(|(s, _)| *s == job.2).cloned());
            }
        }
        job
    }

    /// The task to start at the read `view` (see [`Self::next`]).
    pub fn at_read(&mut self, view: Option<&View>, busy: bool) -> Option<(Task, String, String)> {
        self.next(
            view.map(|v| (&v.keys.pulled[..], &v.keys.rebased[..])),
            busy,
        )
    }

    /// The task to start at a read whose issues to pull are `pulled` (`Keys::pulled`, SUM-8) and pull requests to
    /// rebase `rebased` (`Keys::rebased`, SUM-10), none before the first read, while a task runs when `busy`: the
    /// first issue not pulled yet, else the first head not rebased yet, then tried, with the line of the status line
    /// while it runs.
    fn next(&mut self, read: Option<ByItself<'_>>, busy: bool) -> Option<(Task, String, String)> {
        if busy {
            return None;
        }
        let (pulled, rebased) = read?;
        if let Some(stem) = pulled.iter().find(|s| !self.tried.contains(*s)) {
            self.tried.insert(stem.clone());
            return Some((Task::Merge, format!("pulling {stem}…"), stem.clone()));
        }
        let head = rebased.iter().find(|h| !self.rebased.contains(*h))?.clone();
        let stem = head.0.clone();
        self.rebased.insert(head);
        Some((Task::Rebase, format!("rebasing {stem}…"), stem))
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
        assert_eq!(pull.next(Some((&pulled, &[])), true), None, "a task runs");
        assert_eq!(
            pull.next(Some((&pulled, &[])), false),
            Some((Task::Merge, "pulling a…".to_string(), "a".to_string()))
        );
        assert_eq!(
            pull.next(Some((&pulled, &[])), false),
            Some((Task::Merge, "pulling b…".to_string(), "b".to_string())),
            "the next read pulls the next issue"
        );
        assert_eq!(
            pull.next(Some((&pulled, &[])), false),
            None,
            "each issue once"
        );
        assert_eq!(pull.next(Some((&[], &[])), false), None);
        assert_eq!(pull.next(None, false), None, "before the first read");
        // an issue the user pulled with `f` is not pulled again by a read that started before it ended
        let mut pull = PullByItself::default();
        let pressed = (Task::Merge, "merging a…".to_string(), "a".to_string());
        let mut v = crate::keys::tests::view(&["a", "b"], &[]);
        v.keys.pulled = pulled.to_vec();
        assert_eq!(pull.pressed(pressed.clone(), Some(&v)), pressed);
        assert_eq!(
            pull.next(Some((&pulled, &[])), false).map(|t| t.2),
            Some("b".to_string())
        );
        // one whose `f` only started the merge of its pull request is pulled once merged (SUM-7)
        let mut pull = PullByItself::default();
        v.keys.pulled = Vec::new();
        pull.pressed(pressed, Some(&v));
        assert_eq!(
            pull.next(Some((&pulled, &[])), false).map(|t| t.2),
            Some("a".to_string())
        );
    }

    // the rebase it starts is that of `--rebase`, proven by tests/rebase_pr.rs
    // spec: SUM-10, SUM-H6 (internal: the loop of the screen needs a real terminal)
    #[test]
    fn a_conflicting_pull_request_is_rebased_once_per_head_after_the_pulls_never_during_a_task() {
        let head = |stem: &str, head: &str| (stem.to_string(), head.to_string());
        let mut by_itself = PullByItself::default();
        let pulled = ["a".to_string()];
        let rebased = [head("b", "h1"), head("c", "h1")];
        assert_eq!(
            by_itself.next(Some((&pulled, &rebased)), true),
            None,
            "a task runs"
        );
        assert_eq!(
            by_itself
                .next(Some((&pulled, &rebased)), false)
                .map(|t| t.0),
            Some(Task::Merge),
            "the pull goes first"
        );
        assert_eq!(
            by_itself.next(Some((&pulled, &rebased)), false),
            Some((Task::Rebase, "rebasing b…".to_string(), "b".to_string()))
        );
        assert_eq!(
            by_itself
                .next(Some((&pulled, &rebased)), false)
                .map(|t| t.2),
            Some("c".to_string()),
            "one task per read"
        );
        assert_eq!(
            by_itself.next(Some((&pulled, &rebased)), false),
            None,
            "each head once"
        );
        // pushed, then in conflict again after another merge: a new head is rebased again
        let again = [head("b", "h2")];
        assert_eq!(
            by_itself.next(Some((&[], &again)), false).map(|t| t.2),
            Some("b".to_string())
        );
        // an issue whose `f` started the merge skill on its conflict is left to that skill
        let mut by_itself = PullByItself::default();
        let mut v = crate::keys::tests::view(&["b"], &[]);
        v.keys.rebased = vec![head("b", "h1")];
        let pressed = (Task::Merge, "merging b…".to_string(), "b".to_string());
        by_itself.pressed(pressed, Some(&v));
        assert_eq!(by_itself.at_read(Some(&v), false), None);
    }
}
