# Which repairs real use of 0.6.1-alpha.150 has shown, 2026-12-28

**Written by Claude**.
Unapproved and non-final.
A Pi run read the records of one computer and changed nothing;
no second session checked it.

The window runs from the account install at 2026-12-28T07:59:47.795895-05:00 to the read.
The installed toolchain directory was written at 07:59:47,
and the first service line naming `0.6.1-alpha.150` is at 07:59:49-05:00 (instance `58602b83c25cd8c429dddde32c840148`).
The last `0.6.1-alpha.149` service started at 07:57:00-05:00.
Root's half remains `0.6.1-alpha.149` and is outside this window.

## Sources and what they cover

- The account journal was read through about 14:29:41-05:00,
  and the extracted journal file ends at 14:31:19-05:00.
  It held 137,675 lines,
  with no gap over 120 seconds.
  The extract file `user-journal.jsonl` holds 120,481 lines.
- The system journal was read through about 14:29:46-05:00,
  27,476 lines belonged only to it.
  It has one gap,
  from 2026-12-28T02:55:54-05:00 to 03:19:32-05:00,
  1,418 seconds,
  around the reboot and the silent-journal repair.
  The user journal did not show that gap.
- The extracted service and wrapper rows numbered 9,749 service lines and 281 wrapper lines in the whole journal,
  and 3,305 service lines and 90 wrapper lines after the install.
  In the window ending at 14:30 there were 3,395 rows:
  3,305 service and 90 wrapper.
  Thirteen wrapper rows carried no message text,
  despite having a recorded command line.
- A supplementary journal read since 14:30-05:00 saw three later fillings at 14:34:21,
  14:37:21 and 14:38:42-05:00.
  The counts in "How long things take" stop at 14:30-05:00,
  and those three fillings are excluded from its totals.
- Read were the timing records under `.git/monochromatic-git-policy-cli*`,
  the state folders under `.git/monochromatic-git-policy-cli/`,
  the kept-worktree records,
  the service journals under `~/.local/state/monochromatic-git-policy-cli/service/`,
  and the source of the installed release at commit `86a48644c18`.
  Paths in this page start at the repository root unless they name a home or runtime folder.
  `.claude/worktrees/<name>` names a linked worktree.
- The root handler's own journal and its worktrees are not part of this read.

## No repair was contradicted

No record shows a repair of this release in place and its fault returning.
The list of repairs that real use did not meet is in "Not met in this window".

## Shown

- The commit service takes its hard limit of open files (task 317).
  The service process `3953527`,
  started at 14:31:09-05:00,
  read `Max open files 1048576 1048576 files` in `/proc/3953527/limits`,
  in place of the old soft limit of 1024.
  No service or wrapper line in the window names `Too many open files` or `EMFILE`.
  All 38 ended fillings published or kept their entries with no failure,
  3,415 published and 5 kept.
- A filling leaves out older unit folders (task 330).
  The last filling before the install,
  at 07:59:31-05:00,
  cloned 114,369 entries and 12,301,155,045 bytes.
  The first after it,
  at 08:02:00-05:00,
  cloned 110,179 entries and 11,540,522,235 bytes.
  The same pair `(110179, 11540522235)` appears in 26 of the 38 fillings until 14:29,
  so the copied size stayed flat across the window instead of growing by the hour.
  The live source was larger than the 06:52 measurement in the handover,
  where the filter measured 62,407 entries and 9.1 GB in place of 84,940 and 13.5 GB;
  live fillings did not reach that smaller figure.

## Not met in this window

For each,
the line or field that would show it,
the search run,
and a positive control from the same records or source.

- Another session's commit refuses no copy of an add (task 213):
  an add timing record on the `clones` route taken while a foreign commit held the source index,
  and no `the source's index changed shape` line.
  All 39 add timing records after the install read `release="0.6.1-alpha.150"` and `exitCode=0`;
  31 took the `zfs` route with a clone and 8 took `Git's checkout`.
  A search of all service and wrapper text found no `the source's index changed shape` line.
  I did not prove that any of the 31 clone adds overlapped a foreign commit's index hold,
  so no add is evidence of this repair.
  Positive control:
  the same text search and timing extract found all 39 add records and 216 commit records,
  so the records were present and readable.
- The service lands a held commit by itself (task 259):
  a commit timing record whose `heldAfterCeilingMs` is not null,
  or a `work/held` record.
  All 216 commit timing records after the install read `0.6.1-alpha.150`:
  207 `outcome=landed`,
  5 `outcome=ended`,
  4 `outcome=stopped`.
  `heldAfterCeilingMs` was null or absent in every record,
  `.git/monochromatic-git-policy-cli/work/held` was empty,
  and no service line named a held commit.
  Positive control:
  the timing records carry the field and the service logged 207 landed answers in the same window.
- A new commit lands behind an earlier waiting one (task 268):
  a commit timing record with a non-zero `queuedBehind`,
  a non-empty `positions` list,
  or a committed order record.
  All 207 landed records read `queuedBehind=0` or lacked the field,
  every `positions` list was empty,
  and `heldAfterCeilingMs` was null.
  Positive control:
  the commit timing records include `positions`,
  `queuedBehind` and `waitingNotices`,
  and 11 records carry one waiting notice.
- A commit left out of a held batch is told so (task 310):
  a wrapper or service line saying a commit was left out,
  was not made,
  or waited behind a held batch,
  or a `retry-prepare` answer.
  The searches found none in 3,305 service lines or 90 wrapper lines.
  Positive control:
  the same search found the 11 waiting notices and all 216 commit records.
- The service of a deleted repository ends (task 286):
  `the worktree of this commit service is gone` for a repository folder left empty or deleted.
  The line appears 17 times,
  from 08:01:38 to 14:26:45-05:00,
  and all 17 paths are `.git/worktrees/<name>` registrations of a standing repository,
  never the repository's own `.git` directory.
  No line names a gone repository or a repository deleted from an empty folder.
  Positive control:
  the same line template matched all 17 removed-worktree exits,
  and the service logged `exiting reason=worktree-gone` for each.
- Two commands that meet one saved merge finish it (task 298):
  a saved merge record whose look yields `the saved merge is in the branch`,
  or a saved-merge line.
  No service or wrapper line contains `saved merge` or `in the branch`.
  `.git/monochromatic-git-policy-cli-merges` holds only old `2026-12-19` `.conflict-check` files,
  and no new merge record appeared.
  Positive control:
  the same directory scan found those old merge records and the journal extract was non-empty.
- The two wrapper controls that were red once are explained or stay green (task 313):
  a whole-run failure naming either control,
  or a later red of the lost fast-forward control.
  The local records hold no whole-run test result;
  the window has 216 commit answers and no service line about a control.
  I did not read the GitHub whole-run logs in this run,
  so this repair is not shown by real use here.
  Positive control:
  the release commit `86a48644c18` contains `cf0eaefb908` and `a76f34f761d`,
  and the commit timing extract holds the 216 answers.
- Refuse nothing over a file only Git's stale cache still lists (task 320):
  a line saying a status was asked again without Git's untracked cache,
  or a refusal over a stale untracked folder.
  No line contains `untracked cache` or `stale cache` in the service or wrapper window,
  and no refusal message appeared.
  Positive control:
  the same search matched unrelated refusal and cache words in the source,
  and the wrapper extract held 90 rows.
- A removal killed between reboot and new work keeps the newer work and finishes (task 321):
  `the removal plan pass: Finished the interrupted removal of the slot` or a resumed-removal line.
  No service line contains that text.
  The state folder `.git/monochromatic-git-policy-cli/removals-begun` had 27 old records and none newer than the release,
  and no `Finished the interrupted removal` line appeared.
  Ordinary worktree removals did run:
  35 worktrees were handed to the service for removal on main,
  and all 35 directed paths were gone at the read.
  Positive control:
  the same journal search and path check found those 35 ordinary removals.
- A half-written index lock is cleared (task 322):
  a line removing a cut index lock whose bytes are no whole index,
  or a lock holder ending with the lock gone.
  No service or wrapper line after the install names an index lock,
  a cut lock or a half-written lock.
  Positive control:
  the source at `86a48644c18` carries the lock-clearing code and its tests;
  the window's commit records show 216 index updates and none reports a cleared lock.
- Git's own words answer when Git ends early (task 332):
  a `Broken pipe`,
  `EPIPE`,
  `closed its input` or `its own words` line from a real command.
  No such line appears in the service or wrapper text after the install.
  Positive control:
  the same search found browser selector zygote broken-pipe lines outside the wrapper,
  and the source tests at `225a5d16ef7` carry the stand-in messages `fatal: cannot lock ref` and `refuses every reference input`.
- The landed sweep compares copied files only once (task 338):
  a record of a remembered comparison,
  a count of copied-file opens,
  or a second sweep with no open.
  No service line or timing field records the comparison memory.
  The sweep did run repeatedly:
  the same kept worktrees were examined at 08:05,
  08:12,
  08:17,
  08:30 and later,
  and 548 `finished work records swept` lines appear in the window,
  but those count work records and lock-holder opens,
  not copied ignored files.
  Positive control:
  the source at `f7fe637d602` has the memory and tests,
  and the repeated `left the worktree ... in place` lines show later sweeps ran.
- Never call a mounted worktree unmounted (task 343):
  a line from the independent reading,
  `the mount state could not be read`,
  or `the slot ... cannot be opened`.
  No such line appears in the service or wrapper window.
  One genuine not-mounted case did occur at 11:12:17-05:00:
  `the worktree .../<probe worktree> is a ZFS clone that is not mounted`,
  followed by `the Cargo build directory ... could not be filled`.
  The clone was not mounted and the work was left pending;
  no mounted worktree was named unmounted in the window.
  Positive control:
  that true unmounted line shows the not-mounted path was exercised.
- A pull that meets a held commit behind a lock succeeds (task 353):
  a pull record whose answer is a landed merge already on the branch,
  or a saved merge behind a held commit.
  No service or wrapper line names a pull meeting a held commit,
  and the held-commit state never appeared.
  Positive control:
  207 commit answers landed in the window and the merge source `479c325f318` is in the release,
  but none of the 39 adds or 216 commit records names this case.
- An unchanged inherited ignored file keeps no finished worktree (task 354):
  a removal report that names an ignored file unchanged since the add and deleted from the compared checkout.
  The repair is not in `0.6.1-alpha.150`:
  commit `a0f7af46353` was merged on 2026-12-28 at 10:55-05:00,
  after the installed release was built.
  The five worktrees kept at 08:05-05:00 for ignored files show the older rule still in the installed release.
  Positive control:
  the ignored-file notices are present in the service log,
  and the commit is on main only after the release.
- An open merge Git resolved itself blocks nothing (task 356):
  an abort or a saved second merge beside an unmerged index that Git resolved from a recorded resolution.
  The repair is not in `0.6.1-alpha.150`:
  `fc52e1a7fcc` and its merge `f56ce42b17c` landed after the release,
  with the merge recorded at 10:06-05:00 on 2026-12-28.
  No service line names `rerere`,
  `unmerged index entry` or a resolved-from-record merge.
  Positive control:
  the source at `f56ce42b17c` names the new behavior,
  and it is absent from `86a48644c18`.

## How long things take

The before window is the journal before the install,
and the after window starts at 07:59:47.795895-05:00 on 2026-12-28 and ends at 14:30-05:00.
Only adds and commits of the main checkout and its worktrees are counted.

- Worktree adds:
  after,
  39 adds,
  all release `0.6.1-alpha.150`,
  all exit code 0,
  median 15,211.977 ms (15.2 s),
  fastest 5,816.207 ms,
  slowest 589,479.066 ms (589.5 s).
  Before the install the add log was not counted in this read.
- Add routes:
  31 adds were typed in the main checkout and took `zfs` with a clone;
  8 were typed in a linked worktree and took `Git's checkout` with no clone.
- Why the 8 adds made no clone:
  every one carries
  `the add is typed in a linked worktree; the ZFS clone route serves only the main checkout; the add took the rung named Git's checkout, which is not a clone`.
- The ten slowest adds,
  their route and their longest step:
  1. 11:24:38.126-05:00,
     589.479 s,
     `Git's checkout` from a linked worktree,
     `copyIgnored` 545.537 s.
  2. 11:21:14.265-05:00,
     399.507 s,
     `zfs` from the main checkout,
     `zfsOriginSnapshotUnmount` 257.033 s.
  3. 11:21:44.221-05:00,
     285.955 s,
     `zfs` from the main checkout,
     `zfsSnapshot` 202.722 s.
  4. 10:33:50.333-05:00,
     144.319 s,
     `Git's checkout` from a linked worktree,
     `copyIgnored` 129.055 s.
  5. 14:10:39.261-05:00,
     132.195 s,
     `Git's checkout` from a linked worktree,
     `copyIgnored` 122.329 s.
  6. 12:10:45.045-05:00,
     123.394 s,
     `Git's checkout` from a linked worktree,
     `copyIgnored` 106.222 s.
  7. 13:44:33.020-05:00,
     108.950 s,
     `Git's checkout` from a linked worktree,
     `copyIgnored` 98.037 s.
  8. 14:08:26.674-05:00,
     98.018 s,
     `Git's checkout` from a linked worktree,
     `copyIgnored` 88.035 s.
  9. 11:11:42.205-05:00,
     97.776 s,
     `zfs` from the main checkout,
     `zfsFinish` 17.662 s.
  10. 13:41:08.842-05:00,
      83.226 s,
      `Git's checkout` from a linked worktree,
      `copyIgnored` 72.005 s.
- Filling a build folder:
  38 `the Cargo build directory ... ended:` lines after the install through 14:29,
  median 110,179 entries,
  median 11,540,522,235 bytes,
  median wait 6,335 ms,
  median work 58,696 ms,
  longest wait 70,231 ms and longest work 450,963 ms.
  One filling did not end:
  at 11:12:17-05:00 the worktree a temporary probe worktree was a ZFS clone that was not mounted,
  so the work was left whole and pending.
  The three supplementary fillings at 14:34,
  14:37 and 14:38 each read 110,252 entries and 11,543,675,006 bytes.
- Commits:
  216 commit timing records after the install,
  all release `0.6.1-alpha.150`.
  Outcomes:
  207 landed,
  5 ended,
  4 stopped.
  The five ended records are 3 `core-finding`/`commit-only`/`pathspec-required`
  and 2 `core-finding`/`explicit-path-commit`/`pathspec-matches-nothing`.
  The four stopped records are `native-exit` at step `git commit`,
  status 1.
- Push outcomes:
  253 done and 32 skipped.
  Each skipped record says the branch was not pushed because its upstream name differs
  or `push.default` is unset,
  and that the commit stays local.
  No push outcome says failed.
- Worktrees after landing:
  36 unique `handed the removal of the worktree` messages appear after the install.
  35 handed a worktree on `main` to the service for removal,
  and none of those 35 directories existed at the read.
  There were 16 unique `left the worktree ... in place` messages,
  and 7 of those worktrees still existed at the read:
  5 were kept because they hold ignored files that main does not hold with the same bytes,
  including `package/file-manager/variant-qt/.qmlls.ini`,
  `create.pid`,
  and `doc/planning/waste-plan-2026-12-28.local.html`;
  2 were kept because processes were working in them.
  Nine further worktrees that had once been left in place were gone by the read,
  removed after their processes ended or after a later sweep.
  `.git/monochromatic-git-policy-cli/kept-landed-worktrees` gained two records after the release,
  one at 10:55:29 and one at 14:23:04-05:00,
  and holds seven records in all.
  `.git/monochromatic-git-policy-cli/worktree-deletions.jsonl` gained 31,372 deletion records after 12:59:47Z,
  the last at 19:29:33Z for a plain test worktree.

## Every message a person or agent could read as failure

These are the service and wrapper messages in the window that say a thing stopped,
was refused,
was not done,
was not pushed,
or could not be read.
Ordinary informational lines such as `ready`,
`rules warmed`,
`kept references`,
`automatic maintenance ran`,
`the review of <commit> is done`,
`removed the records of 57 old finished batches`,
`the package state ... was relinked`,
`Git removed the empty staging folder`,
and fast-forward `git merge` output are left out.

- The service's own worktree was gone:
  17 lines from 08:01:38 to 14:26:45-05:00 read
  `the worktree of this commit service is gone (<path>), so it served nothing and stopped its own socket`.
  All 17 paths are removed linked-worktree registrations,
  not the main checkout.
- Service exits:
  49 lines read `exiting reason=signal-15` or another signal,
  17 read `exiting reason=worktree-gone`,
  6 read `exiting reason=idle`,
  5 read `exiting reason=retire`,
  and one read `this commit service of <instance> was retired before it served anything,
  and it stopped its own socket so no connection starts it again`.
- A filling could not run:
  at 11:12:17-05:00 two lines read `the worktree .../<probe worktree> is a ZFS clone that is not mounted`,
  and `the Cargo build directory of .../<probe worktree> could not be filled:
  the worktree ... is a ZFS clone that is not mounted ... so this work was left whole and pending`.
  The clone's claim was later `released`,
  and its slot was gone from `git worktree list` and the ZFS list.
- Failed work records swept:
  6 lines read `failed work records swept: 1 entries, 1 opens, 1 stats, 0 removals`,
  from 08:00:49 to 11:19:28-05:00.
- A lock-holder sweep removed a record:
  one line at 11:45:48-05:00 read `lock-holder records of ended processes removed: 1, records read: 1`.
- Housekeeping was left for a later round:
  41 lines from 08:01:31 to 14:25:29-05:00 read `the round leaves <n> housekeeping items of <path> for a later round`,
  naming `subvolume-delete-*`,
  `maintenance-*`,
  `prewarm-*` and `landed-sweep-*` items.
- A push could not speak for the waiting command:
  12 lines read `the look left 1 push record waiting for the programs of the command that asked for their push,
  so the push cannot search or speak as that command would until they arrive or that command ends`.
- Skipped pushes:
  32 service records read `outcome=skipped` and say the branch was not pushed,
  naming the upstream name mismatch or unset `push.default`;
  each ends `Nothing was pushed or changed; the commit is saved locally.`
- An ignored file keeps nothing:
  267 service lines read
  `<file> differs from the one in <main> and was not changed in the worktree <worktree> since the add,
  so it keeps nothing`,
  mostly `forbidden-strings.append.local.txt` and the planning `waste-plan-*.local.*` files.
- A worktree was kept:
  the 16 `left the worktree ... in place` lines say why it stayed,
  naming ignored files main does not hold with the same bytes or processes working in it.
- Wrapper output:
  no wrapper line in the window carried a failure,
  refusal or error word.
  The non-empty lines were ordinary `git clean --force -d said: Removing ...` output,
  fast-forward `git merge --ff-only` output and five `git fetch --no-tags` notices.
  The 13 empty wrapper rows are not failure text.

## What the counts leave out

- The timing records and journals include throwaway and test repositories;
  the counts keep only paths of the main checkout and its worktrees where the record names a path.
- The supplementary journal read after 14:30 saw three fillings through 14:38:42,
  excluded from the 38 filling figures.
- The root handler's half is alpha.149,
  so root-side lines,
  root unmounts and root mount refusals are outside this read.
- Some debug lines do not reach the journal;
  a repair whose only line is debug cannot be ruled out by its absence.
- The timing files continue to rotate and grow during the read;
  the figures come from the extract cut at 14:30-05:00.
- The system journal gap from 02:55:54 to 03:19:32 has no system-journal lines,
  though the user journal covered it.
- No held commit,
  saved merge,
  stale-cache refusal,
  cut index lock,
  early Git input close,
  interrupted removal or deleted repository occurred in the window,
  so those repairs are untested by real use here.
- The two repairs merged after the install,
  tasks 354 and 356,
  were never carried by `0.6.1-alpha.150`.
- The GitHub whole-run logs for task 313 were not read in this run.
- [The 0.6.1-alpha.148 page](which-repairs-real-use-of-0.6.1-alpha.148-has-shown-2026-12-26.md) gives the earlier window.
  The package's rules are in [README.md](../README.md) and [SPEC.md](../SPEC.md).
