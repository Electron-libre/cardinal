---
id: REV
status: accepted
adrs: [0004, 0005, 0041]
---

# Code review gate

## Intent

The code of an issue is reviewed once, as a whole, by an agent that did not write it, and the issue closes only once
that review returned its findings; a commit outside an issue waits for such a review of its own diff. The native git
`pre-commit` hook and `close-issue` check the review; the Claude hook records it and refuses what would skip the
native one. The gates catch the mistakes of a cooperative agent, not deliberate bypasses (ADR 0005).

## Requirements

### Behaviour

- **REV-23** (deterministic) `record` must count a review only once it returned its findings: it writes the marker when the `PostToolUse` event of the `Skill` call of `code-review` holds a `tool_response` with `success` true, `status` `forked`, a `result` text and no `background` true.
- **REV-27** (deterministic) For any other successful `Skill` call of `code-review` (loaded in the conversation, or left running in the background), `record` must leave the marker as it was, exit 2 and tell the agent on stderr that this review does not count and to run it from a separate agent.
- **REV-24** (deterministic) `native` must let a commit through with no review while the worktree holds the claim of an issue (a ref under `refs/cardinal/claims/` whose `worktree` is that worktree, in the state `working`, its session ended or not) made on the branch checked out, and `issues/<stem>.md` names a base commit git resolves, since REV-25 then checks the review when the issue closes; a waiver of the worktree is spent by that commit all the same.
- **REV-25** (deterministic) `close-issue issues/<stem>.md` must refuse, exit 1 and change nothing when the changes since the commit on the `Base commit:` line of the issue (the work tree against that commit, untracked files included, outside `issues/`) hold a file the last recorded review never saw, when that review started from a commit that is not that base nor an ancestor of it, or ended at a strict ancestor of it, or at a commit `HEAD` does not descend from, when git cannot tell what changed, or when the plan is validated (`Plan: validated`) and no `- Base commit:` line of the `# Tracking` names a commit git resolves; it must name the first such file or the cause, and the review to run.
- **REV-28** (deterministic) `close-issue` must close an issue with no check of its review when its plan was not validated and it names no base git resolves, when nothing changed outside `issues/`, when the project turns off the feature `review-gate`, or when the waiver of the worktree lets it through, which it stamps as `native` does; it prints that the review was not checked in the first case, and that the user waived it in the last.
- **REV-29** (deterministic) Once an issue closed on a review, `close-issue` must accept that review for another issue only while no file outside `issues/` changed since that close: a file the close rewrote (CLS-1, CLS-2, CLS-8), which counts as seen, or left uncommitted has not changed while it keeps the content it had then.

### Contract

- **REV-26** (deterministic) The marker must hold the commit the review started from and the files changed since it (the work tree against it, untracked files included): the commit `<base>` resolves to when the `args` of the `Skill` call hold the words `git diff <base> --` (`<base>`, or the whole command, in quotes or backticks or not), else `HEAD`.
- **REV-1** (deterministic) withdrawn: the native hook judges the repository git resolved (REV-9); the command text is no longer read for it.
- **REV-2** (deterministic) withdrawn: see REV-1.
- **REV-3** (deterministic) withdrawn: see REV-1.
- **REV-4** (deterministic) withdrawn: see REV-1.
- **REV-5** (deterministic) withdrawn: see REV-1.
- **REV-6** (deterministic) withdrawn: see REV-1.
- **REV-7** (deterministic) withdrawn: see REV-1.
- **REV-8** (deterministic) withdrawn: see REV-1.
- **REV-9** (deterministic) `cardinal run review-gate native` (run by the native `pre-commit` hook) must judge the repository git resolved for the commit (the `GIT_DIR` and work tree git passes, or the current directory when it passes none), never the text of a command, and must refuse a commit while the diff holds a file the last recorded review never saw, except when there is nothing to commit, when the diff is under `issues/` only, when what the commit records (the index git commits, against `HEAD`) is not empty and lies under `issues/` only, whatever else the work tree holds, when the worktree holds a claim (REV-24), or as REV-20 says (both `issues/` exceptions only while the project keeps the feature `issue-files` on, FEA-36), or when the waiver of the repository lets it through.
- **REV-10** (deterministic) `native` must exit non-zero when it refuses and zero otherwise, and its refusal must tell the agent to run `/code-review low` on the diff from a separate agent. A waiver it cannot read or cannot stamp must let nothing through: `native` must judge the commit as if there were no waiver, and a refusal must then also tell the agent to ask the user to fix that waiver, naming its path.
- **REV-11** (deterministic) `native` must judge a linked worktree by its own marker and waiver (the git directory of that worktree), and a repository reached through `--git-dir` by that git directory.
- **REV-12** (deterministic) `check` must refuse a `git commit` line carrying `--no-verify` or `-n` (also in a bundle of short options such as `-nm`; `-am` and a `-n` inside a quoted message are not one), and a line that sets `core.hooksPath` (`-c core.hooksPath=…`, `--config-env=core.hooksPath=…`, `git config core.hooksPath …`), since they skip the native hook; the message must say why.
- **REV-13** (deterministic) withdrawn: the deny rules of the seeded settings (REV-19) and the instruction of the issue workflow replace the reading of the command text.
- **REV-14** (deterministic) withdrawn: see REV-13.
- **REV-15** (deterministic) The path `git rev-parse --git-path claude-review-waived` gives from a linked worktree must be the waiver `native` reads for that worktree, not the one of the main worktree.
- **REV-16** (deterministic) withdrawn: see REV-1.
- **REV-17** (deterministic) `cardinal run waive-review` must create the waiver at the path `git rev-parse --git-path claude-review-waived` gives from the directory it runs in, so that `native` finds it for that worktree (the main one or a linked one, as REV-15), and must print that path; the waiver must be empty, a waiver already there emptied (a stamp a commit spent would make `native` drop it), and it must change nothing else in the repository. The recipe `waive-review` of `cardinal/review.just` must run it.
- **REV-18** (deterministic) withdrawn: see REV-13.
- **REV-19** (deterministic) The managed entries of `.claude/settings.json` (`entries/.claude/settings.json` of the source, SYN-29) must hold the `permissions.deny` rules `Bash(just waive-review)`, `Bash(just waive-review *)`, `Bash(cardinal run waive-review)`, `Bash(cardinal run waive-review *)` and `Edit(//**/claude-review-waived)`, so that Claude Code refuses the agent the recipe, the tool (which the managed allow rule `Bash(cardinal run *)` would otherwise approve) and an edit of the waiver.
- **REV-20** (deterministic) `native` must let through a commit whose recorded diff (the index git commits, against `HEAD`) holds, outside `issues/`, only modified regular files, of the text files `close-issue` rewrites and with their mode kept, each equal, in the index, to its `HEAD` content once the references of CLS-1 and CLS-2 are rewritten for the stems `<stem>` whose `issues/<stem>.md` the index deletes and whose `issues/done/<stem>.md` it adds, and, in a `roadmap` document, with each of the milestones of CLS-8 set `done` or not, the existence of each listed issue read in the index, never in the text of the roadmap alone; any other change outside `issues/` (an added, deleted or binary file, a submodule, a changed mode, a file `close-issue` never rewrites, an edit on a line or elsewhere in such a file) must leave the commit to REV-9. It applies only while the project keeps the feature `issue-files` on (FEA-36).
- **REV-21** (deterministic) `check` must refuse a line holding a `git add` that stages every file, with `-A` (alone or in a bundle of short options), `--all`, or `.`, `./` or `:/` among its arguments and no `-n` nor `--dry-run` (its global options skipped, in any command of a chained line such as `git add -A && git commit`), since it stages personal and unrelated files with the deliverable; a quoted string, the body of a here-document and a comment are no command; its message tells the agent to add the files of the deliverable by name.
- **REV-22** (deterministic) `cardinal run waive-review` must refuse, exit non-zero and create no waiver, when the project turns off the feature `review-gate`, since `sync` then leaves out the deny rules of REV-19 that keep it from the agent.

## Scenarios

- **REV-H1** (happy; REV-24, REV-23, REV-25) Given an issue the agent claimed, when it commits each deliverable, then
  each commit goes through with no review; when a separate agent then reviewed the whole issue and returned its
  findings, the issue closes.
- **REV-H2** (happy; REV-9, REV-10, REV-23, REV-27) Given a change outside any issue, when the agent commits it with no
  review, then the commit is refused with the review to run; once a separate agent returned its findings, it goes
  through.

- (REV-27) Given a `code-review` call whose response is `{"success": true, "commandName": "code-review"}` (the skill loaded in the conversation), when `record` reads it, then it exits 2 and an older marker is unchanged; the same with `"status": "forked", "background": true`.
- (REV-24) Given a claim of another worktree only, when an unreviewed change is committed, then the commit is refused.
- (REV-25) Given an issue reviewed from its base, when a fix then changes a file the review saw, then the issue closes; when it adds a file the review never saw, `close-issue` exits 1, names that file, and the issue stays in `issues/`.
- (REV-25) Given two issues chained and one review started from the base of the first, then both close, the roadmap the first close rewrote included; given a review of the last commit only, then none does.
- (REV-29) Given an issue closed on its review, when the next one changes a file that review saw, then `close-issue` refuses it until its own review, whether both were planned together or not.
- (REV-29) Given a document the close of an issue rewrote, when the next issue edits it, then `close-issue` refuses that issue until its own review; given a file of the user left untracked through both closes, then both close.
- (REV-24) Given a claimed issue with no base yet, or a commit made on another branch of its worktree, then the commit waits for its own review.
- (REV-24) Given an issue closed on its branch (`merge pending`), when the agent commits a fix there, then the commit waits for its own review.
- (REV-26) Given the args `high git diff 'abc123' -- ':/'`, then the marker starts from the commit `abc123`; given `low`, `high abc123` or `high 'abc123' -- ':/'` (both can be read as that commit alone), then from `HEAD`.
- (REV-9) Given a commit whose repository the command text does not name readably, when that repository holds an unreviewed change, then the native hook refuses it, since git resolved the repository.
- (REV-9) Given a modified file nobody reviewed, when only an issue file is staged and committed (`git add issues/x.md` then `git commit`, or `git commit -- issues/x.md`), then the native hook lets it through; `git commit -a` is still refused.
- (REV-20) Given `issues/foo.md` moved to `issues/done/foo.md` by `close-issue` and `ROADMAP.md` rewritten by it, when both are staged and committed with no review, then the native hook lets the commit through; with `ROADMAP.md` also setting `done` the milestone whose last open issue was `foo` (CLS-8), it passes too; with `ROADMAP.md` also setting `done` a milestone that does not list `foo` and whose issues are all closed, it passes too, and with only one of the two put back to `in issues`; with `ROADMAP.md` setting `done` a milestone that still lists an open issue or lists no issue, or one rewritten link next to an edited word, it is refused.
- (REV-22) Given `disabled = ["review-gate"]` in `.claude/cardinal.toml`, when `cardinal run waive-review` runs, then it exits 1, says the feature is off and creates no `claude-review-waived`.
- (REV-11) Given a linked worktree reviewed and the main worktree not, then a commit in the linked worktree passes.
- (REV-12) Given `git commit -m "fix -n"` or `git commit -am x`, then neither counts as `-n`: the Claude hook lets it through.

## Non-goals

- Judging the review: its findings, whether it read the whole diff, or whether each finding was fixed.
- A file changed while the review runs: the marker is taken when the findings return, so `record` and `native` tell the agent to change no file until then.
- A deliverable added after the review in files it saw: as for a fix, the gate compares files, not lines.
- The issue another session claimed in the same worktree and never closed: its claim lets the commits through until it is released.
- A deliberate bypass, or an unlikely command of a cooperative agent that slips past a gate (ADR 0005): `just -f x waive-review`, `cardinal tool waive-review` (the entry point `cardinal run` forwards to, with no deny rule of its own), a waiver written by `touch` or a script, a variant of `--no-verify` the Claude hook does not read.
- Stopping `--no-verify` or `core.hooksPath` outside the Claude hook, a commit made by another tool, or an edited or deleted `.git/hooks/pre-commit`: the native hook is a last resort, not a barrier.
- A repository without the native hook: no review is required there; `cardinal check` reports a missing hook (SYN-23), `sync` says it installs none under `core.hooksPath` (SYN-22).
