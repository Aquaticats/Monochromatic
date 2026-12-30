# Which commit, merge and push repairs real use has met, 2026-12-30

**Written by Claude**.
Unapproved and non-final.
Read only:
no case was provoked,
no service was started or stopped,
nothing in `.git` was changed,
and no issue was closed or commented on.

## Sources and version times

- Issues 7019,
  7155,
  7289,
  7290,
  7298,
  7306,
  7307 and 7315 were read with `gh issue view <number> --comments`;
  where an issue had no comment,
  its repair release came from `git log --grep` and `git show`.
- The user journal was read with
  `journalctl --user --since 2026-12-26 --lines 1000000 --no-pager --output=json --no-hostname`,
  filtered to `SYSLOG_IDENTIFIER` `monochromatic-git-policy-cli` or `monochromatic-git-policy-cli-service`.
  Its rows run from `2026-12-26T05:00:02.186434Z` to `2026-12-30T10:21:49.029333Z`.
- `monochromatic-git-policy-cli-commit-timing.jsonl` and its rotations were read
  from the first row at `2026-12-26T19:26:08.862Z` to the last at `2026-12-30T10:20:20.024Z`.
- The push-trigger and audit logs and their rotations were searched,
  and the other files starting `monochromatic-git-policy-cli` in `.git` were included in the searches.
- Install times are the commits touching `chromapm.lock.json`,
  converted to UTC.
- `0.6.1-alpha.110`:
  commit `3c0cd287f8f`,
  `2026-12-17T16:28:21Z`.
- `0.6.1-alpha.128`:
  commit `9f22a3d6a71`,
  `2026-12-21T23:14:57Z`.
- `0.6.1-alpha.144`:
  commit `60b37513530`,
  `2026-12-25T10:34:30Z`.
- `0.6.1-alpha.145`:
  commit `e7af0ea6677`,
  `2026-12-25T23:50:57Z`.
- `0.6.1-alpha.146`:
  commit `31b5c97f1da`,
  `2026-12-26T02:34:38Z`.
- `0.6.1-alpha.147`:
  commit `f5d76e09836`,
  `2026-12-26T11:55:44Z`.
- `0.6.1-alpha.148`:
  commit `83aa7ad8f4b`,
  `2026-12-26T23:59:23Z`.
- `0.6.1-alpha.149`:
  commit `8bed57f3e89`,
  `2026-12-27T09:40:10Z`.
- `0.6.1-alpha.150`:
  commit `ddd5358b4c1`,
  `2026-12-28T12:59:49Z`.
- `0.6.1-alpha.151`:
  commit `9bcc7d5110e`,
  `2026-12-29T10:27:18Z`.
- `0.6.1-alpha.152`:
  commit `5406e15a8d9`,
  `2026-12-30T01:25:29Z`.
- `0.6.1-alpha.153`:
  commit `fe5f2a4f772`,
  `2026-12-30T09:34:58Z`.

## Issue 7019: not met

The repair in `0.6.1-alpha.110` (`60666161829`,
installed `2026-12-17T16:28:21Z`) makes a push retry say that Git could not be asked and why.
A search of the journal for `Git could not be asked`,
`names no commit`
and `could not be asked` found the repaired sentence only in throwaway
fixture repositories under a package's target test folder.
For example at `2026-12-27T10:34:59Z`,
installed `0.6.1-alpha.149`,
the service wrote
`the commit <commit> was not pushed: Git could not be asked which commit refs/heads/<branch> names in this repository (git could not be started: No such file or directory (os error 2)), and the push is tried again`.
No line names an ordinary worktree or the main checkout,
so ordinary real use has not met this repair.
The issue records its fault on a rented machine,
whose service log was not retained,
so I could not run the search over the fault's own time.

## Issue 7155: met and went well

The repair in `0.6.1-alpha.128` (`b31ff44609b`,
`cc8a380f249`,
`1c1ad8b31b2`,
`ecdeadc892d`,
installed `2026-12-21T23:14:57Z`) writes the automatic manifest bump on a retried commit.
At `2026-12-27T09:51:05.365Z`,
installed `0.6.1-alpha.149`,
the commit timing record has `"outcome":"landed"`,
`"attempts":2`,
a `prepareSpans` entry named `policy entry write` with `"calls":1`,
`policy mono/dependent-version-bump at pre-forward` with `"calls":3`
and `"totalMs":366`,
and `policy mono/changed-package-version-bump at pre-forward` with `"calls":3` and `"totalMs":692`.
Its request is the one the service answered `outcome=branch-moved` at `2026-12-27T09:50:56Z` and then `outcome=landed`.
At `2026-12-27T07:13:35.957Z`,
installed `0.6.1-alpha.148`,
a second retry has the same fields:
`"attempts":2`,
one `policy entry write`,
and the bump policy at 296 ms;
the service answered its request `outcome=branch-moved` at `2026-12-27T07:13:34Z`.
Both retries landed and went well,
the latest at `2026-12-27T09:51:05.365Z`;
no later retry with a policy entry write appears through `2026-12-30T10:20:20.024Z`.
The journal's three `branch-moved` answers on `2026-12-26` before the timing log's first row have no timing record,
so their bump spans cannot be checked.
The fault's own time on `2026-12-21` precedes the retained journal,
so I could not run the search over the fault's own time.

## Issue 7289: met only on the way of a commit

The repair for `0.6.1-alpha.147`
(`156c07e6319`,
`4f4e64f25c3`,
`14169bef87a`,
installed `2026-12-26T11:55:44Z`) sets aside a stale lock PID file and removes an empty index lock
when no live process holds it.
At `2026-12-27T06:21:10Z`,
installed `0.6.1-alpha.148`,
the service wrote
`removing the empty index lock <git dir>/worktrees/<worktree>/index.lock (device <device>, inode <inode>, 0 bytes): it carries no marker of the service, its Git lock PID file names PID <pid>, which this process table does not have, and the scan of every process this service could read found no process with it open (unreadable processes: <count>); the owner chose this removal on 2026-11-07 ("Service removes it")`.
At the same second the service answered that request `outcome=landed`
for branch `<branch>` in `<worktree>`,
so the lock was removed and the commit landed.
The line is the commit service's landing path,
not a merge or a forwarded command.
The issue is about a merge and a `git add`,
so its own case is not shown.
The fault on `2026-12-25` at 19:55 (-05:00) precedes the journal,
so I could not run the search over the fault's own time.

## Issue 7290: the notice was written, and nobody has heard it

The repair in `0.6.1-alpha.144` (`410b74dd6f4`,
installed `2026-12-25T10:34:30Z`) makes a saved merge on a moved target again,
or leaves a notice for the branch's worktree.
At `2026-12-25T12:35:53Z`,
installed `0.6.1-alpha.144`,
the notice file `<checkout>/.git/monochromatic-git-policy-cli/unmade-merge-notices/<id>` was written with the line
`the merge of <branch> into <target>, saved for a later command, was not made again after <target> moved: the saved merge commit is signed, and it is not signed again without you. It is not in <target>. To land it, merge <target> into <branch> in the worktree of <branch>, settle what stands in the way, commit, and run `git merge -- <branch>` in the worktree of <target> again.`
The notice still stands in the common Git directory,
so no command in that branch's worktree has read and printed it.
The branch is gone,
so no worktree will read it.
Nothing is lost:
the change of that branch is on `main` since `2026-12-24` (`f50f53fb289`).
A notice whose branch is gone is never told and never removed.
No `made again` line for a saved merge appears in the retained logs.
The fault on `2026-12-24` at 21:26 (-05:00) precedes the journal and the repair install,
so I could not run the search over the fault's own time.

## Issue 7298: only the words about a shallow repository were met

The repair in `0.6.1-alpha.145` (`77784b0fa74`,
`bb8372f289e`,
`2368d86de44`,
`d812e9140a9`,
installed `2026-12-25T23:50:57Z`)
refuses a shallow fetch or pull and words a shallow repository's stand-down and its missing maintenance.
At `2026-12-26T05:16:43Z`,
installed `0.6.1-alpha.146`,
the wrapper wrote
`this worktree was not made as a snapshot, so it took longer, because the main checkout could not be read to prove it unchanged (the repository is shallow (<scratch clone>/.git/shallow cuts its history), so the object reader stands down; `git fetch --unshallow` brings the whole history back).`
At `2026-12-26T05:17:44Z`,
same version,
the service wrote
`no maintenance while the repository is shallow (<scratch clone>/.git/shallow cuts its history); `git fetch --unshallow` brings the whole history back`.
Both lines come from a real shallow scratch clone.
No line refuses a fetch or pull with a cutting option in the journal,
so the repair itself is not shown.
The fault on `2026-12-24` at 23:42 (-05:00) precedes the journal and the install,
so I could not run the refusal search over the fault's own time.

## Issue 7306: not met

The repair in `0.6.1-alpha.145` (`4742c273bd3`,
`610b4d3c022`,
`8382a597a71`,
installed `2026-12-25T23:50:57Z`) waits for a living but slow commit service and says it is alive.
A search of the journal for `has sent nothing for`,
`has said nothing for`,
`still waiting for the commit service`,
`a commit cannot land twice`
and `and is alive` matched nothing.
The timing log's `waitingNotices` counts service wait messages,
not the client notice about a silent service;
`longestQuietMs` is a Git step's longest quiet gap.
The reported fault at `2026-12-25` 01:40 (-05:00) precedes the journal
and the timing log,
so I could not show a positive control over the fault's time.
No retained log shows this repair after its install.

## Issue 7307: met and went well

The repair in `0.6.1-alpha.145` (`08066ef3553`,
installed `2026-12-25T23:50:57Z`) lets one sweep of a repository's lock-holder records run at a time
and logs its beginning and records read.
At `2026-12-26T06:47:17Z`,
installed `0.6.1-alpha.146`,
the service logged `a sweep of the lock-holder records begins`
and at `2026-12-26T06:47:18Z` logged `lock-holder records of ended processes removed: 0, records read: 53`.
The daily sweeps at 06:47 each show one beginning and one end:
`2026-12-27T06:47:20Z` with `records read: 55` on `0.6.1-alpha.148`,
`2026-12-28T06:47:27Z` with `records read: 55` on `0.6.1-alpha.149`,
`2026-12-29T06:47:33Z` with `records read: 45` on `0.6.1-alpha.150`,
and `2026-12-30T06:47:51Z` with `records read: 45` on `0.6.1-alpha.152`.
No `not swept whole` warning matched,
and no two sweep starts with the same repository path overlapped.
The fault on `2026-12-25` 01:29 and 01:43 (-05:00) precedes the journal
and the install,
so I could not run the search over the fault's own time.

## Issue 7315: met and went well

The repair in `0.6.1-alpha.145` (`1c16f4633c9`,
`630734c1b51`,
installed `2026-12-25T23:50:57Z`) takes relinks before housekeeping and claims only a wave.
At `2026-12-30T00:08:21Z`,
installed `0.6.1-alpha.151`,
the service logged `the package state of <worktree> was relinked relink_ms=1293 at_ms=1798589301999`,
and in the same second logged
`the round leaves 2 housekeeping items of <checkout>/.git for a later round, because its 30000 ms bound decides only what may begin and cannot cut an item that has begun, and it spent 42159 ms on housekeeping: <items> at_ms=1798589301676`.
At `2026-12-26T07:30:34Z`,
installed `0.6.1-alpha.146`,
a relink finished in `relink_ms=2162`
as the round left 97 housekeeping items for a later round
after 46,118 ms of housekeeping.
The same pattern appears from `2026-12-26T07:30:34Z` through the latest at `2026-12-30T00:08:21Z`,
and every one read went well.
Those two lines do not say how long a person waited.
That was read on 2026-12-30 for the first ten worktrees made with `0.6.1-alpha.153`,
by name:
each was relinked between one and three seconds after its add had ended,
from `2026-12-30T09:35:24Z` to `2026-12-30T10:38:33Z`,
while housekeeping rounds of the same hours left items for later.
No merge line saying the packages follow appeared in the journal,
and no log line states how many items were claimed.
The fault on `2026-12-25` at 03:53 to 04:05 (-05:00) precedes the journal and the install,
so I could not run the search over the fault's own time.
