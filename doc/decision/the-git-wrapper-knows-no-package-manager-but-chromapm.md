# The Git wrapper knows no package manager but chromapm

Decided on 2026-12-31 by the owner's words and answers,
recorded by Claude.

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

## The owner's answers of 2026-12-31 at 13:28

- Question:
  "The line between the wrapper and chromapm:
  shall I build it like this?"
  The question named the three calls (which paths may a copy leave out;
  make the packages of this folder right,
  that other folder has them already and this one may do what that one may;
  this folder is gone),
  a worktree by plain Git needing one `chromapm allow`,
  and the worktree being made all the same when chromapm is missing or broken.
  Answer:
  "Build it like this (Recommended)".
- Question:
  "If a tool is still being downloaded in the background and somebody starts it,
  what should happen?"
  Answer:
  "Wait and say so (Recommended)".
  The answer says it prints one line,
  waits for the download and then runs;
  if the download fails,
  it ends with the reason.
  The wait has no fixed ceiling of its own;
  it ends when the download ends,
  and a download that makes no progress is ended by chromapm and is then a failed one,
  so nothing waits forever.

## What follows

**Written by Claude**,
and no word of the owner is changed here.
The wrapper keeps Git and worktrees and knows no package manager but chromapm;
chromapm keeps packages and folders and knows no worktrees.
The wrapper asks chromapm about folders:
for leave-outs before a copy,
and for one install command that makes a copied folder's packages right
and decides by itself whether a merged folder is stale.
The wrapper calls `chromapm forget <folder>` when it removes a worktree.
Before any download chromapm reuses installed tools,
the account's stores,
and the source folder's copies,
also when the caller's data folder is empty or wrong;
only what cannot be reused is fetched,
by chromapm itself,
beside the new worktree,
which is usable at once.
A tool started while still being downloaded prints one line,
waits for the download and then runs,
and ends with the reason when the download fails.
The old tool-version cleanup reads a record of folders rather than Git worktrees;
a folder gone without a `chromapm forget` call is judged by its recorded parent and file system,
keeping only the tool versions its lock named.
A folder's borrowed allowance is a record the wrapper asks chromapm to write,
not a Git worktree test.
A worktree made by plain Git needs one `chromapm allow`,
and a missing or broken chromapm still leaves the worktree made.
The full plan is [the Git wrapper knows only chromapm](../planning/the-git-wrapper-knows-only-chromapm.md).
