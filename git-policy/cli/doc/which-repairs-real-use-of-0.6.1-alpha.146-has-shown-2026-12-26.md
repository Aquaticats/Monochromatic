# Which repairs real use of 0.6.1-alpha.146 has shown, 2026-12-26

**Written by Claude**.
Unapproved and non-final.
A Pi run read the records of one computer and changed nothing;
no second session checked it.

The window runs from the install at 2026-12-25T21:34:39-05:00 to about 2026-12-26T06:00-05:00.
Every commit service started in it was `0.6.1-alpha.146`.
Read were the wrapper's own records below `.git` of the main checkout
(commit timing,
worktree-add timing,
work records,
clone records) and the journal lines of the wrapper and its service.
A repair counts as shown only when a record of this release names its case.

## No repair was contradicted

No record shows a case in which a repair was in place and the fault came back.

## Shown

- One service at a time tries an unfinished add.
  An add cut off at 01:32 stayed unfinished,
  and three later services wrote `process ... is trying the unfinished adds, so this pass does not`.
- A new worktree keeps the images it already holds.
  The timing records of the clone route carry `largeFilesLeftUnread=1862` and `largeFilesLeftAfterHashing=14`.
- A commit waits for a service that is only slow.
  Of the commits after the install,
  21 met the service of the release before,
  waited one round and were answered by the new one.
- One service sweeps the lock records.
  One sweep began and ended,
  read 53 records,
  and no second one began beside it.
- One removal of a worktree makes one record.
  The removal handed over at 21:49:19 has exactly one.

## Not met in this window

For each,
the line or field that would show it.

- A push that waits behind another push says so:
  a service line `waits behind the push of`.
- A restarted worktree add takes seconds:
  an add timing record of a resumed clone.
  The question to the pool it relies on ran in 16 other adds.
- Old lock records of Git commands go:
  `lock-holder records of ended processes removed:` with a count above zero.
- A saved merge lands on a branch that moved:
  a wrapper line that the saved merge was made again.
- Git is refused in a worktree still being made:
  a refusal with `still being made`.
- A restarted add waits for a busy copy:
  the add's notice that names the holder.
- A worktree is made although a tracked link is missing:
  an add line that names the link and goes on.
- The clone route is kept when a helper answers late:
  an add line that names the late receipt.
- A refused clone is set aside at once:
  `removed the records and origin snapshot of the set-aside clone`.
- A large merge does not lose to small commits:
  the merge line that names a file kept whole.
- A fetched commit holds no landed worktree:
  the one candidate is held by ignored files that differ,
  which is another reason.
- A wait on a rented machine that is gone ends:
  the sentence that names machine,
  step and time.
- The record of a look whose cleanup failed ends:
  no such look took place,
  and none stands as running.

## How long a commit takes

Of 1,433 commits landed after the install,
the median is 4.5 s,
the ninetieth percentile 22.2 s and the longest 59.9 s.
In the longest,
the longest single step was `git commit` itself with 12.6 s.
