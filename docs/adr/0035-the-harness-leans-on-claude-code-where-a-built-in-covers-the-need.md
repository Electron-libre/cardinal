# 0035. The harness leans on Claude Code where a built-in covers the need

Status: Accepted
Date: 2026-11-30

## Context

Cardinal grew while Claude Code added built-ins that cover part of its ground. A part of the managed content that
duplicates a built-in costs context in every session and can contradict the built-in it shadows. This inventory sets
every skill, rule, hook and tool of `files/` and `entries/.claude/settings.json` (the recipes of `files/cardinal/`
and the CI of `files/.github/` included) against Claude Code 2.1.332 (2026-11-30) and its system prompt.

Evidence, from the transcripts of this machine (1,313 sessions, 2026-09-09 to 2026-11-30, `cardinal run
session-metrics` and `cardinal run rule-breaches --summary`):

- Skill calls (calls, sessions): `code-review` 4,528 / 1,108, `commit-message` 898 / 895, `issue-workflow` 881 / 858,
  `update-docs` 713 / 694, `create-issue` 487 / 483, `write-spec` 345 / 344, `prioritize-issues` 6, `evaluate-harness`
  3, `audit-instructions` 2, `release` 2, `audit-code` 0 (written on 2026-11-27); `simplify` and `security-review` 0.
- Hook refusals: `read-hint` 368, review gate 263, workspace lock 22, AI attribution 2.
- Rules breached (sessions breached / applied): `scratch-outside-tmpdir` 564 / 962, `oversized-result` 169 / 963,
  `user-language` 98 / 963, `commit-attribution` 0 / 934, `review-before-commit` 5 / 935 (242 blocked).
- Fixed context of this repository: 5,186 bytes (`cardinal run fixed-context`), of which 3,797 are skill descriptions.

Decisions: **keep** (no built-in covers it, or the part enforces where the built-in only advises: an overlap of purpose
is not a duplicate), **slim** (keep what the harness adds, cut what the built-in already says), **drop**, **lean** (let
the built-in do it and remove the part).

### Skills

| Part | What it does | Built-in it may overlap | Evidence | Decision |
|---|---|---|---|---|
| `issue-workflow` | drives an issue: plan validated in the file, test first, review, commit | plan mode, `/code-review`, `/simplify`, `/ship`, auto memory, the question tool | 881 calls; 27.5 KB with `details.md`; reviews already go through `/code-review`; the plan lives in the issue to survive `/clear` and carry a signature, plan mode keeps it in the conversation; the questions stay in text (`ask_the_user_through_the_question_tool` abandoned: the tool failed in a session and a fallback to text was needed anyway) | **slim**: the rare branches to `details.md`; "memory" in step 1 narrowed to the memory files the `MEMORY.md` index points to (auto memory loads the index only) |
| `commit-message` + `conventional-commits.md` | message per the project convention, checked by `commit-check` | the git section of the system prompt (no format) | 898 calls; `commit-format` breached 19 / 934 | **keep** |
| `update-docs` | docs checklist after a change | none | 713 calls | **keep** |
| `create-issue` | issue file from the template, checked | none | 487 calls | **keep** |
| `write-spec` | spec from the template, traced | none | 345 calls | **keep** |
| `prioritize-issues` | orders the issues | none | 6 calls (the UI drives it) | **keep** |
| `release` | release commit and tag on the trunk | none | 2 calls | **keep** |
| `audit-code` | whole-repository audit (architecture, duplication, spec drift) | `/code-review` on a path finds bugs, not drift | new | **keep** |
| `audit-instructions` | proposes skills and hooks from the instructions | `/fewer-permission-prompts` (allow rules only) | 2 calls; proposes no allow rule | **keep** |
| `evaluate-harness` | measures the revisions | none | 3 calls | **keep** |

### Rules and `AGENTS.md`

| Part | What it does | Built-in it may overlap | Evidence | Decision |
|---|---|---|---|---|
| `scratch-files.md` | scratch files under `$TMPDIR` | the scratchpad directory the system prompt names and says to use | **contradiction**: two directories per session; `scratch-outside-tmpdir` breached in 564 of 962 sessions | **lean** on the scratchpad |
| `reports-to-the-user.md` | tables, no narration | "report outcomes faithfully" of the system prompt | none: the system prompt says nothing of the form of a report (compared line by line, see below) | **keep** (was slim) |
| `user-language.md` | the language of `cardinal.toml` | none (the system prompt has no project language) | `user-language` breached 98 / 963 | **keep** |
| `no-ai-attribution.md` | no attribution trailer | **contradiction**: the system prompt adds the attribution lines of a system reminder | 0 breaches in 934 sessions, after the attribution check of `commit-check` refused 2 attempts: rule and check hold together | **keep**, the check with it |
| `AGENTS.md` | points to the two rules above | none | 1 paragraph | **keep** |

### Hooks (`entries/.claude/settings.json`, 18 entries over 8 events)

| Part | What it does | Built-in it may overlap | Evidence | Decision |
|---|---|---|---|---|
| review gate (`check`, `record`, the native `pre-commit`, the deny rules) | no commit of an unreviewed diff | `/code-review` reviews, enforces nothing | 263 refusals, 242 commits blocked | **keep** |
| `lint-gate` (Stop) | no end of turn on a lint problem | none | — | **keep** |
| `format-code` (PostToolUse) | formats each edited file | none | — | **keep** |
| `language-hint` (Stop) | sends a reply in the wrong language back | none | — | **keep** |
| `read-hint` (PreToolUse Read) | one hint before a whole read of a large file | the `Read` tool says to read only the part needed | 368 refusals; `oversized-result` still breached 169 / 963: the advice alone is not followed | **keep** |
| `workspace-lock` (3 hooks) | one session per worktree | none (worktrees isolate, nothing locks); **contradiction**: `EnterWorktree` is offered, `issue-workflow` forbids it | 22 refusals | **keep**, the skill's ban stays |
| `session-scratch` (2 hooks) | creates and removes `$TMPDIR` | the scratchpad of the system prompt | see `scratch-files.md` | **lean**, or kept only to point `TMPDIR` at the scratchpad and remove it at the end: step 1 of the issue chooses |
| `session-wait` (6 hooks) | marks the waiting sessions for `cardinal-ui` | `ListAgents` lists the sessions, not which one waits | feeds the UI | **keep** |
| `update-notice` (SessionStart) | a newer harness release is out | none | — | **keep** |
| allow rules `cardinal run *`, `cardinal check`; ask rules of the release | no prompt for the tools, a prompt for a release | `/fewer-permission-prompts` proposes allow rules from the transcripts | covers the harness's own commands only | **keep** |

### Tools of `cardinal run`

The issue tools (`issue-claim`, `next-issue`, `close-issue`, `check-issue`, `roadmap`, `rebase-issue`), the spec and
size tools (`check-specs`, `spec-coverage`, `deliverable-size`, `file-size`, `review-target`,
`project-check`), the commit and release tools (`commit-check`, `check-commits`, `release`, `waive-review`), the
measures (`session-metrics`, `rule-breaches`, `delivered-quality`, `fixed-context`, `cardinal-changes`,
`cardinal-report`, `audit-sources`) and `status-line` act on files and transcripts Claude Code does not know:
**keep**. `status-line` is the command the built-in status line runs, not a duplicate of it.

`worktree` (`open`, `close`, behind the recipes `open-worktree` and `close-worktree`) overlaps `EnterWorktree` and
`claude --worktree`, which create a worktree under `.claude/worktrees/`. **keep**: it opens the worktree next to
the main one with no issue (ADR 0023) for the user, and the session launched there claims its issue; the agent never
creates a worktree (ADR 0011), which the built-ins would have it do.

The other recipes of `files/cardinal/` are shortcuts to these tools: **keep**. The CI of `files/.github/` runs
`cardinal check`, `check-specs` and, on a pull request, `check-commits`; a review action on GitHub would review the
code, not check the copies, the specs or the messages: **keep**.

### Not a duplicate, named to the user

`/ship` and `/steward` start only from a line the user types: the "Merge back" of a `pull-request` project keeps its
push and pull request; `/security-review` covers nothing of the harness.

### Flagged contradictions with the system prompt

1. The scratch directory (above): the cut of the milestone.
2. The attribution lines: the rule overrides them, measured.
3. `EnterWorktree`: the skill forbids it, ADR 0011 and 0022 hold.
4. "Commit or push only when the user asks": handing over an issue in autonomous mode asks for its local commits;
   pushing stays asked.
5. The word "autonomous mode" of `issue-workflow` sits next to the "auto mode" of Claude Code (a permission mode):
   different things, one letter apart.

## Decision

The parts marked keep stay. The cuts are the issues of the milestone "Lean on Claude Code":

- the scratch rule and hooks lean on the scratchpad (`write_scratch_files_to_the_scratchpad_of_claude_code`);
- `issue-workflow` is slimmed (`slim_the_issue_workflow_skill`);
- the paraphrases of the system prompt, `reports-to-the-user.md` first, are cut to what the harness adds
  (`drop_the_instructions_the_claude_code_prompt_already_gives`).

The comparison that issue made, line by line against the system prompt of Claude Code 2.1.332, found no paraphrase
to cut. `reports-to-the-user.md` sets the form of a report (tables, no narration of the steps, no repeat of the diff
or the issue, a stop keeps its content), which the system prompt does not cover: it only says to report outcomes
faithfully and not to narrate the options left aside. The "no push, deletion or history rewrite unasked" of
`issue-workflow` and the "never push" of `release` restate "commit or push only when the user asks" to say that the
autonomous mode or a release request is not that ask: the harness adds that, so they stay. Nothing was cut, and the fixed context of the rules is unchanged (1,367 bytes).

A part that enforces stays even when a built-in shares its purpose. The inventory is redone when a Claude Code
release adds a built-in in the ground of the harness, naming the version it was made against.

## Consequences

The milestone has its cuts and no others; the fixed context falls only through them (the skill descriptions, 3.8 KB,
are not a duplicate of any built-in). The rules that contradict the system prompt stay: the attribution rule,
measured to hold with its check, and the ban on `EnterWorktree`, not measured (no rule of `rule-breaches` counts its
calls). Both stay listed here so a later inventory does not mistake them for drift.
