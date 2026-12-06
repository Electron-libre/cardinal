# Roadmap

The planned work of Cardinal, grouped into milestones, in the order they are meant to land. A milestone becomes
issues once it is shaped; the `priority` and `depends_on` of each issue file order those issues within a milestone (`cardinal run next-issue`). States: `idea`, `shaped`, `in issues`, `done` (set by `cardinal run close-issue`);
`cardinal run release` adds `- Released: v<version>` to a `done` one and moves it to `ROADMAP-done.md` (`roadmap_archive`).
`cardinal run roadmap` prints the state of every milestone.
A line `- On hold: <reason>` defers a milestone: `cardinal run next-issue` offers none of its issues until it is removed.
A blank line separates the items of an `Issues:` list, so that two issues closed on two branches merge with no conflict.
The work done before this file existed is in `issues/done/`.

## User control

- Goal: let the user confirm each irreversible action and answer each question of the agent in a prompt of Claude
  Code, rather than rely on the model stopping to ask in text.
- Why: the ask rules of the release proved that a prompt holds whatever the model decides, auto mode included,
  while the other confirmations and the questions still rest on the wording of the skills and are easy to miss.
- State: in issues
- Issues:
  - [ask_before_the_irreversible_git_actions](issues/ask_before_the_irreversible_git_actions.md)

  - [ask_the_user_through_the_question_tool](issues/done/ask_the_user_through_the_question_tool.md)

## A steering UI to command

- Goal: make `cardinal-ui` the place the user steers from, not only reads: the Cardinal logo on the screen, the
  summary of the selected issue folded and unfolded, the progress of each milestone and of each issue at work as a
  bar, a command to select the next issue, one to prioritize the issues, one to cut a milestone into issues and one to
  audit the code, and a way of giving commands that is easy to discover as they grow.
- Why: the feedback of the user on 2026-11-23: an issue is known by its stem only, progress is a fraction to
  compute, the order of the queue is changed from another terminal, and one letter per action, listed on the help
  line only, is not practical.
- State: in issues
- Issues:
  - [show_the_cardinal_logo_in_the_ui](issues/done/show_the_cardinal_logo_in_the_ui.md)

  - [fold_the_summary_of_the_selected_issue](issues/done/fold_the_summary_of_the_selected_issue.md)

  - [draw_the_progress_of_a_milestone_as_a_bar](issues/draw_the_progress_of_a_milestone_as_a_bar.md)

  - [draw_the_progress_of_an_issue_as_a_bar](issues/draw_the_progress_of_an_issue_as_a_bar.md)

  - [select_the_next_issue_with_a_key](issues/done/select_the_next_issue_with_a_key.md)

  - [prioritize_the_issues_from_the_ui](issues/done/prioritize_the_issues_from_the_ui.md)

  - [rethink_the_commands_of_the_ui](issues/done/rethink_the_commands_of_the_ui.md)

  - [cut_a_milestone_into_issues_from_the_ui](issues/done/cut_a_milestone_into_issues_from_the_ui.md)

  - [write_a_skill_to_audit_the_code](issues/done/write_a_skill_to_audit_the_code.md)

  - [audit_the_code_from_the_ui](issues/done/audit_the_code_from_the_ui.md)

  - [rebase_a_diverged_issue_branch_before_its_merge](issues/done/rebase_a_diverged_issue_branch_before_its_merge.md)

  - [end_the_waiting_session_before_rebasing_its_branch](issues/done/end_the_waiting_session_before_rebasing_its_branch.md)

  - [let_rebase_issue_pass_a_lock_whose_pid_another_process_took](issues/done/let_rebase_issue_pass_a_lock_whose_pid_another_process_took.md)

  - [read_a_stale_worktree_lock_alike_in_every_reader](issues/done/read_a_stale_worktree_lock_alike_in_every_reader.md)

  - [split_the_screen_module_of_the_ui](issues/done/split_the_screen_module_of_the_ui.md)

  - [end_a_task_that_panics_in_the_ui](issues/done/end_a_task_that_panics_in_the_ui.md)

  - [end_a_measure_or_a_notification_that_panics_in_the_ui](issues/done/end_a_measure_or_a_notification_that_panics_in_the_ui.md)

  - [keep_the_ui_working_after_a_zellij_session_is_renamed](issues/done/keep_the_ui_working_after_a_zellij_session_is_renamed.md)

  - [refuse_the_local_merge_of_an_issue_when_the_project_merges_back_by_pull_request](issues/done/refuse_the_local_merge_of_an_issue_when_the_project_merges_back_by_pull_request.md)

  - [merge_a_pull_request_with_one_key_once_its_pipeline_passed](issues/done/merge_a_pull_request_with_one_key_once_its_pipeline_passed.md)

  - [fit_the_issue_rows_of_the_queue_to_the_width_of_the_terminal](issues/done/fit_the_issue_rows_of_the_queue_to_the_width_of_the_terminal.md)

  - [fit_the_worktree_rows_to_the_width_of_the_terminal](issues/done/fit_the_worktree_rows_to_the_width_of_the_terminal.md)

  - [read_merge_back_from_the_config_when_next_issue_omits_it](issues/done/read_merge_back_from_the_config_when_next_issue_omits_it.md)

  - [serialize_the_tests_that_ignore_the_signals_of_the_terminal](issues/done/serialize_the_tests_that_ignore_the_signals_of_the_terminal.md)

  - [run_the_sessions_of_the_ui_without_zellij](issues/done/run_the_sessions_of_the_ui_without_zellij.md)

  - [rebase_a_conflicting_pull_request_from_the_ui](issues/done/rebase_a_conflicting_pull_request_from_the_ui.md)

## Stealth mode

- Goal: let the user drive a repository they do not own (an open-source contribution) with Cardinal while nothing of
  it reaches the repository: no managed file, settings entry, CI workflow, issue, spec or commit trailer is
  committed or pushed, and every trace stays local to the clone (ignored through `.git/info/exclude` or kept out of the
  work tree), removable in one command.
- Why: the request of the user on 2026-11-30. Today `init` and `sync` write `.claude/`, `AGENTS.md`, `cardinal/`,
  `specs/README.md`, the CI workflow and the git `pre-commit` hook into the project, which a foreign repository will
  not accept, so Cardinal cannot be used for contributions.
- State: in issues
- Issues:
  - [sync_a_project_in_stealth_mode](issues/sync_a_project_in_stealth_mode.md)

  - [keep_the_managed_entries_in_the_local_settings_in_stealth_mode](issues/keep_the_managed_entries_in_the_local_settings_in_stealth_mode.md)

  - [list_the_excluded_cardinal_files_to_the_scanners](issues/list_the_excluded_cardinal_files_to_the_scanners.md)

  - [never_commit_the_cardinal_files_in_stealth_mode](issues/never_commit_the_cardinal_files_in_stealth_mode.md)

  - [bring_cardinal_into_a_new_worktree_in_stealth_mode](issues/bring_cardinal_into_a_new_worktree_in_stealth_mode.md)

  - [remove_cardinal_from_a_project_in_one_command](issues/remove_cardinal_from_a_project_in_one_command.md)
