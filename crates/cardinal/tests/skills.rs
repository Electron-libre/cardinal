//! Structural check of the project skills: frontmatter is valid, `name` matches the directory,
//! and every skill (`skill:<name>`), repo doc (`` `AGENTS.md` ``, `` `docs/….md` ``, `` `.claude/rules/….md` ``) or section of `AGENTS.md`
//! (`` `AGENTS.md` section "<heading>" ``) a skill references actually exists, as does every file of its own
//! directory it links (`[x](details.md)`); every markdown file of a skill is checked, not only `SKILL.md`.

mod common;

use common::repo_root;
use std::fs;
use std::path::Path;

const BUILT_IN_ROOT_DOCS: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];

/// Passages a skill must keep, as (skill, passage, why).
const REQUIRED_PASSAGES: &[(&str, &str, &str)] = &[
    (
        "create-issue",
        "attach it to a milestone",
        "an issue says which milestone of the roadmap it serves",
    ),
    (
        "create-issue",
        "## Cut a shaped milestone into issues",
        "a shaped milestone turns into issues sized for the workflow",
    ),
    (
        "create-issue",
        "names its observed case",
        "a review finding read from the code alone is not filed: it loops review after review",
    ),
    (
        "issue-workflow",
        "`not filed: <why>`",
        "a review finding with no observed case goes to the summary, not to an issue",
    ),
    (
        "prioritize-issues",
        "never reorder the milestones",
        "the order of the milestones is the user's call",
    ),
    (
        "issue-workflow",
        "`close-issue` sets that milestone `done` itself",
        "the tool, not the agent, says when a milestone is finished (CLS-8)",
    ),
    (
        "issue-workflow",
        "`skill:release`",
        "the steps of a release live in their own skill, run on the trunk",
    ),
    (
        "release",
        "in the main worktree, on the trunk",
        "the release is prepared where the tag lands, never in an issue worktree",
    ),
    (
        "release",
        "`cardinal run release --json`",
        "the proposal is read as data, prepared and empty cases included",
    ),
    (
        "release",
        "`/code-review low",
        "the changelog section is reviewed before its commit, as the gate asks",
    ),
    (
        "release",
        "`cardinal run release <version> --tag`",
        "the tag comes after the commit of the section",
    ),
    (
        "release",
        "never push",
        "the push stays the user's (REL-8)",
    ),
    (
        "review-pull-request",
        "checked out in this worktree",
        "the agent never creates nor enters a worktree (ADR 0011)",
    ),
    (
        "review-pull-request",
        "`/code-review medium",
        "the pull request is reviewed as a whole (ADR 0038)",
    ),
    (
        "review-pull-request",
        "never a force push",
        "the fixes are pushed on top of the reviewed branch, never rewriting it",
    ),
    (
        "merge-pull-request",
        "skill:review-pull-request",
        "the merge shares the checks of the review and reviews what it did not see (ADR 0038)",
    ),
    (
        "merge-pull-request",
        "no review",
        "a pull request whose head is the local, gated `HEAD` and has no conflict is merged as it is",
    ),
    (
        "merge-pull-request",
        "`review-gate` is on",
        "the review is skipped only when the gate reviewed every commit",
    ),
    (
        "merge-pull-request",
        "`run_in_background`",
        "a watch of the checks longer than the time limit of the Bash tool is not cut",
    ),
    (
        "merge-pull-request",
        "`git rebase",
        "the agent settles a conflict by rebasing the short-lived issue branch onto the base",
    ),
    (
        "merge-pull-request",
        "`cardinal run rebase-issue <stem> --onto <upstream> --push`",
        "a rebase the tool settles leaves its check to the pipeline of the host, not to minutes of local checks",
    ),
    (
        "merge-pull-request",
        "after `cardinal run project-check` when `rebase-issue` rebased",
        "a branch the tool rebased is checked locally when the host has no pipeline to check it",
    ),
    (
        "merge-pull-request",
        "`git push --force-with-lease=<headRefName>:<old head>`",
        "the lease names the head read before the fetch, so a push made since is refused, not overwritten",
    ),
    (
        "merge-pull-request",
        "`gh pr checks",
        "the merge waits for the checks of the host",
    ),
    (
        "merge-pull-request",
        "question tool",
        "the user confirms the rewrite of a rebase the agent settled and the merge, and picks its method (ADR 0038)",
    ),
    (
        "merge-pull-request",
        "`gh pr merge",
        "the merge runs under the ask rule of the fragment",
    ),
    (
        "create-issue",
        "commit the issue files alone",
        "the user no longer types \"commit\" after each new issue",
    ),
    (
        "create-issue",
        "committed with that deliverable",
        "an issue found inside another deliverable is not committed on its own",
    ),
    (
        "prioritize-issues",
        "commit the re-prioritized issue files alone",
        "the validated order is committed without a further ask",
    ),
    (
        "audit-instructions",
        "rule-breaches --summary",
        "the rules broken often feed the audit as hook candidates",
    ),
    (
        "audit-instructions",
        "skill:evaluate-harness",
        "the audit points to the skill that measures whether the rules paid off",
    ),
    (
        "audit-instructions",
        "always-on rule last",
        "the forms are ordered by what they cost the context, always-on text last",
    ),
    (
        "audit-instructions",
        "its `why` names what it replaces or trims",
        "an always-on rule pays for itself by cutting something else",
    ),
    (
        "audit-instructions",
        "a hint after a recurring error",
        "a hook does more than block",
    ),
    (
        "audit-instructions",
        "proposing nothing is a valid outcome",
        "the audit does not grow the harness without evidence",
    ),
    (
        "audit-instructions",
        "nor what one session only shows",
        "a single occurrence is no evidence",
    ),
    (
        "audit-instructions",
        "## Review the existing instructions",
        "the shipped instructions are reviewed for contradictions, duplicates and stale rules",
    ),
    (
        "audit-instructions",
        "`issues/done/`",
        "a rule kept for a past incident is read with its issue before it goes",
    ),
    (
        "audit-code",
        "one subagent per axis",
        "the reading of the whole repository is delegated, so the main context keeps the findings only",
    ),
    (
        "audit-code",
        "`file:line`",
        "a finding without a place in the code is no evidence",
    ),
    (
        "audit-code",
        "reread the cited lines",
        "a subagent's finding is checked before the user sees it",
    ),
    (
        "audit-code",
        "already tracks",
        "an audit does not propose an issue that exists",
    ),
    (
        "audit-code",
        "against the `architecture` document",
        "the architecture is read from the project's own document, nothing specific to one project",
    ),
    (
        "audit-code",
        "`ls issues issues/done`",
        "a finding a done issue settled or declined is not proposed again",
    ),
    (
        "audit-code",
        "the validated table is the outcome",
        "a project tracking its issues elsewhere still gets the audit, without create-issue",
    ),
    (
        "audit-code",
        "in a project with `specs/README.md`",
        "the spec tools stay installed with the feature specs off, so the skill keys them on its file",
    ),
    (
        "audit-code",
        "proposing nothing is a valid outcome",
        "the audit does not invent debt to fill the table",
    ),
    (
        "audit-code",
        "skill:create-issue",
        "the validated findings become issues through the checked template",
    ),
    (
        "evaluate-harness",
        "no change is a valid conclusion",
        "the measure does not invent a change to make",
    ),
    (
        "evaluate-harness",
        "cardinal run cardinal-report",
        "the tables come from the report script, not from the agent's arithmetic",
    ),
    (
        "evaluate-harness",
        "cardinal run fixed-context",
        "the fixed context of each revision is measured",
    ),
    (
        "evaluate-harness",
        "cardinal run delivered-quality",
        "the quality axis reads each repository with done issues",
    ),
    (
        "evaluate-harness",
        "--anonymous",
        "a report that lands in a shared file names no project",
    ),
    (
        "evaluate-harness",
        "cardinal run cardinal-changes",
        "the recorded changes of the harness get a verdict",
    ),
    (
        "evaluate-harness",
        "`no data` are no conclusion",
        "a verdict where something else changed too is not read as an effect",
    ),
    (
        "evaluate-harness",
        "never a pass or a fail",
        "numbers become targets once shown: trends only",
    ),
    (
        "evaluate-harness",
        "--by setup",
        "the setups (an executor alone, advised, a strong model alone) are compared on the same harness",
    ),
    (
        "evaluate-harness",
        "observational",
        "a setup is chosen per task, so its comparison is no A/B",
    ),
    (
        "issue-workflow",
        "invoke `skill:write-spec` with the Skill tool",
        "a spec written from the step alone skips the skill: the routing names the tool, as the review's does",
    ),
    (
        "issue-workflow",
        "## Autonomous mode",
        "section defining the autonomous mode",
    ),
    (
        "issue-workflow",
        "autonomous (default)",
        "plan validation asks autonomous or per-deliverable validation",
    ),
    (
        "issue-workflow",
        "recorded first in `## Decisions`",
        "mode recorded in the issue so it survives a /clear",
    ),
    (
        "issue-workflow",
        "Plan: proposed",
        "the plan is written in the issue before its validation",
    ),
    (
        "issue-workflow",
        "set `Plan: validated by <name> <<email>> on <YYYY-MM-DD>`",
        "the validation is recorded, with who and when, so a resume skips the stop",
    ),
    (
        "issue-workflow",
        "`Validated-by: <name> <<email>>`",
        "the commit of a deliverable a person validated names that person",
    ),
    (
        "issue-workflow",
        "`Plan: validated`, signed or not",
        "a resume still reads the bare marker of an issue planned before the signature",
    ),
    (
        "issue-workflow",
        "`(autonomous)`",
        "an autonomous deliverable never claims a human validation",
    ),
    (
        "issue-workflow",
        "`1 a, 2 c`",
        "questions answered by number and option letter",
    ),
    (
        "issue-workflow",
        "`Code review: <n> findings`",
        "the count of findings opens the line delivered-quality reads",
    ),
    (
        "issue-workflow",
        "`red: ABC-3, ABC-4: <failure>`",
        "the red line names the traced ids delivered-quality reads",
    ),
    (
        "issue-workflow",
        "## Advisor",
        "the moments where an advisor's advice pays are named",
    ),
    (
        "issue-workflow",
        "When an advisor tool is available",
        "the advisor section stays neutral when none is configured",
    ),
    (
        "issue-workflow",
        "still red after a fix",
        "the advisor is consulted when stuck, not only on the plan",
    ),
    (
        "issue-workflow",
        "never replaces a review or a stop",
        "the advisor never lifts the reviews nor the stop of step 2",
    ),
    (
        "issue-workflow",
        "## Drive a queue",
        "section chaining a few issues from one session",
    ),
    (
        "issue-workflow",
        "3 issues at most",
        "a queue stays small, the context of the session grows with it",
    ),
    (
        "issue-workflow",
        "grouped, never lifted",
        "a queue groups the plan stops of its issues, it never skips them",
    ),
    (
        "issue-workflow",
        "`Rests on:`",
        "each plan of a queue says what it rests on, for the overlap and stale plan checks",
    ),
    (
        "issue-workflow",
        "stale plan check",
        "before each issue of a queue, the work already done is crossed with its plan",
    ),
    (
        "issue-workflow",
        "no orchestrator subagent",
        "the main loop drives the queue, so the reviews, gates and claims work as for one issue (ADR 0026)",
    ),
    (
        "update-docs",
        "skill:commit-message",
        "a commit of the docs goes through the checker of commit-message",
    ),
    (
        "write-spec",
        "cardinal run spec-coverage",
        "the bootstrap of a spec starts from the report of the uncovered test files",
    ),
    (
        "write-spec",
        "## Bootstrap the spec of an existing capability",
        "section reading a spec back from the code and the tests",
    ),
];

/// Strings of `key = ["a", "b"]` in the `[project]` table of `.claude/cardinal.toml`; empty when absent.
fn config_list(root: &std::path::Path, key: &str) -> Vec<String> {
    let text = std::fs::read_to_string(root.join(".claude/cardinal.toml")).unwrap_or_default();
    let table: toml::Table = text.parse().unwrap_or_default();
    let list = table
        .get("project")
        .and_then(|p| p.get(key))
        .or_else(|| table.get(key));
    list.and_then(toml::Value::as_array).map_or_default(|a| {
        a.iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect()
    })
}

fn is_doc_path(s: &str, root_docs: &[String]) -> bool {
    let path_chars = s
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "_./-".contains(c));
    path_chars
        && (BUILT_IN_ROOT_DOCS.contains(&s)
            || root_docs.iter().any(|d| d == s)
            || ((s.starts_with("docs/") || s.starts_with(".claude/rules/"))
                && Path::new(s).extension().is_some_and(|e| e == "md")))
}

/// The broken references of the text of the skill `name` in `dir`: unknown skills, missing doc files, broken links.
fn reference_failures(
    name: &str,
    text: &str,
    dir: &Path,
    root: &Path,
    root_docs: &[String],
) -> Vec<String> {
    let mut failures = Vec::new();
    // `skill:<name>` references
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || ":-".contains(c))) {
        if let Some(target) = word.strip_prefix("skill:").filter(|t| !t.is_empty()) {
            if !root
                .join(".claude/skills")
                .join(target)
                .join("SKILL.md")
                .exists()
            {
                failures.push(format!("{name}: references unknown skill '{target}'"));
            }
        }
    }
    // `path` references to repo docs (odd segments between backticks)
    for path in text
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| is_doc_path(s, root_docs))
    {
        if !root.join(path).exists() {
            failures.push(format!("{name}: references missing file '{path}'"));
        }
    }
    // relative markdown links outside code spans, resolved in the skill's directory
    let prose = text.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    for link in prose
        .split("](")
        .skip(1)
        .filter_map(|t| t.split(')').next())
    {
        // drop the title and the anchor; a target with a scheme (`https:`, `mailto:`) is not a file
        let target = link.split([' ', '#']).next().unwrap_or_default();
        if !target.is_empty() && !target.contains(':') && !dir.join(target).exists() {
            failures.push(format!("{name}: links the missing file '{target}'"));
        }
    }
    failures
}

#[test]
fn skills() {
    let root = repo_root();
    let skills = root.join(".claude/skills");
    let root_docs = config_list(&root, "root_docs");
    let mut failures = Vec::new();
    let mut visited = Vec::new();
    // headings of `AGENTS.md` outside fenced blocks; `None` when it cannot be read (its citations report that)
    let headings: Option<Vec<String>> =
        fs::read_to_string(root.join("AGENTS.md"))
            .ok()
            .map(|agents| {
                let mut fenced = false;
                agents
                    .lines()
                    .filter(|l| {
                        fenced ^= l.starts_with("```");
                        !fenced && l.starts_with('#')
                    })
                    .map(|l| l.trim_start_matches('#').trim().to_string())
                    .collect()
            });

    let mut dirs: Vec<_> = fs::read_dir(&skills)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .collect();
    dirs.sort_by_key(fs::DirEntry::file_name);

    for entry in dirs {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(text) = fs::read_to_string(entry.path().join("SKILL.md")) else {
            failures.push(format!("{name}: SKILL.md missing"));
            continue;
        };
        let mut lines = text.lines();
        if lines.next() != Some("---") {
            failures.push(format!("{name}: no frontmatter"));
        }
        let front: Vec<&str> = lines.by_ref().take_while(|l| *l != "---").collect();
        if !front.contains(&format!("name: {name}").as_str()) {
            failures.push(format!("{name}: frontmatter name != directory"));
        }
        let long_description = front.iter().any(|l| {
            l.strip_prefix("description: ")
                .is_some_and(|d| d.len() >= 40)
        });
        if !long_description {
            failures.push(format!("{name}: description missing or too short"));
        }

        // the references below are checked in every markdown file of the skill, not only `SKILL.md`
        let mut extra: Vec<_> = fs::read_dir(entry.path())
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "md") && !p.ends_with("SKILL.md"))
            .collect();
        extra.sort();
        let text = extra.iter().fold(text, |acc, p| {
            acc + "\n" + &fs::read_to_string(p).unwrap_or_default()
        });

        failures.extend(reference_failures(
            &name,
            &text,
            &entry.path(),
            &root,
            &root_docs,
        ));
        // `AGENTS.md` section "<heading>" references, wherever the text wraps
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        for cited in flat.split("`AGENTS.md` section \"").skip(1) {
            let heading = cited.split('"').next().unwrap_or_default();
            if headings
                .as_ref()
                .is_some_and(|h| !h.iter().any(|h| h == heading))
            {
                failures.push(format!(
                    "{name}: cites the missing section '{heading}' of `AGENTS.md`"
                ));
            }
        }
        for (skill, passage, why) in REQUIRED_PASSAGES.iter().filter(|(s, _, _)| *s == name) {
            if !flat.contains(passage) {
                failures.push(format!("{skill}: missing '{passage}' ({why})"));
            }
        }
        visited.push(name.clone());
        println!("checked {name}");
    }

    for (skill, passage, _) in REQUIRED_PASSAGES
        .iter()
        .filter(|(s, _, _)| !visited.iter().any(|v| v == s))
    {
        failures.push(format!("{skill}: skill missing, cannot hold '{passage}'"));
    }

    for f in &failures {
        println!("FAIL - {f}");
    }
    assert!(
        failures.is_empty(),
        "{} failure(s): see the FAIL lines",
        failures.len()
    );
}

/// The rules of `.claude/rules/` whose front matter holds no `paths`: Claude Code loads them in every session.
fn always_on_rules(root: &Path) -> Vec<String> {
    let mut rules: Vec<String> = fs::read_dir(root.join(".claude/rules"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .filter(|p| {
            let text = fs::read_to_string(p).unwrap_or_default();
            let mut lines = text.lines();
            lines.next() != Some("---")
                || !lines
                    .take_while(|l| *l != "---")
                    .any(|l| l.starts_with("paths:"))
        })
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    rules.sort();
    rules
}

/// The skill directories of `.claude/skills/`, as (name, path), sorted; a stray file is not a skill.
fn skill_dirs(root: &Path) -> Vec<(String, std::path::PathBuf)> {
    let mut dirs: Vec<_> = fs::read_dir(root.join(".claude/skills"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
        .collect();
    dirs.sort();
    dirs
}

/// An always-on rule is already in the context of every session: a skill that points to it pays its line for nothing.
#[test]
fn skills_do_not_point_to_an_always_on_rule() {
    let root = repo_root();
    let rules = always_on_rules(&root);
    assert!(!rules.is_empty(), "no always-on rule in .claude/rules/");
    let mut failures = Vec::new();
    for (_, dir) in skill_dirs(&root) {
        for file in fs::read_dir(dir).unwrap().flatten() {
            let text = fs::read_to_string(file.path()).unwrap_or_default();
            for rule in rules
                .iter()
                .filter(|r| text.contains(&format!(".claude/rules/{r}")))
            {
                failures.push(format!("{}: points to {rule}", file.path().display()));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

// spec: FEA-29
/// The language of the conversation is said once, in the always-on rule of no feature, not in each skill nor in the
/// rule of the report style, which a project may turn off.
#[test]
fn the_user_language_is_said_once_in_the_always_on_rule() {
    let root = repo_root();
    let rule = fs::read_to_string(root.join("files/.claude/rules/user-language.md")).unwrap();
    assert!(
        rule.contains("`user_language`"),
        "the rule names no `user_language`"
    );
    // Most breaches are the notes between two tool calls, which the Stop hook never sees.
    assert!(
        rule.contains("between two tool calls"),
        "the rule does not name the notes between two tool calls"
    );
    let style =
        fs::read_to_string(root.join("files/.claude/rules/reports-to-the-user.md")).unwrap();
    assert!(
        !style.contains("`user_language`"),
        "the report style restates the language"
    );
    let features = fs::read_to_string(root.join("features.toml")).unwrap();
    assert!(
        !features.contains("user-language.md"),
        "a feature holds the language rule"
    );
    let copies: Vec<String> = skill_dirs(&root)
        .into_iter()
        .filter(|(_, dir)| {
            fs::read_to_string(dir.join("SKILL.md"))
                .unwrap_or_default()
                .contains("`user_language`")
        })
        .map(|(name, _)| name)
        .collect();
    assert!(
        copies.is_empty(),
        "skills restating the language: {copies:?}"
    );
}

/// Passages a skill must not hold, as (skill, passage, why): a rule said elsewhere, or one Claude Code's own prompt holds.
const DROPPED_PASSAGES: &[(&str, &str, &str)] = &[
    (
        "issue-workflow",
        "never skipped",
        "step 3.5 says the review is mandatory once, the commit gate enforces it",
    ),
    (
        "issue-workflow",
        "Step 6 cannot start before the review",
        "step 3.5 says the review is mandatory once",
    ),
    (
        "issue-workflow",
        "If you did not invoke the review",
        "step 3.5 says the review is mandatory once",
    ),
    (
        "issue-workflow",
        "(`done`, `check | result`",
        "the autonomous mode points to the summary of step 3.6 instead of listing its fields",
    ),
    (
        "issue-workflow",
        "Anything outward-facing",
        "Claude Code's prompt holds it; the autonomous mode keeps the push ban",
    ),
    (
        "issue-workflow",
        "re-litigate",
        "Claude Code's prompt holds it",
    ),
    (
        "issue-workflow",
        "don't enumerate every option",
        "Claude Code's prompt holds it",
    ),
    (
        "commit-message",
        "Co-Authored-By",
        "`.claude/rules/no-ai-attribution.md` holds the attribution rule, the checker enforces it",
    ),
    (
        "issue-workflow",
        "git add -A",
        "commit-message holds the ban, the callers commit through it",
    ),
    (
        "create-issue",
        "git add -A",
        "commit-message holds the ban, the callers commit through it",
    ),
    (
        "prioritize-issues",
        "git add -A",
        "commit-message holds the ban, the callers commit through it",
    ),
    (
        "create-issue",
        "issues/queue.md",
        "the rank of each issue file replaced the format 4 queue (ADR 0019)",
    ),
    (
        "prioritize-issues",
        "issues/queue.md",
        "the rank of each issue file replaced the format 4 queue (ADR 0019)",
    ),
];

#[test]
fn skills_drop_the_restated_rules() {
    let root = repo_root();
    let mut failures = Vec::new();
    for (skill, passage, why) in DROPPED_PASSAGES {
        let Ok(text) = fs::read_to_string(root.join(".claude/skills").join(skill).join("SKILL.md"))
        else {
            failures.push(format!("{skill}: skill missing, cannot drop '{passage}'"));
            continue;
        };
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if flat.contains(passage) {
            failures.push(format!("{skill}: holds '{passage}' ({why})"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The skills read the `roadmap` documents of the seeded configuration: a new project must get them from `seed/`, but
/// its `roadmap_archive`, which `release` creates.
#[test]
fn seeded_roadmap_is_seeded() {
    let seed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../seed");
    let roadmap = config_list(&seed, "roadmap");
    assert!(
        !roadmap.is_empty(),
        "the seeded configuration names no roadmap"
    );
    let config: toml::Table = std::fs::read_to_string(seed.join(".claude/cardinal.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let archive = config["project"]
        .get("roadmap_archive")
        .and_then(toml::Value::as_str)
        .map(String::from);
    for doc in roadmap.into_iter().filter(|d| Some(d) != archive.as_ref()) {
        assert!(
            seed.join(&doc).is_file(),
            "the seeded roadmap '{doc}' is not seeded"
        );
    }
}

/// With `merge_back = "pull-request"`, a branch never pushed is rebased onto the trunk of the host, fetched within a
/// bound, before its first push, so its pull request opens on the trunk of the host as it is at the close.
#[test]
fn the_pull_request_merge_back_rebases_onto_the_host_trunk_before_the_first_push() {
    let details =
        fs::read_to_string(repo_root().join("files/.claude/skills/issue-workflow/details.md"))
            .unwrap();
    let merge_back = details
        .split("\n## ")
        .find(|s| s.starts_with("Merge back"))
        .expect("a Merge back section");
    let pull_request = &merge_back[merge_back
        .find("`\"pull-request\"` or no key")
        .expect("a pull-request branch")..];
    let position = |needle: &str| {
        pull_request
            .find(needle)
            .unwrap_or_else(|| panic!("no `{needle}` in: {pull_request}"))
    };
    let upstream = position("git rev-parse --abbrev-ref <trunk>@{upstream}");
    let fetch = position("git fetch <remote> <base>");
    let pushed = position("git ls-remote --exit-code <remote> refs/heads/<branch>");
    let rebase = position("cardinal run rebase-issue <stem> --onto <remote>/<base>");
    let push = position("git push -u <remote> <branch>");
    assert!(
        upstream < fetch && fetch < pushed && pushed < rebase && rebase < push,
        "{pull_request}"
    );
    assert!(
        pull_request.contains("GIT_TERMINAL_PROMPT=0") && pull_request.contains("60 seconds"),
        "the network commands are bounded in time: {pull_request}"
    );
    assert!(
        pull_request.contains("push nothing"),
        "a conflict it cannot settle pushes nothing: {pull_request}"
    );
    assert!(
        pull_request.contains("cardinal run project-check")
            && pull_request.contains("cardinal check"),
        "the checks run again after a rebase: {pull_request}"
    );
}

/// With `merge_back = "local"`, a diverged unpushed branch is rebased by `rebase-issue` with no stop, the checks run
/// again; only its refusal stops the session, and the autonomous mode names that rebase as asked by the close.
#[test]
fn the_local_merge_back_rebases_a_diverged_branch_with_rebase_issue() {
    let root = repo_root();
    let details =
        fs::read_to_string(root.join("files/.claude/skills/issue-workflow/details.md")).unwrap();
    let merge_back = details
        .split("\n## ")
        .find(|s| s.starts_with("Merge back"))
        .expect("a Merge back section");
    assert!(
        merge_back.contains("cardinal run rebase-issue <stem>"),
        "{merge_back}"
    );
    assert!(
        !merge_back.contains("propose to rebase"),
        "the rebase of an unpushed branch needs no stop: {merge_back}"
    );
    assert!(
        merge_back.contains("cardinal run project-check") && merge_back.contains("cardinal check"),
        "{merge_back}"
    );
    let skill =
        fs::read_to_string(root.join("files/.claude/skills/issue-workflow/SKILL.md")).unwrap();
    let autonomous = skill
        .split("\n## ")
        .find(|s| s.starts_with("Autonomous mode"))
        .unwrap();
    assert!(autonomous.contains("rebase-issue"), "{autonomous}");
}
