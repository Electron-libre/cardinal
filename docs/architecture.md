# Architecture

How Cardinal is built. This page covers the sync, the binary and the hooks; two pages hold the detail:

- [gates.md](gates.md): the review gate and the code hooks.
- [evaluation.md](evaluation.md): how Cardinal is judged from the transcripts and the replay runs.

## What is shared, and how

A consumer project holds a `.claude/cardinal.toml`: the `[cardinal]` table (`source`, `rev` for a git source, and the
`disabled` features) and its own values (`[project]`, read by the tools and the skills). `cardinal sync` reads the source, writes three kinds of
files, records them in the lock and installs the review gate
([ADR 0001](adr/0001-shared-harness-synced-by-a-rust-tool.md), spec [`specs/sync.md`](../specs/sync.md)):

```mermaid
flowchart LR
  toml[".claude/cardinal.toml<br/>source, rev, disabled"] --> sync["cardinal sync"]
  subgraph source
    files["files/"]
    seed["seed/"]
    entries["entries/.claude/settings.json"]
    features["features.toml"]
  end
  files --> sync
  seed --> sync
  entries --> sync
  features -.->|"left out when disabled<br/>(FEA-3)"| sync
  sync -->|"copied, same path<br/>(SYN-1 to SYN-3, SYN-5 to SYN-8)"| managed["managed files"]
  sync -->|"copied once, if missing<br/>(SYN-4)"| owned["project-owned files"]
  sync -->|"entries merged<br/>(SYN-29 to SYN-36)"| settings[".claude/settings.json"]
  sync -->|"installed, removed<br/>(SYN-18 to SYN-23, SYN-60)"| gate[".git/hooks/pre-commit"]
  sync --> lock[".claude/cardinal.lock"]
  lock -.->|hashes compared| check["cardinal check"]
```

| Kind | From | Examples | Owner |
|---|---|---|---|
| Managed | `files/` | skills, `.claude/rules/` (always-on rules, loaded at launch with no import), `.claude/.gitignore` (ignores the personal configuration), `cardinal/cardinal.just` and the `cardinal/<part>.just` it imports when present (the recipes of a part a feature may leave out), `AGENTS.md`, `specs/README.md`, the CI workflow and its `install_cardinal.sh` | the source: an edit in a project is a conflict |
| Seeded | `seed/` | `.claude/cardinal.toml` defaults, `.claude/settings.json`, `.claude/update-docs-map.md`, `justfile`, `ROADMAP.md` (the milestones the `roadmap` key points at), `CHANGELOG.md` (the header of the sections `release` writes) | the project, from the first copy |
| Entries | `entries/.claude/settings.json` | the hooks, the deny rules of the review waiver, the allow rule of `cardinal run`, the ask rules of `release` and of `gh pr merge` | the source, inside a file the project owns ("Hooks and their declaration") |

`.claude/cardinal.lock` records the hash of each managed file and each managed entry as written, and the format of
the source it was synced from. A managed file whose hash differs from the lock was edited locally: `sync` reports a
conflict instead of overwriting it and `check` fails. The fix belongs in this repository, then `sync` everywhere;
there is deliberately no merge.

A source may group managed files and entries into named features in `features.toml`; a project lists those it
turns off in the `disabled` list of its `[cardinal]` table, and `sync` handles them as content the source does not
manage, so the removal, conflict and lock rules above apply unchanged and `check` knows nothing of features; `sync`
refuses a `disabled` list that turns off a feature one left on `needs`
([ADR 0025](adr/0025-a-project-turns-off-a-feature-at-sync.md), spec [`specs/features.md`](../specs/features.md)).

Everything that differs between projects is a value of `.claude/cardinal.toml`, not code:

| Read by | Keys |
|---|---|
| the tools | `commit_scopes`, `root_docs`, `skipped_dirs`, `spec_files`, `internal_dirs`, `spec_max_requirements`, `spec_max_bytes`, `spec_max_intent`, `release_breaking_files`, `changelog_hidden_scopes`, `roadmap_archive` (`release`) |
| the hooks, `project-check` and `release` | `lint_command`, `lint_files`, `format_command`, `format_files`, `check_command`, `release_version_command` |
| `deliverable-size`, `file-size` | `deliverable_size_limit`, `issue_size_limit`, `file_size_limit` |
| `cardinal` itself | `fixed_context_budget`, and `disabled` of the `[cardinal]` table |
| the tools and the skills | `roadmap` (`next-issue`, `roadmap`, `close-issue`, `release`, `review-gate`, `delivered-quality`), `architecture` (`delivered-quality`), `user_language` (`language-hint`, `rule-breaches`), `merge_back` (`next-issue`, for `cardinal-ui`, which reads it itself when `next-issue` prints none) |
| the skills, through the agent | `test_conventions`, `confidential`, `merge_back` (`issue-workflow`) |

The tools read the `[project]` table through one reader, `ProjectTable` (`crates/cardinal/src/project_table.rs`): a
missing file or key is an absence, a file that cannot be read or parsed, or a key of another type, is an error naming
the file and the key. The hooks, `delivered-quality`, `next-issue` and `rule-breaches` take that error for the
default, as their specs say (`next-issue` prints a `merge_back` of `null` instead, NXT-19), and `project-check` for an unset `check_command` (PCK-2); the other tools report it
(`close-issue` refuses to close, CLS-10). `fixed_context_budget` and `user_language`, read with the other tables of
the file and with `.claude/cardinal.local.toml`, keep their own readers. `cardinal-ui`, which does not link `cardinal`, reads `merge_back` itself with
the rules of NXT-19 when `next-issue` prints none (SUM-6): a change of those rules changes both.

The change-to-documents table of `update-docs` is the project's `.claude/update-docs-map.md`. Anything else
project-specific (a quality benchmark, a smoke test, the language-specific recipes of the `justfile`) stays in the
project.

A preference of the person rather than of the project (`user_language`) is read first from the `[project]`
table of `.claude/cardinal.local.toml`, a file each person writes, git ignores and Cardinal never manages, then from
`.claude/cardinal.toml`, which keeps the default
([ADR 0018](adr/0018-personal-preferences-live-in-a-git-ignored-file.md)). `ui_sessions` is read from the personal file of the
main worktree only, by `cardinal-ui` (SUB-6).

## Sources

A source is a directory (relative to the project) or a git repository: a URL, or a path ending with `.git` (SYN-49),
read as the absolute `file://` URL of that path from the project root (SYN-50). A git source is cloned in
`<cache>/cardinal` (`<cache>` an absolute `XDG_CACHE_HOME`, else `$HOME/.cache`, the rule of `cardinal-state`) and checked out at `rev` (default: the remote's default branch), which pins a commit, not
a moving name ([ADR 0002](adr/0002-rev-pins-the-resolved-commit.md)). `cardinal update [--rev <name>]` resolves a name
to a commit, previews the sync, and only then syncs and writes the commit to `rev` (SYN-11 to SYN-17); once it changed
a file, it names `skill:commit-message` as the next step (SYN-61). A local directory has no revision. `check` compares
the project with its lock and never reads the source.

A source declares the format of its managed content in `cardinal-format`; `cardinal` reads up to the `FORMAT` compiled
in it and refuses a higher one, as well as a source below the format 5 (the issues ordered by `issues/queue.md`,
ADR 0020). A source that raises its format declares the names and seeded texts it replaced in `migrations/<n>.toml`
(`crates/cardinal/src/migration.rs`, ADR 0014, ADR 0017); [usage.md](usage.md#formats-and-migrations) says what each
command does with them.

## Tools and their binary

The tools of Cardinal (hooks, checks, issue tools, transcript readers) are modules of the `cardinal` crate, one per
tool under `crates/cardinal/src/tools/`, listed in `TOOLS`
([ADR 0010](adr/0010-the-tools-ship-in-the-harness-binary.md), spec
[`specs/tool-binaries.md`](../specs/tool-binaries.md)). A hook, a recipe or a skill calls `cardinal run <tool> [args]`.
A consumer needs only `cardinal` (ADR 0028; the recipes of `cardinal/` are optional aliases), and Rust only for a
commit with no published binary. The tests of the tools and of the shared content (`tests/skills.rs`,
`tests/skills_features.rs`, `tests/skills_recipes.rs`, `tests/settings_hygiene.rs`) are the `cargo test` of this repository; consumers run none. Every git command of the
crate is built by `crates/cardinal/src/git.rs` and run by it, whose failure names the command, its exit code and the
first line of its stderr, but those of `update-notice`, run with a deadline of their own; `worktrees` of `crates/cardinal/src/tools/worktree.rs` is the one reader of `git worktree list`.

The installed `cardinal` is only a launcher (`crates/cardinal/src/run.rs`): it finds the pinned revision and replaces
itself (`exec`) by that revision's binary, so input, output and exit code are the tool's. A reader that closes stdout
early (`| head`) ends it by `SIGPIPE`, as it ends `cat`, never by a panic (BIN-23, BIN-24).

```mermaid
flowchart TD
  hook["hook, recipe or skill:<br/>cardinal run TOOL"] --> find["nearest .claude/cardinal.toml<br/>(else CLAUDE_PROJECT_DIR)"]
  find -->|git source| cached{"binary of the<br/>commit cached?"}
  cached -->|yes| exec["exec the binary:<br/>tool TOOL args"]
  cached -->|no| download["release asset and its .sha256 (curl):<br/>cardinal-COMMIT, else harness-COMMIT"]
  download -->|digest matches| exec
  download -->|"digest differs (BIN-10)"| fail["fails,<br/>installs nothing"]
  download -->|"any other failure:<br/>no release, not GitHub, no network"| cargo["cargo install --git<br/>--rev COMMIT"]
  cargo -->|built| exec
  find -->|local directory| build["cargo build -p cardinal<br/>(last good build if it fails)"]
  build --> exec
  find -->|none found| exit3["exit 3:<br/>never blocks the agent"]
  cargo -->|fails| exit3
```

| Exit | Meaning |
|---|---|
| the tool's | the tool ran |
| 1 | a drift or a conflict of `sync` and `check` |
| 2 | a hook refuses (Claude Code blocks on it) |
| 3 | the launcher could not run the tool, or `init`, `sync`, `update`, `check`, `upgrade` failed (BIN-7, BIN-14, BIN-17, SYN-37) |

- **Cache**: `<cache>/cardinal/bin/<commit>/<target>/cardinal`, or `<cache>/cardinal/bin/local-<hash of the
  path>/cardinal` for a local source, written next to their place and renamed (BIN-4). A `rev` that is no commit hash
  (a branch, from `init --rev`) resolves in the clone `sync` left (`<cache>/cardinal/<hash of the URL>`), without a
  fetch. `sync` and `update` fetch the binary ahead.
- **Before the rename**: the binary was named `harness`. A commit from before it is fetched from its
  `harness-<commit>` release, or built by a `cargo install` of the package `harness` (BIN-3, BIN-5); a later one names the package `cardinal`,
  since the repository holds others (`cardinal-ui`).
- **An older launcher**: the launcher is not of the pinned revision, so a hook running a subcommand it does not know
  cannot run. `check` names the install to run (BIN-15) and `update` refuses such a revision (BIN-16,
  `crates/cardinal/src/launcher.rs`): `cardinal upgrade <source> <commit>` at a pinned commit, which fetches the
  binary as `run` does and renames it over the launcher (BIN-19), else a `cargo install --force` (BIN-20). A binary
  pinned before BIN-7 exits 2 instead of 3 on a tool it does not know, and a launcher installed before BIN-17 on a
  subcommand it does not know: the hook then refuses.

This repository publishes the binaries (`.github/workflows/release.yml`, its own, not managed): each push to the main
branch builds `cardinal` for `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl` (static, so they run whatever
the glibc) and `aarch64-apple-darwin`, and creates the release `cardinal-<commit>` with each binary and its `.sha256`.
The CI of a consumer (`.github/install_cardinal.sh`) reads `source` and `rev` with the runner's Python 3.11+
(`tomllib`, SYN-56), then installs that asset, or builds it with `cargo` when there is none, so its jobs need no Rust
when the source publishes the commit. A version tag `v<X.Y.Z>`, made by `release` (`specs/release.md`), builds
nothing: it only names a commit a consumer can pin (`cardinal update --rev v0.2.0`).

## Hooks and their declaration

| Event | Matcher | Tool | Does | Spec |
|---|---|---|---|---|
| `PreToolUse` | `Bash` | `review-gate check` | refuses a command that would skip the git hook, or a `git add` of every file, judged as rule `stage-everything` of `rule-breaches` (`tools/shell.rs`) | [`review-gate.md`](../specs/review-gate.md) REV-12, REV-21 |
| `PreToolUse` | `Bash\|Edit\|Write\|NotebookEdit` | `workspace-lock check` | takes the lock of the worktree, or refuses the call while another live session with work in progress holds it (a clean holder, one continued in the calling session, or a fork the user left for it, hands it over, with its claims) | [`workspace-lock.md`](../specs/workspace-lock.md) |
| `PreToolUse` | `Read` | `read-hint` | denies once per file and session a whole read whose result would hold more than 25,000 bytes (the threshold of rule `oversized-result` of `rule-breaches`), naming its size and the range options; the same call repeated goes through, but for an output Claude Code saved under `tool-results/`, denied each time with the parts to read | [`read-hint.md`](../specs/read-hint.md) |
| `SessionStart` | | `workspace-lock start` | takes the lock, or tells the agent the worktree is busy | [`workspace-lock.md`](../specs/workspace-lock.md) WSL-5, WSL-10, WSL-11, WSL-12, WSL-13 |
| `SessionStart` | | `update-notice` | shows the user (a `systemMessage`, out of the agent's context) the latest `v<X.Y.Z>` tag of a git source the pinned `rev` lacks, with the `cardinal update` to run; one query of the source a day, recorded under `<cache>/cardinal/update-notice/`, 3 s for all its git commands, silent under CI, in a resumed session, a linked or dirty worktree and on any failure | [`update-notice.md`](../specs/update-notice.md) |
| `SessionStart` | | `session-scratch start` | exports as `TMPDIR` to the `Bash` commands of the session (`CLAUDE_ENV_FILE`) the scratchpad Claude Code names in its input (`scratchpad_dir`, made again when missing), else a `<tmp>/claude-scratch-<session id>/` it creates (`claude -p` has no scratchpad), and removes the directories and marked scratchpads of the sessions dead and unchanged for a day | [`session-scratch.md`](../specs/session-scratch.md) |
| `SessionEnd` | | `workspace-lock release` | releases the lock of the session | [`workspace-lock.md`](../specs/workspace-lock.md) WSL-6 |
| `SessionEnd` | | `session-scratch end` | removes the scratch directory, or the scratchpad it exported, of the session, unless it holds `cardinal-keep` | [`session-scratch.md`](../specs/session-scratch.md) SCR-2 |
| `PostToolUse` | `Skill` | `review-gate record` | records what the code review saw, once it returned its findings | [`review-gate.md`](../specs/review-gate.md) REV-23 |
| `PostToolUse` | `Edit\|Write` | `format-code` | formats an edited file with the project's format command, else `cargo fmt` the project of an edited `.rs` file | [`format-hook.md`](../specs/format-hook.md) |
| `Stop` | | `lint-gate` | blocks the end of a turn while the project's lint (else clippy) reports a problem | [`lint-gate.md`](../specs/lint-gate.md) |
| `Stop` | | `language-hint` | sends the agent back once when its last reply is not in the `user_language`, judged as rule `user-language` of `rule-breaches` (`tools/language.rs`) | [`language-hint.md`](../specs/language-hint.md) |
| `Stop`, `Notification` | | `session-wait wait` | marks the worktree as waiting for the user (`cardinal-waiting` of its git directory: session, since, reason), for `cardinal-ui` | [`session-wait.md`](../specs/session-wait.md) |
| `UserPromptSubmit`, `PostToolUse`, `PostToolUseFailure`, `SessionEnd` | | `session-wait work` | removes the wait mark of the session, but on the event of a subagent | [`session-wait.md`](../specs/session-wait.md) SWT-2 |
| git `pre-commit` | | `review-gate native` | refuses a commit outside a claimed issue whose diff the review never saw | [`review-gate.md`](../specs/review-gate.md) REV-9, REV-24 |

How each works: [gates.md](gates.md). `format-code`, `lint-gate`, `language-hint`, `read-hint`, `update-notice`, the `review-gate` hooks, the
three `workspace-lock` hooks, the two `session-scratch` hooks and the `session-wait` hooks are also features of `features.toml` a project turns off with `disabled` (FEA-16,
FEA-23, FEA-35, RDH-6, UPN-12, SCR-10, [`features.md`](../specs/features.md)); `issue-claim` stays with the lock off.

Claude Code runs a hook only once declared in `.claude/settings.json`, which is seeded and then owned by the project.
The source therefore declares what it manages in `entries/.claude/settings.json`: the hooks above, the
`permissions.deny` rules of the review waiver, its recipe and its tool ([ADR 0007](adr/0007-sync-manages-entries-of-the-seeded-settings.md),
`crates/cardinal/src/entries.rs`) and the `permissions.allow` rules `Bash(cardinal run *)` and `Bash(cardinal check)` the managed skills need
([ADR 0013](adr/0013-sync-manages-the-allow-rules-too.md)), narrowed by the `permissions.ask` rules
`Bash(cardinal run release *.*)` and `Bash(just release *.*)`: the agent proposes a release unprompted, it writes one only once the user approves; and
`Bash(gh pr merge *)`: `skill:merge-pull-request` merges a pull request only once the user approves ([ADR 0038](adr/0038-the-agent-merges-a-pull-request-only-on-a-confirmed-step.md)). `sync` adds the entries the settings lack, removes those
the source dropped when they are unchanged, records them in the lock, and leaves every other key as the project wrote
it (SYN-29 to SYN-36). There is no separate file to own instead: Claude Code reads one shared settings file per
project, besides the personal `settings.local.json`.

`check`, `sync` and `update` warn, and never fail, when:

- the settings lack a deny rule of the waiver, run a hook under `.claude/hooks/` the project no longer has, or leave
  the attribution on (SYN-24 to SYN-27);
- Claude Code keeps the transcripts less than a year outside CI (SYN-28, `settings::retention`), since the evaluation
  reads the transcripts of several revisions; a project that turns off `harness-measure` leaves the user settings
  unchecked (FEA-28);
- the fixed context of the work tree (the memory files a session loads at launch and their imports, the skill
  descriptions, measured by `memory.rs` as `fixed-context` measures a revision) exceeds the `fixed_context_budget`
  (SYN-38, SYN-39, `budget.rs`): always-on text only grows unless something bounds it.

A test of the crate (`every_tool_the_shared_harness_runs_exists`) fails when a declared hook, a recipe or a skill runs
a tool `cardinal run` does not know.

## Parallel issues

Two agents can drive two issues at once, each in its own worktree (one the user opens on the branch they
pick, with `git worktree add` or `cardinal run worktree open`, next to the main one): separate working tree and index, shared
object store ([ADR 0003](adr/0003-one-worktree-per-issue.md),
[ADR 0023](adr/0023-worktrees-open-next-to-the-main-one-with-no-issue.md),
[ADR 0011](adr/0011-the-user-opens-the-issue-worktree.md), spec
[`specs/parallel-issues.md`](../specs/parallel-issues.md)). The steps are in
[workflow.md](workflow.md#parallel-issues); the design:

- **Tool**: `cardinal run worktree` (`cardinal run worktree open`, `cardinal run worktree close`), `issue-claim`, `workspace-lock`,
  `next-issue`, `close-issue` and `rebase-issue`.
- **Pool**: `cardinal-ui` lends its issues the worktrees `<repo>-1` to `<repo>-<n>` (`worktree_pool`, 3 by default, the
  personal configuration first) with `cardinal run worktree lend <stem>`: the first free one (detached at a revision the trunk holds, clean, its
  session stale) is switched to a branch cut from the trunk, else the next one opened; its end hands it back with
  `cardinal run worktree release <path>`, which detaches it at the trunk and deletes the merged branch under the
  refusals of `close` (`tools/worktree/pool.rs`, PAR-22 to PAR-24,
  [ADR 0040](adr/0040-the-steering-ui-reuses-a-bounded-pool-of-worktrees.md)). Claude Code files the history of a
  session under its directory: the pool keeps the history of a repository in a few projects, and each worktree its build.
- **Taken** is the worktree itself, or a branch holding commits not on the main branch (PAR-3): `next-issue` reads
  `git for-each-ref` and `git worktree list`, so every worktree sees it and no file needs cleaning. Whether a branch
  is merged is one rule, `merge_state` of `cardinal-state` (`merge-base --is-ancestor`, `git cherry`, `git merge-tree
  --write-tree`), shared with `cardinal run worktree close` and the end of a merged worktree in `cardinal-ui` (SUE-3);
  when git cannot tell, each counts the branch as not merged. A leftover branch with neither is listed `Stale:` for `cardinal run worktree close` to clean (PAR-4,
  PAR-6).
- **Claim**: `cardinal run issue-claim issues/<stem>.md` takes the ref `refs/cardinal/claims/<stem>` by
  compare-and-swap (`git update-ref <ref> <blob> ""`) for the session of `CLAUDE_CODE_SESSION_ID` and its process
  `CLAUDE_PID`, from any worktree and branch ([ADR 0022](adr/0022-a-session-claims-its-issue-and-locks-its-workspace.md),
  spec [`specs/issue-claim.md`](../specs/issue-claim.md)). `next-issue` lists a `working` claim as taken (with
  `session ended` once its process is gone, and the command that resumes it in its worktree or gives it up) and a `merge pending` one until the trunk holds the closed issue, then
  deletes it. `issue-claim --release <stem>` deletes, from anywhere, a `working` claim whose process is gone, for an
  issue given up or whose worktree was removed (CLM-10). A claim records when it was written (`since`): a process of
  its pid that started later took the number of a session that crashed, and counts as gone (CLM-11).
- **Personal configuration**: `cardinal run worktree open` copies the git-ignored `.claude/cardinal.local.toml` of the main
  worktree into the new one (PAR-17), so the person's `user_language` follows them.
- **Nesting**: `cardinal run worktree open` puts the worktrees next to the main one; for those the former `start-issue` nested
  under `.claude/worktrees/` (ADR 0008), the scanners (`close-issue`,
  `check-specs`, `spec-coverage`) take their files from git (`repo_files.rs`, `git ls-files -co --exclude-standard`,
  PAR-14, [ADR 0009](adr/0009-scanners-list-the-repository-files-through-git.md)), which never lists a nested
  worktree. `close-issue` also drops `.git`, `target`, `node_modules` and the `skipped_dirs` by name; `check-specs`
  and `spec-coverage` read every test file of the root (the `.rs` files, or the `spec_files` patterns) but those under
  `.git`, `node_modules`, a `target` beside a `Cargo.toml` and the `skipped_dirs` (TRC-9 to TRC-11).
- **Hooks** act on the work tree of the event's `cwd`: a session launched in the worktree has it as
  `CLAUDE_PROJECT_DIR`, its own `.claude/settings.json` declares them, and `cardinal run` takes the revision of the
  `cardinal.toml` it finds from the `cwd`; the review marker and waiver are per worktree (PAR-9). `.claude/` is
  tracked, so each worktree holds its own copy of Cardinal's files (a project that does not track it gets bare
  worktrees).
- **Order**: each issue carries its `priority` and `depends_on` (ADR 0021), so a branch edits only its own issues; `close-issue` runs in
  the worktree of the issue (PAR-18), and frees its claim: deleted on the trunk, `merge pending` on another branch
  (CLM-7).
- **Cost**: each worktree has its own `target/` (measured once, on this repository and a 24-core machine: 239 MB and a
  cold build in 4 s; a larger project may want a shared `CARGO_TARGET_DIR`, which is then the project's choice).

## The steering UI

`cardinal-ui` is the binary of its own crate, `crates/cardinal-ui`, which does not depend on the `cardinal` crate ([ADR
0030](adr/0030-the-steering-ui-is-a-crate-of-its-own.md), spec [`specs/steering-ui.md`](../specs/steering-ui.md), its
actions in [`specs/steering-ui-actions.md`](../specs/steering-ui-actions.md), the merge of a closed issue in
[`specs/steering-ui-merge.md`](../specs/steering-ui-merge.md), the end of a merged worktree in
[`specs/steering-ui-end.md`](../specs/steering-ui-end.md), its charts in
[`specs/steering-ui-charts.md`](../specs/steering-ui-charts.md), its queue in
[`specs/steering-ui-queue.md`](../specs/steering-ui-queue.md), its theme and status line in
[`specs/steering-ui-screen.md`](../specs/steering-ui-screen.md), its command palette in
[`specs/steering-ui-palette.md`](../specs/steering-ui-palette.md), the documents it opens in
[`specs/steering-ui-documents.md`](../specs/steering-ui-documents.md), its calls to zellij in
[`specs/steering-ui-zellij.md`](../specs/steering-ui-zellij.md), its background sessions in
[`specs/steering-ui-background.md`](../specs/steering-ui-background.md)): it reads a project only through the JSON
documents of the tools of its pinned revision (NXT-19, RMP-8, REL-15, REP-21), checked by their `version`, and through
git. The lock of each worktree it reads itself, through the rules it shares with `cardinal` in the std-only crate
`crates/cardinal-state` (the names of the lock and the wait mark, the wait mark of SWT-3 and the `key value` lines, the stale rule of WSL-1 and STU-7, the main worktree of `git worktree
list` and the worktree of a branch, the repository of EVA-7, the cache directory of the user and that of STU-18, which `cardinal tool status-line` writes the usage limits into, the failure line of a command that exited non-zero, RBI-4 and STU-6, and whether a branch is merged into the trunk, PAR-6 and SUE-3), so the two never disagree on which
session holds a worktree ([ADR 0033](adr/0033-the-cli-and-the-ui-share-the-rules-of-the-worktree-state.md)). It drives zellij from outside to start a session on an issue ([ADR
0031](adr/0031-the-steering-ui-drives-zellij-from-outside.md)), or background sessions of Claude Code as a personal setting says ([ADR 0039](adr/0039-the-steering-ui-may-run-its-sessions-in-the-background.md)), and runs `git merge --ff-only` in the main worktree to
merge an issue closed on its branch (SUM-1), after `cardinal run rebase-issue` and `project-check` when the branch diverged (SUM-3), its waiting session ended first (SUM-4), or fast-forwards the trunk to its remote branch when the pull request was merged on the host (SUM-5), or rebases and pushes, with `cardinal run rebase-issue --onto --push` in its worktree, a pull request in conflict with its base (SUM-9), then ends the session, the tab and the worktree that issue left (SUE-3), or
starts in the main worktree a release session, a review of the priorities, an audit of the code or the cut of a milestone into issues (SUA-4, SUA-16, SUA-23, SUA-19). It is not managed content and a consumer does not need it; the
release workflow does not build it.

```mermaid
flowchart LR
  ui["cardinal-ui"] -->|"cardinal run next-issue --json"| queue["queue, claims, goals"]
  ui -->|"cardinal run roadmap --open --json,<br/>release --json (a milestone done)"| milestones["milestones, awaiting release"]
  ui -->|"git worktree list,<br/>git-path cardinal-session, cardinal-waiting"| worktrees["worktrees, locks, waits"]
  ui -->|"zellij action list-tabs --json"| tabs["tabs of the issues"]
  ui -->|"claude agents --json --all<br/>(background mode, a session that ended)"| asleep["sessions asleep"]
  ui -->|"gh pr list --head (merge pending,<br/>at most once a minute)"| pulls["pull requests of the branches"]
  statusline["cardinal tool status-line<br/>(statusLine of Claude Code)"] -->|"rate_limits"| usage[("cache of the user<br/>cardinal-ui/usage.json")]
  ui -->|"read with the project"| usage
  ui -->|"notify-send or CARDINAL_UI_NOTIFY<br/>(a new wait)"| desktop["desktop notification"]
  ui -->|"session-metrics, delivered-quality,<br/>cardinal-report --json (at start when over an hour old,<br/>on m of the charts and the measures)"| cache[("cache of the user<br/>cardinal-ui/&lt;project&gt;-&lt;hash&gt;")]
  ui -->|"git merge --ff-only, cardinal check<br/>in the main worktree (merge pending)"| trunk["trunk"]
  ui -->|"list-panes, close-tab-by-id or SIGHUP,<br/>cardinal run worktree close (merged)"| ended["session, tab, worktree"]
  ui -->|"release --json, zellij action new-tab<br/>claude /release (awaiting release)"| release["release tab in the main worktree"]
  ui -->|"next-issue --json, zellij action new-tab<br/>claude /prioritize-issues (p)"| prioritize["prioritize tab in the main worktree"]
  ui -->|"zellij action new-tab<br/>claude /audit-code (a)"| audit["audit tab in the main worktree"]
  ui -->|"roadmap --open --json, zellij action new-tab<br/>claude /create-issue (c on a milestone)"| cut["tab of the milestone in the main worktree"]
  cache --> screen
  usage --> screen
  tabs --> screen
  asleep --> screen
  pulls --> screen
  queue --> screen["one screen, read again every 2 s"]
  milestones --> screen
  worktrees --> screen
```

| Module | Does |
|---|---|
| `source.rs` | runs the tools and git (every git command through `git_run`), checks the documents, reads the lock and the wait mark of each worktree, finds the main worktree and refuses a detached, dirty or locked one (`free_main_worktree`) |
| `zellij.rs` | runs each `zellij` call with the name zellij records now for the session of its server ancestor (a renamed session), killed with the processes it started past 5 s (`bounded.rs`) |
| `sessions.rs` | the interface the launchers and the end go through to open a session, tell whether one runs and end those of an issue (the tabs and the refusals outside zellij of the modules below are those of the zellij mode); `sessions/tabs.rs` is its zellij implementation (the tabs and the panes, found by name and command), `sessions/background.rs` that of the background sessions of Claude Code (`claude --bg`, `claude agents --json --all`, `claude stop`, `claude attach`), `sessions/mode.rs` the personal setting that picks one ([ADR 0039](adr/0039-the-steering-ui-may-run-its-sessions-in-the-background.md)) |
| `bounded.rs` | runs a command under a time limit, killed with the processes it started once it has not answered; `run_leaving` kills the command alone, for a start whose processes go on |
| `pulls.rs` | the newest pull request of each `merge pending` branch (`gh pr list --head`), its checks folded into one state of its pipeline, `conflicting` when the host reads it in conflict with its base (`mergeable`), with its head and its base, the calls run together and bounded to 10 s, read again once the branches changed or a minute passed; a `gh` that fails gives none |
| `panels.rs` | the queue (a heading per milestone after `■ `, an empty line above it but the first, listed in the `headings` that `screen.rs` draws in `accent` and bold, a line per issue in aligned columns, the mark of a claim at work or waiting, the pull request of a `merge pending` one), one line per worktree, or the error of a source; the measures panel; the words of a state marked with the role of the theme they are drawn in |
| `fit.rs` | the issue rows of the queue and the worktree rows fitted to the width of the screen at draw time, from the byte ranges of their cells `panels.rs` keeps: the stems and the paths cut with `…`, the priority and the state kept, what follows them on rows under the stem or the path; `screen.rs` draws them and counts their rows in its layout and its selection |
| `styled.rs` | the line of a panel being written, with the role of each of its words |
| `tree.rs` | the sections of the queue: the open issues grouped by milestone, each section a tree of their dependencies |
| `spinner.rs` | the mark of an issue at work turned on the screen: the frame of the time it has run, written over the still mark `--print` keeps |
| `measures.rs` | runs a measure into the cache directory of the user, its files renamed into place once every step succeeded, on a thread of `panics.rs`; reads the last one into lines |
| `screen.rs` | draws the queue and the worktrees, the charts or the table of the measures (Ratatui, the screen `g` cycles) in the roles of the theme |
| `mark.rs` | the mark ` ✦ Cardinal ` against the right corner of the top border of the queue, in `accent`, left out when the border cannot hold it next to the title (SUS-6) |
| `summary.rs` | the summary of the selected issue (its title and its goal) or milestone (its name, state, goal and why), wrapped at the words under the queue, that `i` folds and unfolds |
| `document.rs` | the Markdown document of each row of the queue (the issue file in the worktree of its session when it holds one, else in the root read; the `roadmap` document of a milestone) and the command of the viewer of `o` and the editor of `O`, from the variables of the user and the `PATH`, run once the terminal is handed over ([ADR 0034](adr/0034-the-steering-ui-hands-its-terminal-to-the-viewer-and-the-editor.md)) |
| `attach.rs` | what `Enter`, and `s` on an issue whose background session is asleep, attach to: the worktree of the claim or the selected one, its session listed at the key and the terminal handed to `claude attach` ([ADR 0034](adr/0034-the-steering-ui-hands-its-terminal-to-the-viewer-and-the-editor.md)) |
| `charts.rs` | the charts of the measures behind `g`: four series of the last measure by group of revisions and by milestone, each row a name, a bar from zero, the number and its sample (SUC-1 to SUC-4), and the band of `timeline.rs` under them |
| `timeline.rs` | the band `by issue` of the charts: five series of the done issues of `issues.tsv` (time, input tokens, tool calls, fixes after, findings), one column per issue the newest last, in eighths of a cell, from the series `t` picks (SUC-7 to SUC-9) |
| `print.rs` | renders `--print` into a buffer: the queue, the worktrees and the table of the measures, as plain text |
| `status.rs` | the status line: the messages of the actions, the failed notification and the ignored theme lines, each of its kind (an error, a task done, the others), drawn in its role on rows of its own above the help line, wrapped at the width of the screen (SUS-3) |
| `limits.rs` | the usage limits of the Claude plan at the right end of the top border of the worktrees panel, read at each read of the project from the usage file `cardinal tool status-line` writes, `limits unknown` when it cannot be read (STU-37) |
| `clock.rs` | the local time `HH:MM` of a wait, a measure or a limit, its date before it when it is not today (STU-13, STU-37) |
| `theme.rs` | the colors of the roles of the screen, read once from the theme file of the user, the lines it ignored named |
| `terminal.rs` | the terminal loop: the reads of the project every 2 s and on `r`, one at a time, the keys of the screen, and the starts, the merges, the ends and the release, review, audit and cut starts on threads of `panics.rs`; the terminal handed to the viewer or the editor of `o` and `O`, or to `claude attach`, then taken back |
| `notify.rs` | the waits new since the last read, each notified by `notify-send` (or `CARDINAL_UI_NOTIFY`) on a thread of `panics.rs`, the first failure kept for the status line |
| `help.rs` | the commands that would act on what the read found and on the selection, which the palette lists; the help line under the panels: `: commands`, the moves and `q`, then those of them that act on the selected issue, milestone or worktree |
| `panics.rs` | the named threads of a task, a measure and a notification, run under `catch_unwind`, a panic of one given as its failed line, and the panic hook that passes over them so the screen stays drawn (SUS-7, SUS-8) |
| `palette.rs` | the command palette `:` opens: the commands of the help line then those that always act, the text typed that filters them, the highlight, the keys while it is open, drawn over the panels |
| `keys.rs` | the action of each key, the selection in the queue (an issue or the heading of a milestone `roadmap` lists) or the worktrees it moves, the task a key runs on what is selected |
| `start.rs` | starts an issue session: checks the issue is ready and free, `cardinal run worktree lend` (a worktree of the pool), then `zellij action new-tab` running `claude` ([ADR 0031](adr/0031-the-steering-ui-drives-zellij-from-outside.md)) |
| `merge.rs` | merges an issue `merge pending`: refuses a detached, dirty or locked main worktree; ends the session of a diverged branch that waits in a clean worktree (`end::end_waiting`), then rebases the branch with `cardinal run rebase-issue` and checks it with `project-check` in its worktree, the main worktree checked again; then `git merge --ff-only <branch>` and `cardinal check` in the main worktree; in pull-request mode, pulls the trunk once the pull request is merged on the host, or starts its merge (`review::start_merge`) once it is ready to merge |
| `release.rs` | starts a release session: refuses outside zellij, a detached, dirty or locked main worktree (`source::free_main_worktree`), nothing to release (no milestone listed, no release `prepared`), a project without `skill:release`, a `release` tab still running `claude /release`, then `zellij action new-tab` running `claude /release` in the main worktree (`skill_tab.rs`) |
| `cut.rs` | starts the cut of a milestone into issues: refuses outside zellij, a detached, dirty or locked main worktree (`source::free_main_worktree`), a milestone `roadmap --open` does not list or neither `shaped` nor `idea`, a project without `skill:create-issue`, a tab of the milestone still running its `claude`, then opens a tab named after it in the main worktree running `claude "/create-issue cut the milestone <name> into issues"` (`skill_tab.rs`) |
| `prioritize.rs` | starts a review of the priorities: refuses outside zellij, a detached, dirty or locked main worktree (`source::free_main_worktree`), an empty queue, a project without `skill:prioritize-issues`, a `prioritize` tab still running `claude /prioritize-issues`, then opens that tab in the main worktree (`skill_tab.rs`) |
| `audit.rs` | starts an audit of the code: refuses outside zellij, a detached, dirty or locked main worktree (`source::free_main_worktree`), a main worktree without `skill:audit-code`, an `audit` tab still running `claude /audit-code`, then opens that tab in the main worktree (`skill_tab.rs`) |
| `link.rs` | the links of the pull requests (`pr #<n>` and its address), written as OSC 8 hyperlinks over the cells the frame drew them in, after each draw of the panels: a cell of Ratatui cannot hold an escape sequence |
| `pull_by_itself.rs` | picks, at a read, the issue whose pull request was merged on the host that the screen pulls by itself (`Keys::pulled`), once per issue in a run, else the pull request in conflict it rebases by itself (`Keys::rebased`, `Task::Rebase`), once per head, never while a task runs; the terminal loop starts the task on it |
| `review.rs` | starts the review of the open pull request of a `merge pending` issue, or its merge by `skill:merge-pull-request` in a tab `merge-<stem>` with the same guards: refuses outside zellij, an issue not `merge pending` (`merge::pending_branch`), a branch no linked worktree has checked out, a pull request not open or not read (`pulls::pull`), a worktree without `skill:review-pull-request`, a `review-<stem>` tab still running its `claude`, a session at work or a dirty worktree; ends the waiting issue session (`end::end_waiting`), then opens `review-<stem>` in that worktree (`sessions.rs`) |
| `rebase_pr.rs` | rebases a pull request in conflict with its base (`--rebase`): refuses a local `merge_back`, a pull request not read or not `conflicting`, a missing worktree, a trunk with no upstream, a session at work; ends a waiting one (`end::end_waiting`), fetches the base (`merge::remote_git`), runs `rebase-issue --onto <remote>/<base> --push` in the worktree of the branch and hands a refusal to `/merge-pull-request` |
| `open_pr.rs` | opens the pull request of a `merge pending` issue that has none: refuses a branch without the close, a detached main worktree, a trunk with no upstream (`merge::upstream`), a branch that upstream is not an ancestor of, a pull request open or merged or a `gh` that cannot list them (`pulls::list`); then `git push -u` with no prompt (`merge::remote_git`) and `gh pr create`, its title and body read from the closed issue on the branch |
| `skill_tab.rs` | the start of a skill session in the main worktree (`start`), shared by the four launchers above: the guards of zellij and of the main worktree, the launcher's own check, the skill's `SKILL.md`, whether a pane of its tab still runs its `claude` (`zellij action list-panes`), then `zellij action new-tab` running it; each launcher gives its own refusal lines |
| `end.rs` | ends what a merged issue left: refuses a session at work, a dirty or locked worktree, one holding another (a worktree whose directory is gone skips the checks run in it), a trunk without the close; closes the tab (or the pane) of the session and the `review-<stem>` and `merge-<stem>` tabs, or stops those background sessions (`sessions.rs`), else sends it `SIGHUP`, waits for it, then `cardinal run worktree release` (a worktree of the pool detached at the trunk, any other removed) in the main worktree; `E` and `--end-merged` run it on every merged worktree in turn |

## The cost of a turn

Everything a check prints is read by the agent and billed as tokens, every turn it runs. Measured on this repository
(bytes / 4 ≈ tokens):

| Output | Before | After |
|---|---|---|
| `just check`, success | 86 lines, 5.6 kB | nothing |
| clippy gate, 3 errors | 35 lines, 1.9 kB | 4 lines, 0.4 kB |
| clippy gate, end of turn with no new Rust change | a full clippy run | no run |

The model is the other lever, and the shared settings deliberately do not choose it: it depends on the user's plan
and the project. The setup that costs least for `issue-workflow` is a strong model where judgment matters (steps 1
and 2, and the review of step 4) and a cheaper one for the mechanical part (step 3: test, code, docs,
the commit). Switch with `/model` after the plan is validated; `/model opusplan` does not fit, since plan mode
is read-only and step 1 writes the issue. Forked skills and sub-agents follow the session model unless the user sets
`CLAUDE_CODE_SUBAGENT_MODEL` in their own settings. An advisor (`/advisor`) is the same split within a turn: a cheaper
executor consults a stronger model at the moments the skill names (section "Advisor"). `cardinal-report --by setup`
compares the setups ([evaluation.md](evaluation.md)).
