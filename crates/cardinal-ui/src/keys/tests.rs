//! The tests of the keys of the UI (`keys.rs`), shared with the tests of the other modules (`queue`).

use super::*;
use crate::panels::Panel;

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

// spec: STU-2, STU-17 (internal: the keys of a screen that needs a real terminal)
#[test]
fn q_esc_and_ctrl_c_quit_and_r_refreshes() {
    assert_eq!(action(&press(KeyCode::Char('q'))), Action::Quit);
    assert_eq!(
        screen_key(Screen::Panels, action(&press(KeyCode::Esc))).1,
        Action::Quit
    );
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(action(&ctrl_c), Action::Quit);
    assert_eq!(action(&press(KeyCode::Char('c'))), Action::Cut);
    assert_eq!(action(&press(KeyCode::Char('r'))), Action::Refresh);
    assert_eq!(action(&press(KeyCode::Char('m'))), Action::Measure);
    assert_eq!(action(&press(KeyCode::Char('x'))), Action::Nothing);
    let mut release = press(KeyCode::Char('q'));
    release.kind = KeyEventKind::Release;
    assert_eq!(action(&release), Action::Nothing);
}

// spec: SUA-1 (internal: the keys and the selection of a screen that needs a real terminal)
#[test]
fn the_arrows_and_j_k_move_the_selection_and_s_starts() {
    assert_eq!(action(&press(KeyCode::Up)), Action::Up);
    assert_eq!(action(&press(KeyCode::Char('k'))), Action::Up);
    assert_eq!(action(&press(KeyCode::Down)), Action::Down);
    assert_eq!(action(&press(KeyCode::Char('j'))), Action::Down);
    assert_eq!(action(&press(KeyCode::Char('s'))), Action::Start);
    assert_eq!(select(0, 3, &Action::Down), 1);
    assert_eq!(select(2, 3, &Action::Down), 2, "kept on the last issue");
    assert_eq!(select(0, 3, &Action::Up), 0, "kept on the first issue");
    assert_eq!(
        select(5, 2, &Action::Nothing),
        1,
        "a shorter queue moves it back"
    );
    assert_eq!(select(0, 0, &Action::Down), 0);
}

// spec: SUM-1 (internal: the keys of a screen that needs a real terminal)
#[test]
fn f_merges_the_selected_issue() {
    assert_eq!(action(&press(KeyCode::Char('f'))), Action::Merge);
    assert_eq!(action(&press(KeyCode::Char('w'))), Action::Review);
    assert_eq!(action(&press(KeyCode::Char('u'))), Action::OpenPr);
    assert_eq!(
        task(&Action::Merge, "foo").map(|(_, s)| s),
        Some("merging foo…".to_string())
    );
    assert_eq!(
        task(&Action::Start, "foo").map(|(_, s)| s),
        Some("starting foo…".to_string())
    );
    assert!(task(&Action::Refresh, "foo").is_none());
}

// spec: SUA-4, SUA-6 (internal: the keys of a screen that needs a real terminal)
#[test]
fn v_starts_the_release_from_either_panel_and_before_the_first_read() {
    assert_eq!(action(&press(KeyCode::Char('v'))), Action::Release);
    let v = view(&["bar"], &[("/main", Some("trunk"))]);
    for (focus, read) in [
        (Focus::Queue, Some(&v)),
        (Focus::Worktrees, Some(&v)),
        (Focus::Queue, None),
    ] {
        let sel = Selection {
            focus,
            row: 0,
            worktree: 0,
        };
        assert_eq!(
            job(&Action::Release, sel, read),
            Ok(Some((
                Task::Release,
                "starting the release…".to_string(),
                String::new()
            )))
        );
    }
    assert_eq!(quits(&Action::Quit, true, false), (false, true));
}

// spec: SUA-23 (internal: the keys of a screen that needs a real terminal)
#[test]
fn a_starts_the_audit_from_either_panel_and_before_the_first_read() {
    assert_eq!(action(&press(KeyCode::Char('a'))), Action::Audit);
    let v = view(&["bar"], &[("/main", Some("trunk"))]);
    for (focus, read) in [
        (Focus::Queue, Some(&v)),
        (Focus::Worktrees, Some(&v)),
        (Focus::Queue, None),
    ] {
        let sel = Selection {
            focus,
            row: 0,
            worktree: 0,
        };
        assert_eq!(
            job(&Action::Audit, sel, read),
            Ok(Some((
                Task::Audit,
                "starting the audit of the code…".to_string(),
                String::new()
            )))
        );
    }
}

// spec: SUA-16, SUA-6, SUA-15 (internal: the keys of a screen that needs a real terminal)
#[test]
fn p_starts_the_review_of_the_priorities_from_either_panel_and_before_the_first_read() {
    assert_eq!(action(&press(KeyCode::Char('p'))), Action::Prioritize);
    let v = view(&["bar"], &[("/main", Some("trunk"))]);
    // an empty queue still runs the task, which says why it starts nothing (SUA-15, SUA-17)
    let empty = view(&[], &[]);
    for (focus, read) in [
        (Focus::Queue, Some(&v)),
        (Focus::Worktrees, Some(&v)),
        (Focus::Queue, None),
        (Focus::Queue, Some(&empty)),
    ] {
        let sel = Selection {
            focus,
            row: 0,
            worktree: 0,
        };
        assert_eq!(
            job(&Action::Prioritize, sel, read),
            Ok(Some((
                Task::Prioritize,
                "starting the review of the priorities…".to_string(),
                String::new()
            )))
        );
    }
}

// spec: SUA-6 (internal: the keys of a screen that needs a real terminal)
#[test]
fn quit_during_a_start_or_a_merge_waits_for_it() {
    assert_eq!(quits(&Action::Quit, false, false), (true, false));
    assert_eq!(quits(&Action::Quit, true, false), (false, true));
    assert_eq!(quits(&Action::Refresh, true, true), (false, true));
    assert_eq!(quits(&Action::Down, false, false), (false, false));
    assert_eq!(
        ended(Ok("merged".into()), false),
        Ended::Show(Status::of(Ok("merged".into())))
    );
    assert_eq!(
        ended(Err("merged; cardinal check: exit 1".into()), true),
        Ended::Quit("merged; cardinal check: exit 1".into()),
        "printed once the terminal is given back"
    );
}

pub(crate) fn view(stems: &[&str], worktrees: &[(&str, Option<&str>)]) -> View {
    let panel = |title: &'static str| Panel {
        title: title.into(),
        lines: Vec::new(),
        marks: Vec::new(),
        headings: Vec::new(),
        failed: false,
        corner: None,
        cells: Vec::new(),
    };
    View {
        links: Vec::new(),
        panels: [panel("Queue"), panel("Worktrees"), panel("Measures")],
        rows: stems.iter().map(|s| Row::Issue((*s).to_string())).collect(),
        row_lines: (0..stems.len()).collect(),
        worktrees: worktrees
            .iter()
            .map(|(p, b)| ((*p).to_string(), b.map(str::to_string)))
            .collect(),
        waits: Some(Vec::new()),
        charts: crate::charts::charts(None),
        issues: crate::timeline::Timeline::default(),
        keys: crate::help::Keys::default(),
        next: None,
        documents: Vec::new(),
        attach: crate::attach::Targets::default(),
        summaries: stems
            .iter()
            .map(|s| {
                Some(crate::summary::Summary {
                    title: (*s).to_string(),
                    text: "no goal".to_string(),
                })
            })
            .collect(),
    }
}

// spec: SUC-1 (internal: the keys of a screen that needs a real terminal)
#[test]
fn g_cycles_the_panels_the_charts_and_the_measures_where_only_the_keys_of_the_reads_act() {
    use Screen::{Charts, Measures, Panels};
    assert_eq!(action(&press(KeyCode::Char('g'))), Action::Charts);
    assert_eq!(
        screen_key(Panels, Action::Charts),
        (Charts, Action::Nothing)
    );
    assert_eq!(
        screen_key(Charts, Action::Charts),
        (Measures, Action::Nothing)
    );
    assert_eq!(
        screen_key(Measures, Action::Charts),
        (Panels, Action::Nothing)
    );
    // `t` picks a series on the charts only (SUC-9)
    assert_eq!(action(&press(KeyCode::Char('t'))), Action::Series);
    assert_eq!(screen_key(Charts, Action::Series), (Charts, Action::Series));
    for shown in [Panels, Measures] {
        assert_eq!(screen_key(shown, Action::Series), (shown, Action::Nothing));
    }
    for shown in [Charts, Measures] {
        for idle in [
            Action::Start,
            Action::Merge,
            Action::End,
            Action::EndMerged,
            Action::Release,
            Action::Prioritize,
            Action::Audit,
            Action::Up,
            Action::Down,
            Action::Switch,
        ] {
            assert_eq!(
                screen_key(shown, idle),
                (shown, Action::Nothing),
                "no task, the selection kept"
            );
        }
        for acts in [Action::Quit, Action::Refresh, Action::Measure] {
            assert_eq!(screen_key(shown, acts.clone()), (shown, acts));
        }
        assert_eq!(
            screen_key(shown, Action::Back),
            (Panels, Action::Nothing),
            "Esc back to the panels"
        );
    }
    assert_eq!(action(&press(KeyCode::Esc)), Action::Back);
    assert_eq!(
        screen_key(Panels, Action::Back),
        (Panels, Action::Quit),
        "Esc quits from the panels"
    );
    assert_eq!(
        screen_key(Panels, Action::Measure),
        (Panels, Action::Nothing),
        "no measure from the panels"
    );
    assert_eq!(screen_key(Panels, Action::Start), (Panels, Action::Start));
}

// spec: SUE-2 (internal: the keys of a screen that needs a real terminal)
#[test]
fn shift_e_ends_every_merged_worktree_whatever_the_selection() {
    let shift_e = KeyEvent::new(KeyCode::Char('E'), KeyModifiers::SHIFT);
    assert_eq!(action(&shift_e), Action::EndMerged);
    let ending = Ok(Some((
        Task::EndMerged,
        "ending the merged worktrees…".to_string(),
        String::new(),
    )));
    let sel = Selection {
        focus: Focus::Queue,
        row: 0,
        worktree: 0,
    };
    assert_eq!(job(&Action::EndMerged, sel, None), ending);
    let v = view(&["bar"], &[("/main", Some("trunk"))]);
    assert_eq!(job(&Action::EndMerged, sel, Some(&v)), ending);
}

/// A view of the queue `rows`, a milestone written `#name`, drawn on the lines `lines`.
pub(crate) fn queue(rows: &[&str], lines: &[usize]) -> View {
    let mut v = view(&[], &[]);
    v.rows = rows
        .iter()
        .map(|r| match r.strip_prefix('#') {
            Some(name) => Row::Milestone(name.to_string()),
            None => Row::Issue((*r).to_string()),
        })
        .collect();
    v.row_lines = lines.to_vec();
    v
}

// spec: STU-14, SUA-19 (internal: the keys and the selection of a screen that needs a real terminal)
#[test]
fn the_selection_moves_over_the_issues_and_the_milestones() {
    // `One` on line 0 heads `a` and `b`, `Two` on line 4 heads `c`, under an empty line (SUQ-5)
    let v = queue(&["#One", "a", "b", "#Two", "c"], &[0, 1, 2, 4, 5]);
    let mut sel = Selection::default();
    sel.start(&v);
    assert_eq!(sel.line(&v), Some((0, 1)), "starts on the first issue");
    sel.apply(&Action::Down, &v);
    sel.apply(&Action::Down, &v);
    assert_eq!(sel.line(&v), Some((0, 4)), "rests on the heading of Two");
    assert_eq!(
        job(&Action::Start, sel, Some(&v)),
        Err("s and f act on an issue: select one".to_string())
    );
    assert_eq!(
        job(&Action::Merge, sel, Some(&v)),
        Err("s and f act on an issue: select one".to_string())
    );
    // another milestone read before `Two`: `Two` stays selected
    let after = queue(
        &["#Zero", "#One", "a", "b", "#Two", "c"],
        &[0, 2, 3, 4, 6, 7],
    );
    sel.reread(&v, &after);
    assert_eq!(sel.line(&after), Some((0, 6)));
    sel.apply(&Action::Down, &after);
    sel.apply(&Action::Down, &after);
    assert_eq!(sel.line(&after), Some((0, 7)), "kept on the last row");
    // `b` drawn under `a` moves to the root of its section once `a` is closed
    let before = queue(&["#One", "a", "b"], &[0, 1, 2]);
    let closed = queue(&["#One", "c", "b"], &[0, 1, 4]);
    sel.row = 2;
    sel.reread(&before, &closed);
    assert_eq!(sel.line(&closed), Some((0, 4)));
    // `c` cuts the selected milestone, and only a milestone (SUA-19)
    let mut on_two = sel;
    on_two.row = 4;
    assert_eq!(
        job(&Action::Cut, on_two, Some(&after)),
        Ok(Some((
            Task::Cut,
            "starting the cut of Two…".to_string(),
            "Two".to_string()
        )))
    );
    let not_a_milestone = Err("c acts on a milestone: select its heading".to_string());
    on_two.row = 5;
    assert_eq!(job(&Action::Cut, on_two, Some(&after)), not_a_milestone);
    on_two.focus = Focus::Worktrees;
    assert_eq!(job(&Action::Cut, on_two, Some(&after)), not_a_milestone);
    // a first read with no row (a tool that failed): the next one starts on its first issue
    let mut fresh = Selection::default();
    fresh.start(&queue(&[], &[]));
    fresh.reread(&queue(&[], &[]), &v);
    assert_eq!(fresh.line(&v), Some((0, 1)), "not on the heading of One");
    // a queue of milestones only starts on its first heading
    let empty = queue(&["#Two"], &[0]);
    sel.start(&empty);
    assert_eq!(sel.line(&empty), Some((0, 0)));
}

// spec: SUE-1 (internal: the keys and the selection of a screen that needs a real terminal)
#[test]
fn tab_moves_to_the_worktrees_where_e_ends_the_selected_one() {
    assert_eq!(action(&press(KeyCode::Tab)), Action::Switch);
    assert_eq!(action(&press(KeyCode::Char('e'))), Action::End);
    let v = view(
        &["bar"],
        &[("/main", Some("trunk")), ("/ws", Some("foo")), ("/d", None)],
    );
    let on = |focus, worktree| Selection {
        focus,
        row: 0,
        worktree,
    };
    assert_eq!(
        job(&Action::End, on(Focus::Worktrees, 1), Some(&v)),
        Ok(Some((
            Task::End,
            "ending foo…".to_string(),
            "foo".to_string()
        )))
    );
    assert_eq!(
        job(&Action::Start, on(Focus::Queue, 1), Some(&v)),
        Ok(Some((
            Task::Start,
            "starting bar…".to_string(),
            "bar".to_string()
        )))
    );
    assert!(job(&Action::End, on(Focus::Queue, 1), Some(&v)).is_err_and(|e| e.contains("Tab")));
    assert!(
        job(&Action::Merge, on(Focus::Worktrees, 1), Some(&v)).is_err_and(|e| e.contains("Tab"))
    );
    assert!(job(&Action::End, on(Focus::Worktrees, 2), Some(&v))
        .is_err_and(|e| e.contains("/d: detached")));
    assert_eq!(
        job(&Action::Refresh, on(Focus::Queue, 0), Some(&v)),
        Ok(None)
    );
    let mut sel = on(Focus::Queue, 0);
    sel.apply(&Action::Switch, &v);
    assert_eq!(sel.focus, Focus::Worktrees);
    sel.apply(&Action::Down, &v);
    sel.apply(&Action::Down, &v);
    sel.apply(&Action::Down, &v);
    assert_eq!((sel.row, sel.worktree), (0, 2), "kept in the worktrees");
    sel.apply(&Action::Switch, &v);
    assert_eq!(sel.focus, Focus::Queue);
}

// spec: STU-36 (internal: the keys and the selection of a screen that needs a real terminal)
#[test]
fn n_selects_the_issue_next_issue_offers_in_the_queue() {
    assert_eq!(action(&press(KeyCode::Char('n'))), Action::Next);
    let mut v = view(&["a", "b", "c"], &[("/main", Some("trunk"))]);
    v.next = Some("c".to_string());
    let mut sel = Selection {
        focus: Focus::Worktrees,
        row: 0,
        worktree: 0,
    };
    assert_eq!(sel.select_next(&v), Ok(()));
    assert_eq!((sel.focus, sel.row), (Focus::Queue, 2));
    let start = job(&Action::Start, sel, Some(&v)).unwrap().unwrap();
    assert_eq!(start.2, "c", "s starts it next");
    for next in [None, Some("gone".to_string())] {
        v.next = next;
        let mut sel = Selection {
            focus: Focus::Worktrees,
            row: 1,
            worktree: 0,
        };
        assert_eq!(sel.select_next(&v), Err(NO_NEXT));
        assert_eq!((sel.focus, sel.row), (Focus::Worktrees, 1), "nothing moves");
    }
    assert_eq!(NO_NEXT, "n: no issue is ready to start");
}

// spec: STU-14 (internal: the selection of a screen that needs a real terminal)
#[test]
fn the_screen_opens_on_the_issue_next_issue_offers() {
    let mut v = queue(&["#One", "a", "b"], &[0, 1, 2]);
    v.next = Some("b".to_string());
    let mut sel = Selection::default();
    sel.start(&v);
    assert_eq!(sel.row, 2);
    v.next = None;
    sel.start(&v);
    assert_eq!(sel.row, 1, "else the first issue row");
}
