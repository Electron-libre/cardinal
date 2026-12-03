use super::*;

fn lines(list: &[&str]) -> Vec<String> {
    list.iter().map(|l| (*l).to_string()).collect()
}

// spec: STU-17, STU-19 (internal: a running measure is seen only in the terminal, never by `--print`)
#[test]
fn a_running_measure_heads_the_panel_above_the_last_one() {
    let last = lines(&["measured 09:05", "by revision:"]);
    assert_eq!(
        measures(&last, true, None).lines,
        lines(&["measuring…  last measured 09:05", "by revision:"])
    );
    let none = lines(&["No measure yet."]);
    assert_eq!(measures(&none, true, None).lines, lines(&["measuring…"]));
    assert_eq!(measures(&none, false, None).lines, none);
    let failed = measures(&last, false, Some("session-metrics: exit 3"));
    assert!(failed.failed);
    assert_eq!(failed.lines[0], "session-metrics: exit 3");
}

/// The words of `line` drawn in a role, with that role.
fn marked(line: &Styled) -> Vec<(&str, Role)> {
    line.marks
        .iter()
        .map(|(range, role)| (&line.text[range.clone()], *role))
        .collect()
}

fn issue(stem: &str, state: &str, taken: Option<Taken>) -> crate::source::Issue {
    crate::source::Issue {
        stem: stem.to_string(),
        title: None,
        goal: None,
        priority: Some("high".to_string()),
        state: state.to_string(),
        milestone: None,
        depends_on: Vec::new(),
        taken,
        tab: false,
        asleep: false,
        pull: None,
    }
}

// spec: SUQ-11 (internal: the width of a terminal, which `--print` widens to its longest line)
#[test]
fn a_row_under_a_stem_continues_its_tree() {
    let mut b = issue("b", "blocked", None);
    b.depends_on = vec!["a".to_string()];
    let mut c = issue("c", "blocked", None);
    c.depends_on = vec!["a".to_string()];
    let q = Queue {
        issues: vec![issue("a", "ready", None), b, c, issue("d", "ready", None)],
        ..Queue::default()
    };
    let (panel, _) = queue(&Ok(Milestones::default()), &Ok(q), Some(&[]));
    let hangs: Vec<&str> = panel.cells.iter().map(|c| c.hang.as_str()).collect();
    assert_eq!(hangs, ["  │  ", "  │     ", "        ", "     "]);
    let lines: Vec<usize> = panel.cells.iter().map(|c| c.line).collect();
    assert_eq!(lines, [1, 2, 3, 4]);
    let b = &panel.cells[1];
    assert_eq!(&panel.lines[b.line][b.ranges[0].clone()], "  ├─ b");
    assert_eq!(&panel.lines[b.line][b.ranges[2].clone()], "blocked");
    assert!(b.ranges[3].is_empty());
}

// spec: SUQ-H6, SUQ-11 (internal: the width and the selection of a screen that needs a real terminal)
#[test]
fn a_claim_too_wide_for_the_screen_goes_under_its_stem() {
    use ratatui::{buffer::Buffer, layout::Rect, style::Modifier};
    let path = format!("/{}", "w".repeat(39));
    let a = issue(
        "a",
        "ready",
        Some(Taken::Claim {
            state: "working".to_string(),
            worktree: path.clone(),
            branch: "a".to_string(),
            alive: true,
        }),
    );
    let mut b = issue("b", "blocked", None);
    b.depends_on = vec!["a".to_string()];
    let q = Queue {
        issues: vec![a, b],
        ..Queue::default()
    };
    let (panel, selectable) = queue(&Ok(Milestones::default()), &Ok(q), Some(&[]));
    let line = selectable[0].1;
    let area = Rect::new(0, 0, 62, 10);
    let mut buf = Buffer::empty(area);
    crate::screen::render(
        area,
        &mut buf,
        (std::slice::from_ref(&panel), ""),
        Some((0, line)),
        &crate::status::Status::default(),
        &crate::theme::Theme::default(),
    );
    let row = |y: u16| (1..61).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let y = 1 + u16::try_from(line).unwrap();
    assert!(row(y).trim_end().ends_with("high  ready"), "{}", row(y));
    assert_eq!(row(y + 1).trim_end(), format!("  │  claimed in {path}"));
    assert!(row(y + 2).contains("└─ b"), "{}", row(y + 2));
    for (y, selected) in [(y, true), (y + 1, true), (y + 2, false)] {
        assert_eq!(
            buf[(58, y)].modifier.contains(Modifier::REVERSED),
            selected,
            "row {y}"
        );
    }
    // `--print` widens to its longest line: the claim stays on the row of `a`
    assert!(panel.lines[line].ends_with(&format!("claimed in {path}")));
}

// spec: SUS-1 (internal: the roles are drawn only in a terminal, never by `--print`)
#[test]
fn the_states_of_an_issue_carry_their_role() {
    let q = Queue {
        next: Some("a".to_string()),
        issues: vec![
            issue("a", "ready", None),
            issue("b", "blocked", None),
            issue("c", "on hold", None),
            issue(
                "d",
                "ready",
                Some(Taken::Claim {
                    state: "merge pending".to_string(),
                    worktree: "/w".to_string(),
                    branch: "d".to_string(),
                    alive: true,
                }),
            ),
            issue(
                "ready",
                "blocked",
                Some(Taken::Claim {
                    state: "working".to_string(),
                    worktree: "/w".to_string(),
                    branch: "e".to_string(),
                    alive: false,
                }),
            ),
        ],
        problems: vec!["issue without a priority: f".to_string()],
        merge_back: crate::source::MergeBack::PullRequest,
    };
    let (panel, _) = queue(&Ok(Milestones::default()), &Ok(q), Some(&[]));
    assert_eq!(panel.headings, [0], "an issue row is no heading");
    // the words of each line drawn in a role; line 0 is the heading `No milestone`
    let rows: Vec<Styled> = (0..panel.lines.len())
        .map(|n| Styled {
            text: panel.lines[n].clone(),
            marks: panel
                .marks
                .iter()
                .filter(|m| m.line == n)
                .map(|m| (m.range.clone(), m.role))
                .collect(),
            heading: panel.headings.contains(&n),
        })
        .skip(1)
        .collect();
    assert_eq!(
        marked(&rows[0]),
        [(">", Role::Accent), ("ready", Role::Pass)]
    );
    assert_eq!(marked(&rows[1]), [("blocked", Role::Fail)]);
    assert_eq!(marked(&rows[2]), [("on hold", Role::Warn)]);
    assert_eq!(
        marked(&rows[3]),
        [("ready", Role::Pass), ("merge pending", Role::Info)]
    );
    assert_eq!(
        marked(&rows[4]),
        [("blocked", Role::Fail), ("session ended", Role::Muted)],
        "a stem is never marked"
    );
    assert_eq!(
        marked(&rows[5]),
        [("! issue without a priority: f", Role::Fail)]
    );
}

// spec: SUQ-4 (internal: the roles are drawn only in a terminal, never by `--print`)
#[test]
fn the_mark_at_work_is_in_accent_and_the_waiting_one_in_warn() {
    let claim = |worktree: &str| {
        Some(Taken::Claim {
            state: "working".to_string(),
            worktree: worktree.to_string(),
            branch: "x".to_string(),
            alive: true,
        })
    };
    let q = || Queue {
        next: None,
        issues: vec![
            issue("a", "ready", claim("/a")),
            issue("b", "ready", claim("/b")),
        ],
        problems: Vec::new(),
        merge_back: crate::source::MergeBack::PullRequest,
    };
    let session = |waiting| crate::source::Session {
        id: "s".to_string(),
        pid: "1".to_string(),
        alive: true,
        asleep: false,
        waiting,
    };
    let worktrees =
        [("/a", None), ("/b", Some((0, "stop".to_string())))].map(|(path, waiting)| Worktree {
            path: path.to_string(),
            branch: None,
            session: Some(session(waiting)),
            merged: false,
            locked: false,
        });
    let (unread, _) = queue(&Ok(Milestones::default()), &Ok(q()), None);
    assert!(
        unread.marks.iter().all(|m| m.role == Role::Pass),
        "no worktrees read, no mark: {:?}",
        unread.marks
    );
    let (panel, _) = queue(&Ok(Milestones::default()), &Ok(q()), Some(&worktrees));
    let first = |line: usize| {
        let m = panel.marks.iter().find(|m| m.line == line).unwrap();
        (&panel.lines[line][m.range.clone()], m.role)
    };
    assert_eq!(first(1), (AT_WORK, Role::Accent));
    assert_eq!(first(2), (WAITING, Role::Warn));
}

// spec: SUS-1 (internal: the roles are drawn only in a terminal, never by `--print`)
#[test]
fn the_states_of_a_milestone_and_a_worktree_carry_their_role() {
    let m = Milestone {
        name: "One".to_string(),
        state: Some("done".to_string()),
        on_hold: Some(String::new()),
        goal: None,
        why: None,
        document: None,
        open: 0,
        listed: 1,
        awaits_release: true,
        proposed: Some("0.3.0".to_string()),
    };
    assert_eq!(
        marked(&milestone(&m)),
        [
            ("(on hold)", Role::Warn),
            ("awaits release v0.3.0", Role::Info)
        ]
    );
    let session = |alive, waiting| crate::source::Session {
        id: "s1".to_string(),
        pid: "1".to_string(),
        alive,
        asleep: false,
        waiting,
    };
    let w = |session, merged| Worktree {
        path: "/w".to_string(),
        branch: Some("b".to_string()),
        session,
        merged,
        locked: false,
    };
    assert_eq!(
        marked(&worktree(&w(None, true))),
        [("merged", Role::Pass), ("free", Role::Muted)]
    );
    assert_eq!(
        marked(&worktree(&w(Some(session(false, None)), false))),
        [("ended", Role::Muted)]
    );
    let waiting = worktree(&w(
        Some(session(true, Some((0, "stop".to_string())))),
        false,
    ));
    let (words, role) = marked(&waiting)[0];
    assert!(
        words.starts_with("waiting since ") && words.ends_with(": stop"),
        "{words}"
    );
    assert_eq!(role, Role::Warn);
}

// spec: SUQ-1, SUQ-5 (internal: the lines of the queue, on its data rather than a repository)
#[test]
fn an_empty_queue_says_so_under_its_milestones() {
    let m = |name: &str| Milestone {
        name: name.to_string(),
        state: Some("done".to_string()),
        on_hold: None,
        goal: None,
        why: None,
        document: None,
        open: 0,
        listed: 1,
        awaits_release: false,
        proposed: None,
    };
    let ms = Milestones {
        list: vec![m("New"), m("Old")],
        release_error: None,
    };
    let (panel, issues) = queue(&Ok(ms), &Ok(Queue::default()), Some(&[]));
    assert_eq!(
        panel.lines,
        [
            "■ New  done  0/1 open",
            "",
            "■ Old  done  0/1 open",
            "No open issue."
        ]
    );
    assert_eq!(panel.headings, [0, 2], "never the empty line");
    let milestone = |name: &str| Row::Milestone(name.to_string());
    assert_eq!(
        issues,
        [(milestone("New"), 0), (milestone("Old"), 2)],
        "the selection rests on their headings"
    );
}

// spec: STU-14 (internal: the rows of the queue, on its data rather than a repository)
#[test]
fn the_selection_rests_on_no_heading_of_a_milestone_roadmap_does_not_list() {
    let mut a = issue("a", "ready", None);
    a.milestone = Some("Ghost".to_string());
    let q = Queue {
        issues: vec![a, issue("b", "ready", None)],
        ..Queue::default()
    };
    let (panel, rows) = queue(&Err("roadmap: exit 3".to_string()), &Ok(q), Some(&[]));
    assert_eq!(panel.lines[1], "■ Ghost", "{:?}", panel.lines);
    let stem = |s: &str| Row::Issue(s.to_string());
    assert_eq!(rows, [(stem("a"), 2), (stem("b"), 5)], "{:?}", panel.lines);
}

// spec: SUS-1 (internal: the roles are drawn only in a terminal, never by `--print`)
#[test]
fn the_errors_and_a_running_measure_carry_their_role() {
    let measure = measures(&lines(&["x"]), true, Some("delivered-quality: exit 3"));
    assert_eq!(
        measure.marks,
        [
            Mark {
                line: 0,
                range: 0..25,
                role: Role::Fail
            },
            Mark {
                line: 1,
                range: 0.."measuring…".len(),
                role: Role::Info
            },
        ]
    );
    let (failed, _) = queue(
        &Ok(Milestones::default()),
        &Err("next-issue: not JSON".to_string()),
        Some(&[]),
    );
    assert_eq!(
        failed.marks,
        [Mark {
            line: 0,
            range: 0..20,
            role: Role::Fail
        }]
    );
    let ms = Milestones {
        list: Vec::new(),
        release_error: Some("release: exit 3".to_string()),
    };
    assert_eq!(
        queue(&Ok(ms), &Err("next-issue: exit 3".to_string()), Some(&[]))
            .0
            .marks,
        [
            Mark {
                line: 0,
                range: 0..15,
                role: Role::Fail
            },
            Mark {
                line: 1,
                range: 0..18,
                role: Role::Fail
            }
        ],
        "the errors head the queue"
    );
    let ms = Milestones {
        list: Vec::new(),
        release_error: None,
    };
    assert!(queue(&Ok(ms), &Err("x".to_string()), Some(&[])).0.failed);
    assert_eq!(
        queue(
            &Err("roadmap: exit 3".to_string()),
            &Ok(Queue::default()),
            Some(&[])
        )
        .0
        .marks,
        [Mark {
            line: 0,
            range: 0..15,
            role: Role::Fail
        }]
    );
}

// spec: SUS-H4, SUS-9 (internal: the width and the selection of a screen that needs a real terminal)
#[test]
fn a_worktree_row_too_wide_for_the_screen_goes_under_its_path() {
    use ratatui::{buffer::Buffer, layout::Rect, style::Modifier};
    let path = format!("/{}", "w".repeat(59));
    let branch = "b".repeat(40);
    let ws = vec![
        Worktree {
            path: "/main".to_string(),
            branch: Some("main".to_string()),
            session: None,
            merged: false,
            locked: false,
        },
        Worktree {
            path: path.clone(),
            branch: Some(branch.clone()),
            session: Some(crate::source::Session {
                id: "s1".to_string(),
                pid: "1".to_string(),
                alive: true,
                asleep: false,
                waiting: Some((0, "stop".to_string())),
            }),
            merged: false,
            locked: false,
        },
    ];
    let panel = worktrees_panel(&Ok(ws));
    let area = Rect::new(0, 0, 80, 10);
    let mut buf = Buffer::empty(area);
    crate::screen::render(
        area,
        &mut buf,
        (std::slice::from_ref(&panel), ""),
        Some((0, 1)),
        &crate::status::Status::default(),
        &crate::theme::Theme::default(),
    );
    let row = |y: u16| {
        (1..79)
            .map(|x| buf[(x, y)].symbol())
            .collect::<String>()
            .trim_end()
            .to_string()
    };
    assert!(
        row(1).starts_with("/main ") && row(1).ends_with("main  free"),
        "{}",
        row(1)
    );
    assert_eq!(row(2), path);
    assert_eq!(row(3), format!("  {branch}  session s1"));
    assert!(
        row(4).starts_with("  waiting since ") && row(4).ends_with(": stop"),
        "{}",
        row(4)
    );
    for (y, selected) in [(1, false), (2, true), (3, true), (4, true)] {
        assert_eq!(
            buf[(77, y)].modifier.contains(Modifier::REVERSED),
            selected,
            "row {y}"
        );
    }
    // `--print` widens to its longest line: the worktree stays on one row
    let empty = |title: &'static str| Panel::styled(title.into(), Vec::new(), false);
    let printed = crate::print::text(&[empty(QUEUE), panel, empty("Measures")], "");
    let prefix = format!("│{path}  {branch}  session s1  waiting since ");
    assert!(
        printed
            .lines()
            .any(|l| l.starts_with(&prefix) && l.contains(": stop")),
        "{printed}"
    );
}
