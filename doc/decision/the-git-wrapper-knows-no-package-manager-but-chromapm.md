# The Git wrapper knows no package manager but chromapm

Recorded on 2026-12-31 from the owner's words by Claude.
Unapproved and non-final:
the plan it links is not built or checked.

## The owner's words

- 2026-12-31:
  "Our git wrapper uses the internet when creating every worktree,
  even when we don't need to.
  Fix this too."
- 2026-12-31:
  "It might also be a chromapm fault."
- 2026-12-31:
  "The wrapper should have no knowledge of any pm other than chromapm.
  chromapm might need to do more than it does now."
- 2026-12-31:
  "no,
  it should try to reuse and only download when it can't,
  and do it auto.
  Not blocking."
- 2026-12-31:
  "chromapm should not know worktrees."

## What follows

**Written by Claude**,
and no word of the owner is changed here.
The wrapper keeps Git and worktrees and knows no package manager but chromapm;
chromapm keeps packages and folders and knows no worktrees.
The wrapper asks chromapm about folders:
for leave-outs before a copy,
for a suggestion,
and for one command that makes a copied folder's packages right.
Before any download chromapm reuses installed tools,
the account's stores,
and the source folder's copies,
also when the caller's data folder is empty or wrong;
only what cannot be reused is fetched,
by chromapm itself,
beside the new worktree,
which is usable at once.
The old tool-version cleanup reads folders remember rather than Git worktrees,
and a folder's borrowed allowance is a record the wrapper asks chromapm to write,
not a Git worktree test.
The full plan is [the Git wrapper knows only chromapm](../planning/the-git-wrapper-knows-only-chromapm.md).
