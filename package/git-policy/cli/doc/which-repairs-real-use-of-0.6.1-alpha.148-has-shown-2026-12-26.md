# Which repairs real use of 0.6.1-alpha.148 has shown, 2026-12-26

**Written by Claude**.
Unapproved and non-final.
A Pi run read the records of one computer and changed nothing;
no second session checked it.

The window runs from the account install at 2026-12-26T18:59:23-05:00
and the root handler install at 19:01 to the read at about 23:35-05:00.
Every account commit service started after 18:59 ran `0.6.1-alpha.148`;
the last `0.6.1-alpha.147` service retired at 19:45:38.
Read were the timing records below `.git/monochromatic-git-policy-cli*`,
both journals (`monochromatic-git-policy-cli` and `monochromatic-git-policy-cli-service`),
read-only `doctor`,
and `doc/handover/cli-git-rust-implementation.md`.
Paths below start at the repository root;
`.claude/worktrees/<name>` names a linked worktree.

## No repair was contradicted

Except the open-file lines under possible new defects,
no record shows a named repair in place and its fault returning.

## Shown

- An add typed in a linked worktree takes the quick clone route (task 265).
  Three records at 21:03:04,
  21:28:17 and 21:40:44 read
  `"typedFrom":"linked worktree"`,
  `"route":"clones"` and `"cloneMade":"yes"`.
  One later add at 22:50 fell to `Git's checkout`,
  which is the documented exclusion.
- The next removal finishes the one whose plan was cut off (task 262).
  `the removal plan pass: Finished the interrupted removal of the slot \`ci-root-typescript-landing\``
  stands at 20:13:07, and the same line for `ci-short-runs-more-legs` at 20:33:59.
  Both plans were finished and no second removal began beside them.
- The record of a cut-off add goes when nothing of that add is left (task 223).
  The 39 `.swept` marks under `.git/monochromatic-git-policy-cli/worktree-clones/v1/`
  were all written at 19:00:19,
  right after the install
  (first `a-cut-off-add-for-issue-7002.swept`,
  last `pi-the-small-web-programs-log-and-fail-the-same-way.swept`).
  No `removed the cut-off add record` journal line appears for this pass.
- A cut-off add swept without a mark is still known (task 281).
  `doctor --every-line` prints nine `zfs: slot-identity: pass:` lines that end
  ``the cut-off add left no clone, no snapshot, no registration, no mount and no folder,
  so its records were swept (`<name>.swept` stands). Keep the record. Nothing needs doing.``
- A filling takes its relink first (task 288,
  the relink half).
  In 65 of the 87 fillings a `the package state of <worktree> was relinked` line precedes
  that worktree's `the Cargo build directory of <worktree> ended:` line;
  for `probe-root-mounts-the-frozen-copy` they stand at 19:44:54 and 19:45:04.
  The root-side single claim has no distinct line in the system journal I could match.
- A stalled disk no longer costs a landing its answer (task 291,
  the landing half).
  After install 1,142 answers are `outcome=landed` and one is `client-gone`;
  no answer after install carries the unavailable failure code.
- The two slow looks run beside the repository's other work (task 295).
  21 lines read `the unfinished add settle: process <pid> is trying the unfinished adds,
  so this pass does not` (first at 20:33:40),
  and 47 lines read
  `the look left 1 push record waiting for the programs of the command that asked for their push`;
  no two passes of one kind ran at once.

## Not met in this window

For each,
the line or field that would show it.

- Another session's commit refuses no copy of an add (task 213):
  an add timing record on the `clones` route taken while a foreign commit held the index,
  and no `the source's index changed shape` line.
  Neither the line nor such a record appears;
  all 102 adds are unproven on this point.
- An untouched copied file holds no landed worktree (task 244):
  `<file> differs from the one in <other> and was not changed in the worktree <name>
  since the add, so it keeps nothing`.
  It appears only at 18:34:25,
  18:36:39 and 18:37:45,
  before the install,
  and never in 148.
- A dead empty index lock holds no commit (task 246):
  `removing the empty index lock <path> (device <d>, inode <i>, <n> bytes): it carries no marker of the service`.
  It never appears;
  the nine `lock-holder records of ended processes removed: 1` lines are another sweep.
- A landed worktree stays only when another branch was built on its tip (task 252):
  `the branch <builder> contains its tip and is still built on, so the worktree stays`.
  It never appears in 148.
- The leave-outs are found from the kept list,
  not the walk (task 254):
  an add record with `"leaveOutWay":"list"` and `leaveOutListSlot`.
  All 91 records in 148 that carry the field read `"leaveOutWay":"walk"`,
  first at 19:44:50;
  one reason is `the time spent asking the pool passed 2325/2335 ms,
  the 1/4 share of the walk's time allowed before walking`.
- A typed push asks again when the remote moved (task 258):
  `<error>; asking the remote again` from `what_a_dry_run_push_would_send.rs`.
  It never appears,
  and no push answer says `branch-moved` after install (11 said it before).
- The service lands a held commit by itself once its lock is gone (task 259):
  a commit timing record whose `heldAfterCeilingMs` is not null.
  All 84 records carrying the field read null,
  `.git/monochromatic-git-policy-cli/work/held` is empty,
  and the landing line never appears.
- A file older than its worktree always keeps it (task 276):
  a `left the worktree <name> in place` whose reason names an older file.
  No removal in this window met an ignored file older than the worktree,
  so the rule is untested.
- The root half follows no link when it unmounts at a slot (task 277):
  `Nothing was unmounted: the handler called no unmount` with `a symbolic link to`.
  It is absent from the root journal;
  the 68 root lines are `unmounted ... slot=... mount=0`,
  and the four refusals at 19:01 are `step=slot-entries` for `pi-ci-count-launcher` in the old unmounted state.
- A repeated add takes its claim from a running try (task 282):
  the claim handover line from `taking_the_slot_claim_over_a_try_to_settle.rs`.
  No line appears,
  and `.git/monochromatic-git-policy-cli/work/held` and its neighbours are empty.
- The service of a repository deleted from an empty folder ends (task 286):
  `the worktree of this commit service is gone (<path>), so it served nothing and stopped its own socket`
  for a repository folder left empty.
  The 19 such lines in 148 name removed worktrees of a standing repository,
  not a deleted one.
- A killed add that went back runs again (task 287):
  a resumed add timing record,
  or `the ignored-state copy an interrupted git worktree add owed <path> is still owed`.
  Neither appears after install.
- Two commands that meet one saved merge finish it (task 298):
  a saved merge record whose look yields `the saved merge is in the branch`.
  It never appears;
  `.git/monochromatic-git-policy-cli-merges` still holds only five old `.conflict-check` files.

## How long things take

The before window is 18:59 on 2026-12-25 to 18:59 on 2026-12-26;
the after window starts at the 18:59:23 install on 2026-12-26.
Only adds and commits of the main checkout and its worktrees are counted.

- Worktree adds,
  ZFS clone route:
  before,
  331 adds,
  median 53.4 s,
  p90 170.4 s;
  after,
  97 adds,
  median 44.5 s,
  p90 159.3 s (96 made a clone,
  one did not).
- Worktree adds,
  plain route:
  before,
  11 adds,
  median 268.4 s,
  p90 930.4 s;
  after,
  2 adds,
  median 544.7 s,
  p90 942.3 s.
  Three further adds were typed in a linked worktree and took the `clones` route.
- Filling a build folder after its add:
  before,
  the 147 service wrote no line,
  so the handover figure of 348 fillings at 367 s median stands;
  after,
  87 `Cargo build directory ... ended:` lines,
  median wait 9.3 s,
  p90 30.0 s,
  median work 23.0 s,
  p90 108.1 s.
- Commits:
  before,
  3,297 commits,
  median 3.926 s,
  p90 20.425 s;
  after,
  752 commits,
  median 3.881 s,
  p90 21.500 s.
- Commit outcomes by reason:
  before,
  3,233 landed,
  33 ended/core-finding,
  29 stopped/native-exit,
  one client-failure,
  one client-signal;
  after,
  737 landed,
  8 ended/core-finding,
  7 stopped/native-exit.
- Push trigger outcomes by reason:
  before,
  of 1,161:
  766 merge ahead-of-upstream,
  173 tip-unchanged,
  107 command-failed,
  49 no-upstream,
  30 revert ahead,
  11 cherry-pick ahead,
  8 cherry-pick command-failed,
  5 walk-undecided-ahead,
  3 head-detached;
  after,
  of 213:
  134 ahead,
  36 tip-unchanged,
  20 no-upstream,
  14 command-failed,
  4 revert ahead,
  3 revert tip-unchanged,
  2 walk-undecided-ahead.
- Push answers:
  before,
  4,037 done and 280 skipped push answers,
  3,481 landed requests,
  11 branch-moved,
  3 retrying,
  3 client-gone,
  one `failed:index-in-use`;
  after,
  829 done and 456 skipped push answers,
  1,142 landed,
  one client-gone.

## What the counts leave out

- The timing records and journals include throwaway and test repositories;
  the counts keep only paths of the main checkout and its worktrees.
- The before window includes the earlier release in use on 2026-12-25,
  not only alpha.147.
- The 147 service did not log the filling line,
  so its filling figure comes from the handover.
- Debug lines may not reach the journal;
  the 258 retry is a `debug` line in its source,
  so its absence proves little.
- The root journal holds multi-line reports after a header line;
  only lines I could match to a template were counted.
- A held commit never occurred,
  so the null `heldAfterCeilingMs` says the case did not arise.
- The window ends at the read,
  and timing files end at 2026-12-27T04:29Z (23:29 local).
- Absence of a repair's line may mean the state that triggers it did not arise.

## Possible new defects

- **No defect:**
  looked up on 2026-12-27,
  a merge parked on a conflict seemed to land by itself at the next merge.
  The coordinating session had settled the conflict three seconds before the commit,
  at 22:54:16,
  by taking the file of `main`.
  What was read first:
  commit `dcc7362b80f` at `2026-12-26T22:54:19-05:00` reads
  `Merge branch 'main' into feat/mvm-cli-dev-tools-in-the-bases-of-the-windows-computer`,
  with parents `302bf9cb0ab` and `f3d3d26b502`;
  `git merge-tree` reports a conflict between them.
  `.git/worktrees/feat-mvm-cli-dev-tools-in-the-bases-of-the-windows-computer/monochromatic-git-policy-cli-merges`
  was last modified at 22:33:15 and its `MERGE_RR` at 22:54:19,
  and no journal line names the merge.
- The service still runs out of open files.
  Two lines at `2026-12-26T22:33:12.967247-05:00` and `.972533` from service[212004] read
  `the Cargo build directory of .claude/worktrees/which-files-symphonia-refuses-and-ffmpeg-reads could not be filled:`
  followed by `.../out/chacha20-9f732307158066f5.d cannot be cloned (Too many open files (os error 24))`;
  the service's soft limit is 1024 and it held 55 files at the read.
- The handover's leave-out claim is not in the records.
  The handover says the 19:47 add `used the leave-out list` (task 254);
  its timing record at 19:47:29 reads `"leaveOutWay":"walk"` with
  `"leaveOutListSlot":"fix-git-policy-cli-the-plain-way-brings-the-ignored-files-too"` and age 22 s.
- The service round leaves `.git` housekeeping for later.
  Six lines read `the round leaves <n> housekeeping items of .git for a later round,
  because it spent <n> ms of its 30000 ms on housekeeping`,
  at 19:48:10,
  20:06:03,
  21:17:25,
  22:05:01,
  22:39:13 and 23:01:34.
