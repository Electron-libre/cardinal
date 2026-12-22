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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-22

## Understanding
A key `changelog_hidden_scopes` names the scopes whose commits `release <version>` leaves out of Added and Fixed; the
version and Breaking still follow them. Out of scope: hiding by type, path or commit. Differs from the approach:
Changed is not filtered, it only holds commits read without the convention, which have no scope (REL-12).

## Plan
1. [x] Hidden scopes: `release.rs` reads the key, filters the section and warns of an unknown scope (through
   `commit_check::scopes`); the key documented in `seed/.claude/cardinal.toml`, `conventional-commits.md` (`files/`,
   then `just sync`), `docs/usage.md`, `docs/architecture.md` and `docs/tutorial.md`; about 250 lines; verified by a
   new `crates/cardinal/tests/release_scopes.rs` (`release.rs` there is near the file size limit); makes true REL-18,
   REL-19, REL-20 and REL-H3. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 7f93e110db7685b2b8dd5de4ed5da0d0f9ff8629
- A hidden commit still counts for the proposed version (REL-1 unchanged), a breaking one stays under Breaking, and
  Changed is not filtered.
- `docs/tutorial.md` is left as is: its table holds only the keys a first adoption sets.

## Summary of deliverable 1
done: `release <version>` leaves the scopes of `changelog_hidden_scopes` out of Added and Fixed.

| check | result |
|---|---|
| `cardinal run project-check` | green |
| specs | `release.md` accepted, REL-18 to REL-20 and REL-H3 traced |
| size | about 230 changed lines, no file over the limit |

red: REL-18, REL-H3: left `["### Added", "- add a page", "### Fixed", "- repair a menu", "- repair a save"]`, right
`["### Fixed", "- repair a save"]`; REL-19: no warning; REL-20: exit 0.
not verified: none. decisions needed: none.

Code review: no findings. Three runs by separate agents: the line of `review-target` was read as the commit `7f93e110`
itself (empty scope); `7f93e110..HEAD` was reviewed but recorded from `HEAD`; the last one named the command
`git diff '7f93e110' -- …`, which the marker records from the base. The skill does not print the scope it read.
