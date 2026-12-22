# Workflow

How work goes from an idea to a merged change, with the skills and recipes of Cardinal. The skills hold the
procedure (`.claude/skills/<name>/SKILL.md`); this page shows how they fit together.

## The life of an issue

```mermaid
flowchart LR
  roadmap["ROADMAP.md<br/>milestones"] -->|create-issue| file["issues/NAME.md"]
  idea["idea, smoke run,<br/>review finding"] -->|create-issue| file
  audit["audit-code<br/>validated findings"] -->|create-issue| file
  file -->|prioritized| queue["priority and depends_on<br/>in its front matter"]
  queue -.->|prioritize-issues| queue
  queue -->|cardinal run next-issue| work["issue-workflow"]
  work -->|deliverables committed| close["cardinal run close-issue"]
  close --> done["issues/done/NAME.md"]
```

| Step | Who | Tool |
|---|---|---|
| Plan the milestones | user orders them, agent drafts | the `roadmap` documents of `.claude/cardinal.toml` (`ROADMAP.md` when seeded); `skill:create-issue` cuts a shaped one into issues |
| Write the issue (Goal, Findings, Approach, Resources) | agent, attached to a milestone | `skill:create-issue`, checked by `cardinal run check-issue` |
| Audit the code | agent proposes, user validates | `skill:audit-code`: one read-only subagent per axis (architecture, size and duplication, dead code, tests, drift from the specs and ADRs), each finding at a `file:line` the agent rereads, a table to validate, then one issue per kept finding through `skill:create-issue` |
| Prioritize it | agent proposes, user decides | `priority`, `depends_on` and `why` in the front matter of the issue (ADR 0021), `skill:prioritize-issues` to review them all; `on_hold: '<reason>'` (or `- On hold: <reason>` on its milestone) defers it |
| Pick the next one | anyone | `cardinal run next-issue`: the first ready issue (by milestone, priority, age) no claim, branch or worktree has taken, then the blocked ones and those on hold |
| Drive it to done | agent, with one validation stop | `skill:issue-workflow` |
| Close it | agent, on the user's agreement | `cardinal run close-issue issues/NAME.md`: moves it to `issues/done/`, frees its claim (`merge pending` on a branch other than the trunk, until the branch is merged: by its pull request, or locally with `merge_back = "local"`), sets `done` every `in issues` milestone whose listed issues are all closed, its own or one two branches closed (CLS-8; `--relink` too, CLS-11), stages the close for a bare `git commit` (CLS-9) and prints the next issue |
| Release | agent, through `skill:release` (`/release`, unless the feature `release` is off) in the main worktree on the trunk, on the user's validation of the version it proposes, offered when `close-issue` sets a milestone `done` (each writing form asks the user's permission, auto mode included) | `cardinal run release <version>` writes the `CHANGELOG.md` section and marks the milestone `Released:`, moving it to the `roadmap_archive` when the project names one; the user rereads, the agent reviews the section (`low`) and commits it, `cardinal run release <version> --tag`; the user pushes the tag |

## Inside issue-workflow

```mermaid
flowchart TD
  start(["issues/NAME.md"]) --> resume{"Tracking section?"}
  resume -->|none| prepare["1. Prepare in the files:<br/>understanding, spec draft, plan"]
  resume -->|"Plan: proposed"| validate
  resume -->|"Plan: validated by ..."| gather
  prepare --> validate[["2. STOP: the user validates<br/>the plan and answers the questions"]]
  validate --> gather["3.1 Gather"]
  gather --> red["3.2 Test first: it fails<br/>for the right reason"]
  red --> green["3.3 Implement, refactor"]
  green --> docs["3.4 Docs: update-docs"]
  docs --> review["3.5 Check:<br/>cardinal run project-check"]
  review --> human[["3.6 STOP: the user validates<br/>(lifted in autonomous mode)"]]
  human --> track["3.7 Tick the plan line:<br/>validated by NAME, or autonomous"]
  track --> commit["3.8 Commit: commit-message,<br/>Validated-by trailer if validated"]
  commit -->|next deliverable| gather
  commit -->|last one| issuedocs["update-docs<br/>on base..HEAD"]
  issuedocs --> high["4. A separate agent runs<br/>/code-review high on base..HEAD"]
  high -->|"findings:<br/>one more deliverable, from 3.2"| red
  high -->|clean| ask[["Ask: close the issue?"]]
```

- **One validation stop** (step 2): the plan, the questions as a numbered table (`1 a, 2 c`, or `ok` for the
  recommendations) and the mode. Every answer goes to `## Decisions` of the issue.
- **Autonomous mode** (the default) lifts the stop of step 3.6: the summary of each deliverable is written in the
  issue instead and the agent chains into the next one, until a question, a finding or a check it cannot settle.
  What it never lifts is in the skill, section "Autonomous mode".
- **A queue of issues**: handed the next few issues (3 at most), the session claims each one `next-issue` offers,
  writes their plans, stops once for all of them and commits them, then chains them, checking before each one that the
  issues done left its plan valid; one final report, each issue closed when done if the user agreed at the stop. The
  main loop drives it, no subagent per issue ([ADR 0026](adr/0026-a-queue-of-issues-is-chained-by-the-main-loop.md));
  the steps are in the skill's `details.md`, "Drive a queue".
- **Size limit**: an issue too large for one session is split at step 2 (the limits are in step 1 of the skill);
  `cardinal run deliverable-size` counts a deliverable at step 3.5 and what the issue changed since its base commit.
- **File size**: the plan says where the code goes for each touched file over `file_size_limit` (a module of its own
  or a split first); `cardinal run file-size` lists at step 3.5 the files the deliverable grew over it, split then or
  explained; `skill:prioritize-issues` proposes a restructuring issue for the largest files `file-size --all` lists.
- **Review target**: `cardinal run review-target` gives `/code-review` its target, the diff without `issues/` nor the
  managed copies of `.claude/cardinal.lock`, for the `high` review of the issue and the `low` one of a commit outside one;
  `bytes_per_session:oversized-result-review` in `cardinal-report` measures the effect.
- **Specs**: when the issue changes what a capability does, in a project that has `specs/README.md` (the feature
  `specs` on), `skill:write-spec` writes its requirements at step 1 and the tests of step 3.2 carry their
  `// spec: ID` ([specs/README.md](../specs/README.md)). A capability older than its spec gets one read back from its
  code and tests (`skill:write-spec`, "Bootstrap the spec of an existing capability"), picked from
  `cardinal run spec-coverage`. The ratios per spec of `cardinal-report` (`bytes_per_spec`, `happy_paths_per_spec`…)
  measure the shape of the specs the issues wrote.
- **Advisor**: when an advisor is configured, the agent consults it at the few moments the skill names (section
  "Advisor"); it never replaces a review or a stop. `advisor_calls` in `cardinal-report` measures the effect.
- **Docs over the issue**: after the last deliverable, `update-docs` reads the user pages and the `architecture`
  document the issue touched whole, so the patches of each deliverable add up to a consistent page;
  `doc_lines_per_spec_line` in `cardinal-report` measures the effect.
- **One review per issue**: an agent that did not write the code runs it once, before the close; `close-issue` refuses
  an issue it does not cover ([ADR 0041](adr/0041-an-issue-is-reviewed-once-by-a-separate-agent.md)).
- **Gates**: a commit outside an issue fails while its diff holds a file the last review never saw; only the user can
  waive a review, with `cardinal run waive-review` ([gates](gates.md#the-review-gate)).

## Parallel issues

An issue usually runs in the main worktree, on the trunk. For two issues at once, the user opens another worktree
on a branch they pick, so the files, index and `target/` of one session never reach the other; a
worktree serves several issues in turn
([ADR 0011](adr/0011-the-user-opens-the-issue-worktree.md),
[ADR 0022](adr/0022-a-session-claims-its-issue-and-locks-its-workspace.md), specs
[`parallel-issues.md`](../specs/parallel-issues.md), [`issue-claim.md`](../specs/issue-claim.md),
[`workspace-lock.md`](../specs/workspace-lock.md)).

```mermaid
sequenceDiagram
  participant U as user
  participant W as agent, worktree
  participant H as host
  U->>U: git worktree add (or cardinal run worktree open)
  U->>W: open the worktree, hand issues/NAME.md
  W->>W: issue-claim issues/NAME.md
  W->>W: issue-workflow, commits on the branch
  W->>W: user agrees to close: close-issue,<br/>claim merge pending, cardinal check
  alt merge_back = "pull-request" (default)
    W->>W: fetch the trunk of the host; never pushed:<br/>rebase-issue --onto it, project-check, cardinal check
    W->>H: push, open or update the pull request
    opt the user asks for a review
      U->>W: /review-pull-request in the worktree
      W->>H: review, fixes pushed
    end
    U->>W: /merge-pull-request in the worktree
    W->>H: on a conflict: rebase-issue --onto the base --push (settled: pushed with a lease, no check nor question),<br/>else rebase by hand, review;<br/>force-push-with-lease once the user confirms
    W->>H: checks waited for, gh pr merge once the user confirms
  else merge_back = "local"
    W->>W: rebase-issue onto the trunk if it moved,<br/>project-check, cardinal check
    W->>U: print git merge --ff-only <branch>
    U->>U: merge in the main worktree
  end
  Note over U,H: next-issue drops the claim once the trunk holds the close
```

- In a zellij session, `cardinal-ui` does the user's part for a ready issue: `s` opens its worktree and a tab running
  `claude` on it ([ADR 0031](adr/0031-the-steering-ui-drives-zellij-from-outside.md), [steering-ui.md](steering-ui.md)); `f`
  on an issue `merge pending` pulls the trunk once its pull request was merged on the host, the only way it moves the
  trunk with `merge_back = "pull-request"`, or runs the local merge in the main worktree with `"local"`, then
  `cardinal check` there.
- The agent never creates, enters or leaves a worktree: a session entered with `EnterWorktree` or `claude --worktree`
  is isolated by Claude Code, which refuses every command it cannot prove stays there.
- The claim (`cardinal run issue-claim`, step 0 of `issue-workflow`) makes `cardinal run next-issue` skip the issue in every
  worktree, the main one included; a branch named after the issue (made by the former `start-issue`) still does too.
- The `workspace-lock` hooks keep one live session per worktree: a second thread on the same folder has its edits
  and commands refused. A project that turns the feature `workspace-lock` off loses that guard; the claim stays.
- `close-issue` runs in the worktree of the issue, never on an issue of another worktree; on a branch other than
  the trunk it leaves the claim `merge pending`, which `next-issue` drops once the trunk holds the close. A branch
  prioritizes only its own issues, so two branches never conflict over the order.
- With `merge_back = "local"`, `cardinal run rebase-issue <stem>` rebases a branch another merged issue left behind,
  with no stop since the branch was never pushed; lines both sides only added (two issues in one list of the roadmap),
  or adjacent lines each changed by one side, are settled, any other conflict aborts the rebase and stops the session on the files it names
  ([specs/rebase-issue.md](../specs/rebase-issue.md)). With `"pull-request"`, a branch never pushed is rebased the
  same way onto the upstream of the trunk (`rebase-issue <stem> --onto <remote>/<base>`, fetched first within 60
  seconds) before its first push, so its pull request opens on the trunk as the host holds it; a fetch that fails
  skips it.
  `merge-pull-request` runs `rebase-issue <stem> --onto
  <remote>/<base> --push` on a pull request in conflict, as the session does when the user asks to rebase an open pull
  request: when it rebases, it replaces the pushed branch with a lease on the head it read, with no local check, review
  nor question, the checks of the host verify it; when it refuses, the agent settles the conflicts, checks and reviews.
- `cardinal check` before the merge catches a hook the installed `cardinal` would refuse once merged; run the
  install it prints first.
- A worktree the former `start-issue` nested under `.claude/worktrees/` is still read by the project's own tools run
  on `.`: remove it with `cardinal run worktree close` once its branch is merged
  ([usage.md](usage.md#parallel-issues-in-worktrees)).

## Evaluating Cardinal

`skill:evaluate-harness` reads the session transcripts and the git history and reports, per Cardinal revision (or per model setup),
whether the agent got more efficient, the delivered work better and the rules better followed
([evaluation](evaluation.md)). A commit that changes `files/` names the
effect it should have in an `Expected-effect: <metric> <up|down>` line (`CLAUDE.md`); the report gives each one a
verdict, `confounded` when something else changed too. `skill:audit-instructions` reads the instructions the user
gave over time and proposes the skills, tools, hooks and rules worth adding; each validated proposal becomes an
issue. Its other mode reviews the shipped instructions for contradictions, duplicates, stale and mechanical
rules, then fixes the accepted ones one family per deliverable.
