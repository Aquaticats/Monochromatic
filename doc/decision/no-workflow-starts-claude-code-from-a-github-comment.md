# No workflow starts Claude Code from a GitHub comment

## Status

Accepted by the owner on 2026-12-24.
In force.

## Decision

`.github/workflows/claude.yml` is removed,
and no workflow starts Claude Code because of a comment,
an issue or a review.

## Why

The repository is public,
so anyone may write a comment,
and every comment started the workflow beside the secret `CLAUDE_CODE_OAUTH_TOKEN`.
Only the action's own check of the author's rights stood in between.
zizmor rates that trigger High.

It never did its job.
GitHub counted,
on 2026-12-24,
no passed run,
one failed run (2026-08-19T18:35:01Z) and 2,500 skipped ones.

## The owner's answer

Asked "Should the workflow claude.yml go?",
with the choices to remove it,
to limit it to the owner's own comments,
or to leave it,
the owner chose:

> Remove it (Recommended)

## What is left

No workflow reads the secret `CLAUDE_CODE_OAUTH_TOKEN` any more.
Deleting it in the repository settings is the owner's to do.
