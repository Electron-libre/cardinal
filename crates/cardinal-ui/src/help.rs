//! The help line under the panels (SUA-15): `: commands`, the moves and `q`, `i` on an issue of the queue, `n` while
//! the issue `next-issue` offers is not selected (a move, the one key of the line that acts whatever the selection),
//! then the keys of the tasks that would act on what is selected in the read shown, so the user never reads a key
//! that would only be refused; the other keys that act whatever the selection are in the palette (SUP-1), which lists
//! them all. The keys still refuse on their own when pressed out of context (a read may have changed the project
//! since): the line is a hint, never the guard.

use crate::keys::{Action, Focus, Row, Selection};
use crate::screen::View;
use crate::source::{MergeBack, State, Taken};

/// The keys of the help line that always work.
const ALWAYS: &str = ": commands  ↑↓ select  tab panel  q quit";

/// The actions of the keys that act on what is selected, the only ones the help line lists besides `ALWAYS`.
const OF_THE_SELECTION: [Action; 8] = [
    Action::Summary,
    Action::Next,
    Action::Start,
    Action::Merge,
    Action::Review,
    Action::OpenPr,
    Action::End,
    Action::Cut,
];

/// The keys of the tasks that would act in a read (SUA-1, SUM-1, SUR-1, SUO-1, SUA-4, SUA-16, SUA-23, SUE-1, SUE-2).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Keys {
    /// For each row of the queue: whether `s` would start its issue (SUA-1), never on a milestone.
    pub start: Vec<bool>,
    /// For each row of the queue: whether `f` would merge its issue (SUM-1): `merge pending`, and, unless the project
    /// merges back locally, its pull request `merged` (SUM-6) or, in zellij, open and ready to merge or in conflict
    /// (SUM-7); never on a milestone.
    pub merge: Vec<bool>,
    /// For each row of the queue: whether `w` would start the review of its pull request, in zellij one `merge
    /// pending` whose pull request reads `open` (SUR-1).
    pub review: Vec<bool>,
    /// For each row of the queue: whether `u` would open its pull request, one `merge pending` with no pull request
    /// read or only a closed one (SUO-1).
    pub open_pr: Vec<bool>,
    /// For each row of the queue: whether `c` would cut its milestone, in zellij one `shaped` or `idea` (SUA-19).
    pub cut: Vec<bool>,
    /// The issues the screen pulls by itself (SUM-8): `merge pending`, their pull request read `merged`, the project
    /// merging back by pull request; in the order of the queue.
    pub pulled: Vec<String>,
    /// The pull requests the screen rebases by itself (SUM-10): of an issue `merge pending`, read `open` and
    /// `conflicting`, the project merging back by pull request; each as its stem and its head, in the order of the
    /// queue.
    pub rebased: Vec<(String, String)>,
    /// For each worktree, in the order of its panel: whether its row reads `merged`, so `e` would end it (SUE-1).
    pub merged: Vec<bool>,
    /// Whether `v` would start the release: in zellij, a milestone awaits its release (SUA-4).
    pub release: bool,
    /// Whether `p` would start the review of the priorities: in zellij, the queue lists an open issue (SUA-16).
    pub prioritize: bool,
    /// Whether `a` would start the audit of the code: in zellij (SUA-23).
    pub audit: bool,
}

impl Keys {
    /// The keys of `state` for the rows `rows` of its queue, a session starting here when `zellij`: in a zellij session (SUA-15), or
    /// in the background mode (SUB-15).
    pub fn of(state: &State, rows: &[Row], zellij: bool) -> Self {
        let issues = state.queue.as_ref().map_or(&[][..], |q| &q.issues[..]);
        let issue = |row: &Row| match row {
            Row::Issue(stem) => issues.iter().find(|i| &i.stem == stem),
            Row::Milestone(_) => None,
        };
        let start = |stem| {
            issue(stem).is_some_and(|i| {
                let free = match &i.taken {
                    None => true,
                    Some(Taken::Claim { state, alive, .. }) => state == "working" && !alive,
                    Some(Taken::Branch { .. }) => false,
                };
                zellij && i.state == "ready" && free
            })
        };
        let pending = |stem| {
            issue(stem).is_some_and(|i| {
                matches!(&i.taken, Some(Taken::Claim { state, .. }) if state == "merge pending")
            })
        };
        let merge_back = state.queue.as_ref().map(|q| &q.merge_back);
        // in pull-request mode `f` pulls a trunk whose pull request was merged on the host (SUM-6), or starts in zellij
        // the merge of one ready to merge or in conflict with its base (SUM-7)
        let merge = |row| {
            pending(row)
                && match merge_back {
                    Ok(MergeBack::Local) => true,
                    Ok(MergeBack::PullRequest) => issue(row).is_some_and(|i| {
                        i.pull.as_ref().is_some_and(|p| {
                            p.state == "merged" || (zellij && p.merges_in_a_session())
                        })
                    }),
                    _ => false,
                }
        };
        let review = |row| {
            zellij
                && pending(row)
                && issue(row).is_some_and(|i| i.pull.as_ref().is_some_and(|p| p.state == "open"))
        };
        let open_pr = |row| {
            pending(row)
                && issue(row).is_some_and(|i| i.pull.as_ref().is_none_or(|p| p.state == "closed"))
        };
        Self {
            start: rows.iter().map(start).collect(),
            merge: rows.iter().map(merge).collect(),
            review: rows.iter().map(review).collect(),
            open_pr: rows.iter().map(open_pr).collect(),
            cut: rows.iter().map(|r| zellij && cuttable(state, r)).collect(),
            pulled: match merge_back {
                Ok(MergeBack::PullRequest) => issues
                    .iter()
                    .filter(|i| {
                        matches!(&i.taken, Some(Taken::Claim { state, .. }) if state == "merge pending")
                            && i.pull.as_ref().is_some_and(|p| p.state == "merged")
                    })
                    .map(|i| i.stem.clone())
                    .collect(),
                _ => Vec::new(),
            },
            rebased: match merge_back {
                Ok(MergeBack::PullRequest) => issues
                    .iter()
                    .filter(|i| {
                        matches!(&i.taken, Some(Taken::Claim { state, .. }) if state == "merge pending")
                    })
                    .filter_map(|i| {
                        let p = i.pull.as_ref().filter(|p| p.open_in_conflict())?;
                        Some((i.stem.clone(), p.head.clone()))
                    })
                    .collect(),
                _ => Vec::new(),
            },
            merged: state
                .worktrees
                .as_ref()
                .map_or_else(|_| Vec::new(), |ws| ws.iter().map(|w| w.merged).collect()),
            release: zellij
                && state
                    .milestones
                    .as_ref()
                    .is_ok_and(|m| m.list.iter().any(|m| m.awaits_release)),
            prioritize: zellij && !issues.is_empty(),
            audit: zellij,
        }
    }
}

/// Whether `row` is the heading of a milestone of `state` that `c` would cut: `shaped` or `idea` (SUA-19).
fn cuttable(state: &State, row: &Row) -> bool {
    let Row::Milestone(name) = row else {
        return false;
    };
    state.milestones.as_ref().is_ok_and(|ms| {
        ms.list
            .iter()
            .any(|m| &m.name == name && matches!(m.state.as_deref(), Some("shaped" | "idea")))
    })
}

/// The commands that would act in `v` with `sel` selected, each its label (its key, a space and its name) and its
/// action, in the order of SUA-15: `i summary` with the selection on an issue or a milestone of the queue (SUQ-6),
/// `o open` and `O edit` on a row of the queue whose document the read found, a task running or not (SUD-3), `n next` while
/// the issue `next-issue` offers is not selected (STU-36), then the keys of the tasks that would act, none while one
/// runs (`busy`, SUA-6); the help line and the palette (SUP-1) read them.
pub(crate) fn offered(v: &View, sel: Selection, busy: bool) -> Vec<(&'static str, Action)> {
    let at = |flags: &[bool], i: usize| flags.get(i).copied().unwrap_or(false);
    let keys = &v.keys;
    let queue = sel.focus == Focus::Queue;
    let summary = crate::summary::selected(v, sel).is_some();
    let next = v.next_row().is_some_and(|row| !(queue && row == sel.row));
    let tasks = [
        (queue && at(&keys.start, sel.row), "s start", Action::Start),
        (queue && at(&keys.merge, sel.row), "f merge", Action::Merge),
        (
            queue && at(&keys.review, sel.row),
            "w review",
            Action::Review,
        ),
        (
            queue && at(&keys.open_pr, sel.row),
            "u pull request",
            Action::OpenPr,
        ),
        (
            !queue && at(&keys.merged, sel.worktree),
            "e end",
            Action::End,
        ),
        (queue && at(&keys.cut, sel.row), "c cut", Action::Cut),
        (
            keys.merged.contains(&true),
            "E end merged",
            Action::EndMerged,
        ),
        (keys.release, "v release", Action::Release),
        (keys.prioritize, "p prioritize", Action::Prioritize),
        (keys.audit, "a audit", Action::Audit),
    ];
    let document = queue && v.documents.get(sel.row).is_some_and(Result::is_ok);
    [
        (summary, "i summary", Action::Summary),
        (document, "o open", Action::Open),
        (document, "O edit", Action::Edit),
        (next, "n next", Action::Next),
    ]
    .into_iter()
    .chain(
        tasks
            .into_iter()
            .map(|(on, label, a)| (on && !busy, label, a)),
    )
    .filter(|(on, _, _)| *on)
    .map(|(_, label, a)| (label, a))
    .collect()
}

/// The help line of the panels of `v` with `sel` selected, a task running when `busy` (SUA-15).
pub(crate) fn line(v: &View, sel: Selection, busy: bool) -> String {
    std::iter::once(ALWAYS)
        .chain(
            offered(v, sel, busy)
                .into_iter()
                .filter(|(_, a)| OF_THE_SELECTION.contains(a))
                .map(|(label, _)| label),
        )
        .collect::<Vec<_>>()
        .join("  ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::tests::view;

    fn on(focus: Focus, row: usize, worktree: usize) -> Selection {
        Selection {
            focus,
            row,
            worktree,
        }
    }

    // spec: SUA-15 (internal: the selection moves only in a screen that needs a real terminal)
    #[test]
    fn the_line_follows_the_selection_across_the_panels() {
        let mut v = view(
            &["a", "b"],
            &[
                ("/main", Some("trunk")),
                ("/ws", Some("b")),
                ("/x", Some("x")),
            ],
        );
        v.keys = Keys {
            start: vec![true, false],
            merge: vec![false, true],
            review: Vec::new(),
            open_pr: Vec::new(),
            cut: Vec::new(),
            pulled: Vec::new(),
            rebased: Vec::new(),
            merged: vec![false, true, false],
            release: false,
            prioritize: false,
            audit: false,
        };
        let always = ": commands  ↑↓ select  tab panel  q quit";
        assert_eq!(
            line(&v, on(Focus::Queue, 0, 0), false),
            format!("{always}  i summary  s start")
        );
        assert_eq!(
            line(&v, on(Focus::Queue, 1, 0), false),
            format!("{always}  i summary  f merge")
        );
        assert_eq!(
            line(&v, on(Focus::Worktrees, 0, 1), false),
            format!("{always}  e end")
        );
        assert_eq!(line(&v, on(Focus::Worktrees, 0, 2), false), always);
        v.keys.release = true;
        v.keys.merged = vec![false; 3];
        assert_eq!(line(&v, on(Focus::Worktrees, 0, 0), false), always);
        v.keys.prioritize = true;
        v.keys.audit = true;
        assert_eq!(line(&v, on(Focus::Worktrees, 0, 0), false), always);
    }

    // spec: SUA-H7 (internal: `Tab` and the arrows move the selection only in a screen that needs a real terminal)
    #[test]
    fn tab_to_the_merged_worktree_offers_its_end() {
        use crate::keys::Action;
        let mut v = view(&["foo"], &[("/main", Some("trunk")), ("/bar", Some("bar"))]);
        v.keys = Keys {
            start: vec![false],
            merge: vec![true],
            review: Vec::new(),
            open_pr: Vec::new(),
            cut: Vec::new(),
            pulled: Vec::new(),
            rebased: Vec::new(),
            merged: vec![false, true],
            release: false,
            prioritize: false,
            audit: false,
        };
        let mut sel = Selection::default();
        assert_eq!(
            line(&v, sel, false),
            ": commands  ↑↓ select  tab panel  q quit  i summary  f merge"
        );
        sel.apply(&Action::Switch, &v);
        sel.apply(&Action::Down, &v);
        assert_eq!(
            line(&v, sel, false),
            ": commands  ↑↓ select  tab panel  q quit  e end"
        );
    }

    // spec: SUA-15 (internal: the selection rests on a milestone only in a screen that needs a real terminal)
    #[test]
    fn a_milestone_to_cut_offers_c() {
        let mut v = view(&["foo"], &[]);
        v.rows.insert(0, Row::Milestone("Two".to_string()));
        let two = crate::summary::Summary {
            title: "Two".to_string(),
            text: "state: shaped\nno goal\nno why".to_string(),
        };
        v.summaries.insert(0, Some(two));
        v.keys = Keys {
            start: vec![false, true],
            merge: vec![false, false],
            review: Vec::new(),
            open_pr: Vec::new(),
            cut: vec![true, false],
            ..Keys::default()
        };
        let always = ": commands  ↑↓ select  tab panel  q quit";
        assert_eq!(
            line(&v, on(Focus::Queue, 0, 0), false),
            format!("{always}  i summary  c cut")
        );
        assert_eq!(
            line(&v, on(Focus::Queue, 0, 0), true),
            format!("{always}  i summary"),
            "a task runs"
        );
        assert_eq!(
            line(&v, on(Focus::Queue, 1, 0), false),
            format!("{always}  i summary  s start")
        );
    }

    // spec: SUA-15 (internal: the milestones are read from a roadmap, on its data rather than a repository)
    #[test]
    fn only_a_shaped_or_idea_milestone_in_zellij_is_cut() {
        use crate::source::{Milestone, Milestones};
        let m = |name: &str, state: &str| Milestone {
            name: name.to_string(),
            state: Some(state.to_string()),
            on_hold: None,
            goal: None,
            why: None,
            document: None,
            open: 0,
            listed: 0,
            awaits_release: false,
            proposed: None,
        };
        let s = State {
            milestones: Ok(Milestones {
                list: vec![
                    m("One", "in issues"),
                    m("Two", "idea"),
                    m("Three", "shaped"),
                ],
                release_error: None,
            }),
            queue: Ok(crate::source::Queue::default()),
            worktrees: Ok(Vec::new()),
            measure: Vec::new(),
            measuring: false,
            measure_error: None,
            charts: crate::charts::charts(None),
            issues: crate::timeline::Timeline::default(),
            limits: String::new(),
        };
        let rows: Vec<Row> = ["One", "Two", "Three", "Ghost"]
            .iter()
            .map(|n| Row::Milestone((*n).to_string()))
            .collect();
        assert_eq!(Keys::of(&s, &rows, true).cut, [false, true, true, false]);
        assert_eq!(Keys::of(&s, &rows, false).cut, [false; 4], "outside zellij");
    }

    /// The issue `b` taken `merge pending`, its pull request `#3` in the state `state` when `pull`, its pipeline
    /// pending.
    fn pending(state: &'static str, pull: bool) -> crate::source::Issue {
        crate::source::Issue {
            stem: "b".into(),
            title: None,
            goal: None,
            priority: None,
            state: "ready".into(),
            milestone: None,
            depends_on: Vec::new(),
            taken: Some(Taken::Claim {
                state: "merge pending".into(),
                worktree: "/w".into(),
                branch: "b".into(),
                alive: false,
            }),
            tab: false,
            asleep: None,
            pull: pull.then_some(crate::pulls::Pull {
                number: 3,
                state,
                url: String::new(),
                pipeline: crate::pulls::Pipeline::Pending,
                ..Default::default()
            }),
        }
    }

    /// A read whose queue holds `issue`, in pull-request mode.
    fn read_of(issue: crate::source::Issue) -> State {
        use crate::source::{Milestones, Queue};
        State {
            milestones: Ok(Milestones::default()),
            queue: Ok(Queue {
                next: None,
                issues: vec![issue],
                problems: Vec::new(),
                merge_back: crate::source::MergeBack::PullRequest,
            }),
            worktrees: Ok(Vec::new()),
            measure: Vec::new(),
            measuring: false,
            measure_error: None,
            charts: crate::charts::charts(None),
            issues: crate::timeline::Timeline::default(),
            limits: String::new(),
        }
    }

    // spec: SUR-1, SUO-1, SUA-15 (internal: a pull request merged or not read, on the data of a read rather than a host)
    #[test]
    fn w_reviews_only_an_open_pull_request_in_zellij_and_u_opens_one_where_none_is_open_or_merged()
    {
        let state = read_of;
        let rows = [Row::Issue("b".to_string())];
        let review = |issue, zellij| Keys::of(&state(issue), &rows, zellij).review;
        assert_eq!(review(pending("open", true), true), [true]);
        assert_eq!(review(pending("merged", true), true), [false]);
        assert_eq!(
            review(pending("open", true), false),
            [false],
            "outside zellij"
        );
        assert_eq!(
            review(pending("open", false), true),
            [false],
            "no pull request read"
        );
        let open_pr = |issue| Keys::of(&state(issue), &rows, false).open_pr;
        assert_eq!(open_pr(pending("open", false)), [true], "none read");
        assert_eq!(open_pr(pending("closed", true)), [true]);
        assert_eq!(open_pr(pending("open", true)), [false]);
        assert_eq!(open_pr(pending("merged", true)), [false]);
        let mut ready = pending("open", false);
        ready.taken = None;
        assert_eq!(open_pr(ready), [false], "not merge pending");
    }

    // spec: SUA-15, SUM-6, SUM-7, SUM-8, SUM-10 (internal: a pull request merged, ready or not, on the data of a read rather than a host)
    #[test]
    fn f_pulls_a_merged_pull_request_and_starts_the_merge_of_a_ready_one_in_zellij() {
        let state = read_of;
        let rows = [Row::Issue("b".to_string())];
        let merge = |issue, merge_back| {
            let mut s = state(issue);
            if let Ok(q) = s.queue.as_mut() {
                q.merge_back = merge_back;
            }
            Keys::of(&s, &rows, false).merge
        };
        for (pull, read) in [("open", true), ("closed", true), ("open", false)] {
            assert_eq!(merge(pending(pull, read), MergeBack::Local), [true]);
            assert_eq!(
                merge(pending(pull, read), MergeBack::PullRequest),
                [false],
                "{pull} {read}"
            );
        }
        assert_eq!(
            merge(pending("merged", true), MergeBack::PullRequest),
            [true]
        );
        // an open pull request ready to merge starts its merge in a tab, in zellij only (SUM-7)
        let ready = || {
            let mut issue = pending("open", true);
            if let Some(pull) = issue.pull.as_mut() {
                pull.pipeline = crate::pulls::Pipeline::Passed;
            }
            issue
        };
        let merge_in = |issue, zellij| {
            let mut s = state(issue);
            if let Ok(q) = s.queue.as_mut() {
                q.merge_back = MergeBack::PullRequest;
            }
            Keys::of(&s, &rows, zellij).merge
        };
        assert_eq!(merge_in(ready(), true), [true]);
        assert_eq!(merge_in(ready(), false), [false], "outside zellij");
        assert_eq!(merge_in(pending("open", true), true), [false], "pending");
        // one in conflict with its base, whatever its pipeline: the skill settles it (SUM-7)
        let mut conflicting = pending("open", true);
        if let Some(pull) = conflicting.pull.as_mut() {
            pull.conflicting = true;
        }
        assert_eq!(merge_in(conflicting, true), [true], "conflicting");
        // the screen pulls by itself only a merged pull request, in pull-request mode (SUM-8)
        let pulled = |issue, merge_back| {
            let mut s = state(issue);
            if let Ok(q) = s.queue.as_mut() {
                q.merge_back = merge_back;
            }
            Keys::of(&s, &rows, false).pulled
        };
        assert_eq!(
            pulled(pending("merged", true), MergeBack::PullRequest),
            ["b"]
        );
        assert_eq!(
            pulled(pending("merged", true), MergeBack::Local),
            Vec::<String>::new()
        );
        assert_eq!(
            pulled(ready(), MergeBack::PullRequest),
            Vec::<String>::new()
        );
        // the screen rebases by itself a pull request open in conflict, in pull-request mode (SUM-10)
        let rebased = |merge_back| {
            let mut issue = pending("open", true);
            if let Some(pull) = issue.pull.as_mut() {
                pull.conflicting = true;
                pull.head = "h1".to_string();
            }
            let mut s = state(issue);
            if let Ok(q) = s.queue.as_mut() {
                q.merge_back = merge_back;
            }
            Keys::of(&s, &rows, false).rebased
        };
        assert_eq!(
            rebased(MergeBack::PullRequest),
            [("b".to_string(), "h1".to_string())]
        );
        let none: Vec<(String, String)> = Vec::new();
        assert_eq!(rebased(MergeBack::Local), none);
        assert_eq!(Keys::of(&state(ready()), &rows, false).rebased, none);
        assert_eq!(merge(pending("merged", true), MergeBack::Local), [true]);
        assert_eq!(
            merge(pending("merged", true), MergeBack::Unknown(None)),
            [false]
        );
    }

    // spec: SUA-15 (internal: a task runs only in a screen that needs a real terminal)
    #[test]
    fn no_key_of_a_task_while_one_runs() {
        let mut v = view(&["foo"], &[("/main", Some("trunk")), ("/bar", Some("bar"))]);
        v.keys = Keys {
            start: vec![true],
            merge: vec![true],
            review: vec![true],
            open_pr: vec![true],
            cut: Vec::new(),
            pulled: Vec::new(),
            rebased: Vec::new(),
            merged: vec![false, true],
            release: true,
            prioritize: true,
            audit: true,
        };
        assert_eq!(
            line(&v, Selection::default(), true),
            ": commands  ↑↓ select  tab panel  q quit  i summary"
        );
        assert_eq!(
            line(&v, Selection::default(), false),
            ": commands  ↑↓ select  tab panel  q quit  i summary  s start  f merge  w review  u pull request"
        );
    }

    // spec: SUA-15 (internal: an empty or failed panel, which a read past the selection leaves)
    #[test]
    fn an_empty_read_offers_only_the_keys_that_always_work() {
        let v = view(&[], &[]);
        let always = ": commands  ↑↓ select  tab panel  q quit";
        assert_eq!(line(&v, on(Focus::Queue, 3, 0), false), always);
        assert_eq!(line(&v, on(Focus::Worktrees, 0, 5), false), always);
    }

    // spec: SUP-1 (internal: the keys that act whatever the selection are in the palette, which `--print` never shows)
    #[test]
    fn the_keys_of_the_whole_project_follow_the_read_and_zellij() {
        use crate::source::{Milestone, Milestones, Queue, State, Worktree};
        let worktree = |merged| Worktree {
            path: "/w".into(),
            branch: Some("w".into()),
            session: None,
            merged,
            locked: false,
        };
        let milestone = || Milestone {
            name: "New".into(),
            state: Some("done".into()),
            on_hold: None,
            goal: None,
            why: None,
            document: None,
            open: 0,
            listed: 1,
            awaits_release: true,
            proposed: None,
        };
        let state = |issues: Vec<crate::source::Issue>| State {
            milestones: Ok(Milestones {
                list: vec![milestone()],
                release_error: None,
            }),
            queue: Ok(Queue {
                next: None,
                issues,
                problems: Vec::new(),
                merge_back: crate::source::MergeBack::PullRequest,
            }),
            worktrees: Ok(vec![worktree(false), worktree(true)]),
            measure: Vec::new(),
            measuring: false,
            measure_error: None,
            charts: crate::charts::charts(None),
            issues: crate::timeline::Timeline::default(),
            limits: String::new(),
        };
        let issue = crate::source::Issue {
            stem: "a".into(),
            title: None,
            goal: None,
            priority: None,
            state: "ready".into(),
            milestone: None,
            depends_on: Vec::new(),
            taken: None,
            tab: false,
            asleep: None,
            pull: None,
        };
        let rows = [
            Row::Milestone("One".to_string()),
            Row::Issue("a".to_string()),
        ];
        let k = Keys::of(&state(vec![issue]), &rows, true);
        assert_eq!(
            (k.release, k.prioritize, k.audit, k.merged),
            (true, true, true, vec![false, true])
        );
        assert_eq!(k.start, [false, true], "never on a milestone");
        let k = Keys::of(&state(Vec::new()), &[], true);
        assert_eq!(
            (k.release, k.prioritize),
            (true, false),
            "no open issue to prioritize"
        );
        let k = Keys::of(&state(Vec::new()), &[], false);
        assert_eq!(
            (k.release, k.prioritize, k.audit),
            (false, false, false),
            "outside zellij"
        );
    }

    // spec: SUA-15 (internal: the selection moves only in a screen that needs a real terminal)
    #[test]
    fn the_line_offers_n_next_until_its_issue_is_selected() {
        let mut v = view(&["a", "b"], &[("/main", Some("trunk"))]);
        v.next = Some("b".to_string());
        let always = ": commands  ↑↓ select  tab panel  q quit";
        assert_eq!(
            line(&v, on(Focus::Queue, 0, 0), false),
            format!("{always}  i summary  n next")
        );
        assert_eq!(
            line(&v, on(Focus::Worktrees, 0, 0), true),
            format!("{always}  n next"),
            "a task running or not"
        );
        assert_eq!(
            line(&v, on(Focus::Queue, 1, 0), false),
            format!("{always}  i summary")
        );
        v.next = None;
        assert_eq!(line(&v, on(Focus::Worktrees, 0, 0), false), always);
    }
}
