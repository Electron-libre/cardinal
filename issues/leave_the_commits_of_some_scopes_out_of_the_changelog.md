---
priority: medium
why: 'A project that posts its changelog to its community has commits (its showcase site, its sales infrastructure) the community does not care about.'
---
# Leave the commits of some scopes out of the changelog

# Goal
A project names in `.claude/cardinal.toml` the commit scopes whose commits `release <version>` leaves out of the
sections it writes in `CHANGELOG.md`: a `feat(site): …` or `fix(host): …` is then listed under no subsection. The
expected outcome is a changelog that only holds what its readers use, while the version still follows every commit.

# Findings
* A project posts the section of `CHANGELOG.md` of each release to its Discord community; its showcase site and the
  supervisor of its hosted service, committed as `feat(host)` and `fix(host)`, fill its Added and Fixed lists with lines
  of no use to its players (feedback of its user, 2026-12-14).
* `release.rs` maps `feat` to Added and `fix` to Fixed whatever the scope (REL-4); `commit_scopes` already lets a
  project add scopes (`commit_check.rs`).

# Approach
1. A key, e.g. `changelog_hidden_scopes = ["site", "host"]`, read by `release <version>`: a commit of a listed scope is
   not written under Added, Fixed or Changed.
2. To decide: whether a hidden commit still counts for the version proposed (REL-1; likely yes, a `feat` stays a minor),
   and whether a breaking one is still listed under `### Breaking` (likely yes).
3. Each scope of the key checked to be a known scope (built-in or `commit_scopes`), with a warning otherwise.
4. The key documented in the template of `cardinal.toml` and in the commit convention.

# Specs
* `specs/release.md`: amends REL-4 (and REL-1 or REL-2 if the version changes); a new requirement for the key.

# Resources
* `crates/cardinal/src/tools/release.rs`, `crates/cardinal/src/tools/commit_check.rs`, `specs/release.md`.
