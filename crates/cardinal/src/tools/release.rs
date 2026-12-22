//! `release [<version> [--tag] | --json]`: a numbered release of the project from its Conventional Commits, or from its
//! `release_breaking_files` only for the commits written while it turned off `conventional-commits`
//! (`specs/release.md`). With no version, print the version proposed from the commits since the last `vX.Y.Z` tag.
//! With one, write its section of `CHANGELOG.md` and run the project's `release_version_command`, for the user to
//! reread and commit; with `--tag` too, once that commit is made, create the annotated tag `v<version>` on `HEAD`.
//! Never commits nor pushes: it prints the push command. With `--json` alone, print the proposal as one JSON document
//! for a program (REL-14).

use std::collections::{HashMap, HashSet};
use std::fmt::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::roadmap;
use super::transcripts::commit_config;
use crate::features;
use crate::git::run as git;
use crate::project_table::ProjectTable;

/// The header of a new `CHANGELOG.md`, the text of the seeded one.
pub(crate) const HEADER: &str = "# Changelog

The notable changes of each version, newest first ([Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
[Semantic Versioning](https://semver.org/)). Each section is written by `cardinal run release <version>` from the commits,
then reread before the release is committed.
";
const CHANGELOG: &str = "CHANGELOG.md";
/// The header of a new `roadmap_archive` (REL-13).
const ARCHIVE_HEADER: &str = "# Roadmap archive

The released milestones, moved out of the roadmap by `release`, oldest first.
";
/// The section of a release with no version tag before it.
const FIRST: &str = "First numbered release.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version(u64, u64, u64);

impl Version {
    /// `X.Y.Z`, numbers without a leading zero, an optional leading `v`.
    fn parse(text: &str) -> Option<Version> {
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || {
            parts
                .next()
                .filter(|p| {
                    !p.is_empty()
                        && p.bytes().all(|b| b.is_ascii_digit())
                        && (p.len() == 1 || !p.starts_with('0'))
                })?
                .parse()
                .ok()
        };
        let version = Version(next()?, next()?, next()?);
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// Where a commit goes in the changelog (REL-2, REL-4).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Breaking,
    Added,
    Fixed,
    /// A commit not breaking written while its project turned off `conventional-commits` (REL-12).
    Changed,
    Unlisted,
}

struct Commit {
    kind: Kind,
    /// The scope of the subject, `None` when it has none or is read without the convention (REL-18).
    scope: Option<String>,
    description: String,
    /// Read with Conventional Commits, the feature `conventional-commits` on in its revision (REL-11).
    convention: bool,
}

pub fn main(args: &[String]) -> u8 {
    match run(args) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("release: {e}");
            1
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let root = super::repo_root()?;
    let root = Path::new(&root);
    // a warning only, in every form: a configuration it cannot read is left to the form that needs it (REL-16)
    let _ = warn_completed_milestones(root);
    let tag = args.iter().any(|a| a == "--tag");
    let json = args.iter().any(|a| a == "--json");
    let versions: Vec<&String> = args
        .iter()
        .filter(|a| *a != "--tag" && *a != "--json")
        .collect();
    if json {
        if tag || !versions.is_empty() {
            return Err("usage: release --json, with no version nor --tag".into());
        }
        println!("{}", document(root)?);
        return Ok(());
    }
    let version = match versions[..] {
        [] if !tag => {
            println!("{}", proposed(root)?.0);
            return Ok(());
        }
        [v] => Version::parse(v).ok_or_else(|| format!("`{v}` is not a version X.Y.Z"))?,
        _ => return Err("usage: release [<version> [--tag] | --json]".into()),
    };
    if git(
        root,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("refs/tags/v{version}"),
        ],
    )
    .is_ok()
    {
        return Err(format!("the tag v{version} exists"));
    }
    if tag {
        tag_release(root, version)
    } else {
        prepare(root, version)
    }
}

/// The proposal of REL-15: the version to number, `null` when no commit follows the last tag, the last tag, the commits
/// since it, and the milestones REL-9 would list. Writes nothing.
fn document(root: &Path) -> Result<serde_json::Value, String> {
    // A broken configuration is refused, not read as a missing one: a program would believe it (REL-16).
    crate::project_table::ProjectTable::read(root)?;
    let (proposal, last, commits) = proposed(root)?;
    let count = match last {
        Some(_) => commits.len(),
        None => git(root, &["rev-list", "--count", "--no-merges", "HEAD"])?
            .trim()
            .parse()
            .map_err(|e| format!("cannot count the commits of HEAD: {e}"))?,
    };
    // The version only names the marker line REL-9 would add, which the document leaves out.
    let (_, milestones) = roadmap_writes(root, proposal)?;
    let milestones: Vec<serde_json::Value> = milestones
        .into_iter()
        .map(|(document, name)| serde_json::json!({"name": name, "document": document}))
        .collect();
    let tagged = git(
        root,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("refs/tags/v{proposal}"),
        ],
    )
    .is_ok();
    let proposed = (last.is_none() || count > 0) && !tagged;
    let prepared = std::fs::read_to_string(root.join(CHANGELOG))
        .is_ok_and(|text| section(&text, proposal).is_some());
    Ok(serde_json::json!({
        "version": 1,
        "proposed": proposed.then(|| proposal.to_string()),
        "prepared": proposed && prepared,
        "last": last.map(|l| l.to_string()),
        "commits": count,
        "milestones": milestones,
    }))
}

/// Write the section of `version`, mark the milestones it delivers, move the released ones to the archive and run the
/// version command (REL-3 to REL-6, REL-9, REL-13); on a failure, the files written are put back.
fn prepare(root: &Path, version: Version) -> Result<(), String> {
    let hidden = hidden_scopes(root)?;
    let (proposal, last, commits) = proposed(root)?;
    let path = root.join(CHANGELOG);
    let before = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let text = before.clone().unwrap_or_else(|| HEADER.to_string());
    if section(&text, version).is_some() {
        return Err(format!("{CHANGELOG} already has a section for {version}"));
    }
    let (roadmaps, milestones) = roadmap_writes(root, version)?;
    let today = chrono::Local::now().format("%Y-%m-%d");
    let mut new = format!("## [{version}] - {today}\n");
    if !milestones.is_empty() {
        let _ = write!(new, "\n### Milestones\n\n");
        for (_, name) in &milestones {
            let _ = writeln!(new, "- {name}");
        }
    }
    if let Some(last) = last {
        if commits.is_empty() {
            return Err(format!("no commit since v{last}: nothing to release"));
        }
        if version < proposal {
            return Err(format!(
                "{version} is lower than {proposal}, the version the commits since v{last} call for"
            ));
        }
        for (kind, title) in [
            (Kind::Breaking, "Breaking"),
            (Kind::Added, "Added"),
            (Kind::Fixed, "Fixed"),
            (Kind::Changed, "Changed"),
        ] {
            let mut lines = String::new();
            let listed = |c: &&Commit| {
                c.kind == kind
                    && (kind == Kind::Breaking
                        || !c.scope.as_ref().is_some_and(|s| hidden.contains(s)))
            };
            for c in commits.iter().filter(listed) {
                let _ = writeln!(lines, "- {}", c.description);
            }
            if !lines.is_empty() {
                let _ = write!(new, "\n### {title}\n\n{lines}");
            }
        }
    } else {
        let _ = write!(new, "\n{FIRST}\n");
    }
    let mut writes = vec![(path, before, insert(&text, &new))];
    writes.extend(roadmaps);
    let command = setting(root, "release_version_command")?;
    let written = write_all(&writes).and_then(|()| match command {
        Some(command) => Command::new("sh")
            .arg("-c")
            .arg(format!("{command} {version}"))
            .current_dir(root)
            .status()
            .is_ok_and(|s| s.success())
            .then_some(())
            .ok_or_else(|| format!("the release_version_command `{command} {version}` failed")),
        None => Ok(()),
    });
    if let Err(e) = written {
        // Leave the files as they were, so the same release can be prepared again.
        for (path, before, _) in &writes {
            let _ = match before {
                Some(before) => std::fs::write(path, before),
                None => std::fs::remove_file(path),
            };
        }
        return Err(e);
    }
    println!(
        "{CHANGELOG}: the section of {version} is written (proposed: {proposal}).\n\
         Next: reread and edit it, commit the release, then `cardinal run release {version} --tag`."
    );
    Ok(())
}

/// The `changelog_hidden_scopes` of the project (REL-18, REL-20), with a warning on stderr for each one the commit
/// convention does not know (REL-19).
fn hidden_scopes(root: &Path) -> Result<Vec<String>, String> {
    let hidden = ProjectTable::read(root)?.list("changelog_hidden_scopes")?;
    if !hidden.is_empty() {
        if let Some(known) = super::commit_check::scopes()? {
            for scope in hidden.iter().filter(|s| !known.contains(s)) {
                eprintln!("release: changelog_hidden_scopes names the unknown scope {scope}");
            }
        }
    }
    Ok(hidden)
}

/// The new texts of the `roadmap` documents once the milestones `version` delivers are marked (REL-9) and the released
/// ones moved to the `roadmap_archive` (REL-13), as `(path, text before, new text)`, and the marked milestones as
/// `(document as the roadmap names it, name)`, in order.
fn roadmap_writes(
    root: &Path,
    version: Version,
) -> Result<(Writes, Vec<(String, String)>), String> {
    let mut documents: Vec<(String, Vec<String>)> = Vec::new();
    for (rel, at) in super::close_issue::roadmap_documents(root, &[])? {
        if !documents.iter().any(|(_, seen)| *seen == at) {
            documents.push((rel, at));
        }
    }
    let archive = match setting(root, "roadmap_archive")? {
        Some(a) => Some(
            super::close_issue::resolve(&[], &a)
                .filter(|at| documents.iter().any(|(_, d)| d == at))
                .ok_or_else(|| {
                    format!("the roadmap_archive `{a}` is not one of the roadmap documents")
                })?,
        ),
        None => None,
    };
    let mut roadmaps = Vec::new();
    let mut milestones = Vec::new();
    // The released sections moved to the archive (REL-13), each opened by a blank line.
    let mut moved = String::new();
    // The archive as read and as marked, when it exists.
    let mut archived = None;
    let dir_of = |at: &[String]| at[..at.len().saturating_sub(1)].to_vec();
    for (rel, at) in &documents {
        let path = root.join(rel);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
        };
        let (mut marked, names) = mark_released(&text, version);
        milestones.extend(names.into_iter().map(|name| (rel.clone(), name)));
        if archive.as_ref() == Some(at) {
            archived = Some((path, Some(text), marked));
            continue;
        }
        if let Some(a) = &archive {
            let (kept, sections) = take_released(&marked);
            moved.push_str(&super::close_issue::relink_links(
                &sections,
                &dir_of(at),
                &dir_of(a),
                &HashMap::new(),
            ));
            marked = kept;
        }
        if marked != text {
            roadmaps.push((path, Some(text), marked));
        }
    }
    if let Some(a) = &archive {
        let (path, before, mut text) =
            archived.unwrap_or_else(|| (root.join(a.join("/")), None, ARCHIVE_HEADER.to_string()));
        if !moved.is_empty() {
            text = format!("{}\n{moved}", text.trim_end());
        }
        if before.as_ref() != Some(&text) && (before.is_some() || !moved.is_empty()) {
            roadmaps.push((path, before, text));
        }
    }
    Ok((roadmaps, milestones))
}

/// The files to write: `(path, text before, new text)`, the text before `None` for a file to create.
type Writes = Vec<(PathBuf, Option<String>, String)>;

/// Write each file its new text, creating its directory when missing.
fn write_all(writes: &Writes) -> Result<(), String> {
    for (path, _, text) in writes {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    Ok(())
}

/// Tag `HEAD` with the committed section of `version` (REL-7, REL-10).
fn tag_release(root: &Path, version: Version) -> Result<(), String> {
    if !git(root, &["status", "--porcelain"])?.is_empty() {
        return Err(
            "the work tree has uncommitted changes or untracked files: commit the release first"
                .into(),
        );
    }
    let committed = git(root, &["show", &format!("HEAD:{CHANGELOG}")]).unwrap_or_default();
    let message = section(&committed, version)
        .ok_or_else(|| format!("the {CHANGELOG} of HEAD has no section for {version}"))?;
    let name = format!("v{version}");
    // `verbatim`: the default cleanup would drop the `#` headings of the section.
    git(
        root,
        &["tag", "-a", &name, "--cleanup=verbatim", "-m", &message],
    )?;
    println!("Tagged {name}. To publish it: git push origin {name}");
    Ok(())
}

/// Warn on stderr, once per document, of each milestone `in issues` that `close-issue --relink` would set `done`
/// (CLS-11) and this release therefore leaves out (REL-17).
fn warn_completed_milestones(root: &Path) -> Result<(), String> {
    let issues = ["issues".to_string()];
    let file_of = |p: &[String]| p.iter().fold(root.to_path_buf(), |f, c| f.join(c));
    let closed: HashSet<String> = std::fs::read_dir(root.join("issues/done"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_suffix(".md")
                .map(str::to_string)
        })
        .collect();
    let mut seen = Vec::new();
    for (document, at) in super::close_issue::roadmap_documents(root, &[])? {
        if seen.contains(&at) {
            continue;
        }
        seen.push(at.clone());
        let Ok(text) = std::fs::read_to_string(file_of(&at)) else {
            continue;
        };
        let text = super::close_issue::rewritten(&at, &text, &issues, &closed, false);
        let exists = |p: &[String]| file_of(p).is_file();
        for name in super::close_issue::milestones_done(&at, &text, &issues, exists).1 {
            eprintln!(
                "release: milestone {name} in {document} has every issue closed but is in issues: run cardinal run close-issue --relink"
            );
        }
    }
    Ok(())
}

/// The proposed version, the last version tag reachable from `HEAD`, and the commits since it, none with no tag
/// (REL-1, REL-11).
fn proposed(root: &Path) -> Result<(Version, Option<Version>, Vec<Commit>), String> {
    let last = git(root, &["tag", "--merged", "HEAD", "--list", "v*"])?
        .lines()
        .filter_map(Version::parse)
        .max();
    let breaking_files = ProjectTable::read(root)?.list("release_breaking_files")?;
    let commits = match last {
        Some(last) => commits(root, last, &breaking_files)?,
        None => Vec::new(),
    };
    if commits.iter().any(|c| !c.convention) {
        eprintln!(
            "release: {} is off: the version is proposed from release_breaking_files only",
            features::CONVENTIONAL_COMMITS
        );
        if breaking_files.is_empty() {
            eprintln!(
                "release: release_breaking_files lists no file: the commits written with {} off are a patch",
                features::CONVENTIONAL_COMMITS
            );
        }
    }
    let Some(last @ Version(major, minor, patch)) = last else {
        return Ok((Version(0, 1, 0), None, commits));
    };
    let proposal = if commits.iter().any(|c| c.kind == Kind::Breaking) {
        Version(major + 1, 0, 0)
    } else if commits.iter().any(|c| c.kind == Kind::Added) {
        Version(major, minor + 1, 0)
    } else {
        Version(major, minor, patch + 1)
    };
    Ok((proposal, Some(last), commits))
}

/// The non-merge commits since the tag of `last`, oldest first, each read with the convention of its own revision
/// (REL-11, REL-12).
fn commits(root: &Path, last: Version, breaking_files: &[String]) -> Result<Vec<Commit>, String> {
    let log = git(
        root,
        &[
            "log",
            "--reverse",
            "--no-merges",
            "--name-only",
            "--format=%x1e%H%x1f%B%x1f",
            &format!("v{last}..HEAD"),
        ],
    )?;
    Ok(log
        .split('\u{1e}')
        .filter(|r| !r.trim().is_empty())
        .map(|record| {
            let mut fields = record.splitn(3, '\u{1f}');
            let (hash, message, files) = (
                fields.next().unwrap_or_default(),
                fields.next().unwrap_or_default(),
                fields.next().unwrap_or_default(),
            );
            // as `rule-breaches` reads it (FEA-22): a revision with no readable configuration follows the convention
            let convention = !commit_config(root, hash)
                .is_some_and(|c| features::turns_off(&c, features::CONVENTIONAL_COMMITS));
            let touches_listed = files
                .lines()
                .any(|f| breaking_files.iter().any(|b| b == f.trim()));
            classify(message, touches_listed, convention)
        })
        .collect())
}

/// The kind, scope and description of a commit message; `touches_listed` when it changes a `release_breaking_files` file;
/// without the `convention`, only that file counts and the description is the whole subject (REL-11, REL-12).
fn classify(message: &str, touches_listed: bool, convention: bool) -> Commit {
    let subject = message.lines().next().unwrap_or("").trim();
    if !convention {
        return Commit {
            kind: if touches_listed {
                Kind::Breaking
            } else {
                Kind::Changed
            },
            scope: None,
            description: subject.into(),
            convention,
        };
    }
    let (head, description) = subject.split_once(": ").unwrap_or(("", subject));
    let footer = message
        .lines()
        .any(|l| l.starts_with("BREAKING CHANGE:") || l.starts_with("BREAKING-CHANGE:"));
    let kind = if head.ends_with('!') || footer || touches_listed {
        Kind::Breaking
    } else {
        match head.split(['(', '!']).next().unwrap_or("") {
            "feat" => Kind::Added,
            "fix" => Kind::Fixed,
            _ => Kind::Unlisted,
        }
    };
    let scope = head
        .trim_end_matches('!')
        .strip_suffix(')')
        .and_then(|h| h.split_once('('))
        .map(|(_, scope)| scope.to_string());
    Commit {
        kind,
        scope,
        description: description.trim().into(),
        convention,
    }
}

/// A roadmap with the line `- Released: v<version>` added after the `State:` line of each milestone (`roadmap`)
/// that is `done` and has no `Released:` line, and the names of those milestones.
fn mark_released(text: &str, version: Version) -> (String, Vec<String>) {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let marked: Vec<(usize, String)> = roadmap::milestones(&lines)
        .into_iter()
        .filter(|m| {
            !m.body
                .iter()
                .any(|&i| roadmap::is_field(lines[i], "Released:"))
        })
        .filter_map(|m| Some((m.state_line(&lines, "done")?, m.name)))
        .collect();
    let mut out = String::with_capacity(text.len());
    for (i, l) in lines.iter().enumerate() {
        out.push_str(l);
        if marked.iter().any(|(at, _)| *at == i) {
            if !l.ends_with('\n') {
                out.push('\n');
            }
            let _ = writeln!(out, "- Released: v{version}");
        }
    }
    (out, marked.into_iter().map(|(_, name)| name).collect())
}

/// A roadmap without the sections of its milestones that have a `Released:` line, and those sections in order, each
/// opened by a blank line (REL-13).
fn take_released(text: &str) -> (String, String) {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let milestones = roadmap::milestones(&lines);
    let mut kept = String::new();
    let mut moved = String::new();
    let mut from = 0;
    for (k, m) in milestones.iter().enumerate() {
        let end = milestones.get(k + 1).map_or(lines.len(), |n| n.start);
        if m.body
            .iter()
            .any(|&i| roadmap::is_field(lines[i], "Released:"))
        {
            kept.push_str(&lines[from..m.start].concat());
            let _ = writeln!(moved, "\n{}", lines[m.start..end].concat().trim_end());
            from = end;
        }
    }
    if moved.is_empty() {
        return (text.to_string(), moved);
    }
    kept.push_str(&lines[from..].concat());
    (format!("{}\n", kept.trim_end()), moved)
}

/// The section of `version` in a changelog, from its heading to the next `## ` heading, trimmed.
fn section(text: &str, version: Version) -> Option<String> {
    let heading = format!("## [{version}]");
    let start = text.lines().position(|l| l.starts_with(&heading))?;
    let lines: Vec<&str> = text
        .lines()
        .skip(start)
        .enumerate()
        .take_while(|(i, l)| *i == 0 || !l.starts_with("## "))
        .map(|(_, l)| l)
        .collect();
    Some(lines.join("\n").trim().to_string())
}

/// `text` with `new` above its first `## ` section, or at its end when it has none.
fn insert(text: &str, new: &str) -> String {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("## ") && !line.starts_with("## [Unreleased]") {
            return format!("{}{new}\n{}", &text[..offset], &text[offset..]);
        }
        offset += line.len();
    }
    let sep = if text.ends_with('\n') { "\n" } else { "\n\n" };
    format!("{text}{sep}{new}")
}

/// The string `key` of the `[project]` table, trimmed, `None` when absent or blank; an error when the configuration is
/// broken or the key of another type, which `release` refuses rather than read as absent.
fn setting(root: &Path, key: &str) -> Result<Option<String>, String> {
    let project = ProjectTable::read(root)?;
    let value = project.str(key)?.map_or_default(str::trim);
    Ok((!value.is_empty()).then(|| value.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: REL-4 (internal: the constant is compared to the seed file at once, with no release run)
    #[test]
    fn the_seeded_changelog_is_the_header() {
        let seed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../seed/CHANGELOG.md");
        assert_eq!(std::fs::read_to_string(seed).unwrap(), HEADER);
    }
}
