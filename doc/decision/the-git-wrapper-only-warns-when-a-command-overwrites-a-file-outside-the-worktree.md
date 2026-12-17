# The Git wrapper only warns when a command overwrites a file outside the worktree

Recorded 2026-12-17T02:16:10-05:00 by the session that asked.

## The question

`git checkout-index -f --prefix=<place>` and `git read-tree -u --prefix=<place>` write files to the place after `--prefix`.
That place can lie outside the worktree,
or be reached through a link.
A file that stands there is overwritten by Git without a word,
and Git holds no copy of it.
The README of the wrapper had called this a known limit since 2026-12-15 (issue 6981),
which was a session's line and no decision of the owner.
A branch that refuses such a command was finished when the question was asked.

## The answer

Three ways were put to the owner,
with the recommendation to refuse:

- "Refuse (Recommended)":
  the command is refused while a file or link stands where Git would write,
  and an opt-out lets it through.
- "Keep the known limit":
  nothing changes.
- "Only warn":
  "The command runs,
  and the wrapper names the overwritten file afterwards.
  Pro:
  nothing is ever blocked.
  Con:
  the file is already gone when the message appears."

The owner chose "Only warn".

## What follows

- Outside the worktree neither command is blocked,
  and no option is needed to let it through.
- After the command the wrapper names the files that stood there and were overwritten.
  It keeps no copy of them:
  the owner was told so and did not ask for one.
- This holds for files outside the worktree.
  Inside it the earlier rule stays:
  a command that would discard a person's work is refused,
  with an opt-out
  ([decision](cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md)).
