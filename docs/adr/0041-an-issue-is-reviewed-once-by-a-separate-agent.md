# 0041. An issue is reviewed once, by a separate agent

Status: Accepted
Date: 2026-12-22

## Context
The workflow asked for a `low` review per deliverable and a `high` one per issue, and the commit gate recorded a review
when the `Skill` call of `/code-review` returned. That call returns when the review ends only if it runs in the
foreground of a fork. In the transcripts of 2026-11-27 to 2026-12-22 it returned at the launch: from the terminal the
review went to the background, from the desktop app it was loaded in the session that wrote the code. There, 1,282
`low` reviews were 94% empty and 46% ran no read command, and a `high` review found 1.9 findings against 6.95 in a
separate agent. Called from a subagent in the desktop app, `/code-review` runs in a fork of its own and returns its
findings (9 calls observed, Claude Code 2.1.335 and 2.1.354).

## Decision
The session starts an agent with the Agent tool and asks it to run `/code-review` and return the findings as they are.
The gate counts a review only when the event of the hook carries its result. An issue gets one `high` review of its
whole diff before it closes, none per deliverable: `close-issue` checks it, and the `pre-commit` hook lets the commits
of a claimed issue through. A commit outside an issue keeps its own `low` review.

An agent of our own in `.claude/agents/` was not kept: it would add a prompt to maintain and a description to every
session, and `/code-review` already does the review. Refusing the `Skill` call beforehand was not kept either: the
user may want a review in the conversation, which simply does not count.

## Consequences
A defect of the first deliverable is found at the end of the issue, so its fix may touch what was built on it; the
tests and `project-check` stay per deliverable. The commits of an issue are unreviewed until it closes: pushing them
before that publishes unreviewed code. A review that closed an issue is spent: it still covers the issues of its queue
done when it ran, and nothing written since; a commit made on the branch after the close has its own review. ADR 0026 said that a subagent may not start the reviewers of `/code-review`:
no longer true. The gate rests on the fields of an undocumented event: if Claude Code changes them, no review counts
and the user's waiver is the way out. Not checked from the terminal, where the nested call is expected to behave alike.
