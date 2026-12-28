# Where a worktree add spends its time under concurrency

**Written by Claude**.
Unapproved and non-final.
Read-only analysis of the recorded add timing files and one throwaway add with an `execve` trace.
The throwaway was made under `.claude/worktrees/tmp-perf-probe-add` and removed.
No other worktree,
release,
or setting change was made for the measurement.

## What was read, the cutoffs, and what changed

The window is the adds after `0.6.1-alpha.150` entered use at `2026-12-28T12:59:00Z`
(`07:59` at `-05:00`) through `2026-12-28T16:45:00Z`.
The timing log is `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl`
with its generations `.19` and `.20`.
The other sources are the package repair records,
one `execve` trace of a throwaway add,
and the source on this branch.

Three events changed the old ranking on this page:

- `0.6.1-alpha.150` is in use since `2026-12-28T12:59:00Z` and no longer asks the pool
  for the quick leave-out list.
- About 24,400 leftover folders in `target` were deleted at `2026-12-28T12:58:00Z`
  (`07:58` at `-05:00`),
  so a leave-out walk now lists about 39,000 to 44,400 folders
  instead of about 68,500.
- 5,345 run folders of Pants and 647 logs were deleted at `2026-12-28T15:49:00Z`
  (`10:49` at `-05:00`).

All adds since `07:59` local,
`12:59:00Z`:

- 26 adds:
  23 successful `zfs` adds and 3 successful `Git's checkout` adds.
- 17 adds ran alone,
  median 17.1 s,
  longest 144.3 s.
- 9 adds ran together,
  median 16.0 s,
  longest 589.5 s.

Successful `zfs` adds alone since `07:59` local,
15 adds:

- whole:
  median 11.83 s,
  slowest 97.78 s.
- `zfsFinish`:
  median 4.151 s,
  slowest 17.662 s,
  sum 72.4 s.
- `zfsLeaveOuts`:
  median 1.913 s,
  slowest 17.344 s,
  sum 58.0 s.
- `git ls-files`:
  median 0.715 s,
  slowest 15.109 s,
  sum 43.5 s.
- `zfsCaptureFromSnapshot`:
  median 0.922 s,
  slowest 13.058 s,
  sum 44.9 s.
- `zfsProof`:
  median 0.850 s,
  slowest 10.364 s,
  sum 41.9 s.
- `zfsRestore`:
  median 0.573 s,
  slowest 12.146 s,
  sum 30.2 s.
- `git check-ignore`:
  median 0.264 s,
  slowest 5.059 s,
  sum 20.5 s.
- `zfsPreflight`:
  median 0.465 s,
  slowest 5.137 s,
  sum 17.2 s.
- `zfsMount`:
  median 0.217 s,
  slowest 10.084 s,
  sum 13.5 s.
- `git clean`:
  median 0.204 s,
  slowest 4.020 s,
  sum 11.6 s.
- `zfsSnapshot`:
  median 0.093 s,
  slowest 1.178 s,
  sum 2.8 s.
- `zfsClone`:
  median 0.047 s,
  slowest 0.983 s,
  sum 2.0 s.
- `zfsExchange`:
  median 0.031 s,
  slowest 2.193 s,
  sum 3.1 s.
- leave-out folders listed:
  median 44,364,
  least 39,025,
  most 44,378.
- leave-out walk:
  median 1.749 s,
  slowest 16.476 s,
  sum 53.7 s.

Successful `zfs` adds together since `07:59` local,
8 adds:

- whole:
  median 15.55 s,
  slowest 399.51 s.
- `zfsFinish`:
  median 4.250 s,
  slowest 9.862 s,
  sum 41.5 s.
- `zfsLeaveOuts`:
  median 2.059 s,
  slowest 16.227 s,
  sum 44.0 s.
- `git ls-files`:
  median 0.773 s,
  slowest 33.941 s,
  sum 45.0 s.
- `zfsCaptureFromSnapshot`:
  median 0.908 s,
  slowest 11.281 s,
  sum 23.6 s.
- `zfsProof`:
  median 0.884 s,
  slowest 10.371 s,
  sum 24.6 s.
- `zfsRestore`:
  median 0.575 s,
  slowest 26.205 s,
  sum 34.5 s.
- `git check-ignore`:
  median 0.294 s,
  slowest 18.466 s,
  sum 26.0 s.
- `zfsPreflight`:
  median 0.519 s,
  slowest 28.605 s,
  sum 33.8 s.
- `zfsMount`:
  median 0.270 s,
  slowest 10.082 s,
  sum 12.1 s.
- `git clean`:
  median 0.221 s,
  slowest 7.543 s,
  sum 10.2 s.
- `zfsSnapshot`:
  median 0.106 s,
  slowest 202.722 s,
  sum 203.6 s.
- `zfsClone`:
  median 0.165 s,
  slowest 1.751 s,
  sum 3.5 s.
- `zfsExchange`:
  median 0.366 s,
  slowest 33.554 s,
  sum 37.0 s.
- leave-out folders listed:
  median 41,697,
  least 39,026,
  most 44,379.
- leave-out walk:
  median 1.845 s,
  slowest 15.676 s,
  sum 34.3 s.

All adds since `10:49` local,
`15:49:00Z`:

- 12 adds:
  11 successful `zfs` adds and 1 successful `Git's checkout` add.
- 7 adds ran alone,
  median 22.4 s,
  longest 97.8 s.
- 5 adds ran together,
  median 286.0 s,
  longest 589.5 s.

Successful `zfs` adds since `10:49` local,
11 adds:

- whole:
  median 74.14 s,
  slowest 399.51 s.
- `zfsFinish`:
  median 5.825 s,
  slowest 17.662 s,
  sum 84.7 s.
- `zfsLeaveOuts`:
  median 10.233 s,
  slowest 17.344 s,
  sum 88.6 s.
- `git ls-files`:
  median 0.995 s,
  slowest 33.941 s,
  sum 80.0 s.
- `zfsCaptureFromSnapshot`:
  median 3.521 s,
  slowest 13.058 s,
  sum 58.1 s.
- `zfsProof`:
  median 4.673 s,
  slowest 10.371 s,
  sum 56.5 s.
- `zfsRestore`:
  median 1.317 s,
  slowest 26.205 s,
  sum 54.0 s.
- `git check-ignore`:
  median 2.328 s,
  slowest 18.466 s,
  sum 41.0 s.
- `zfsPreflight`:
  median 1.088 s,
  slowest 28.605 s,
  sum 45.3 s.
- `zfsMount`:
  median 0.382 s,
  slowest 10.084 s,
  sum 23.3 s.
- `git clean`:
  median 0.239 s,
  slowest 7.543 s,
  sum 19.3 s.
- `zfsSnapshot`:
  median 0.227 s,
  slowest 202.722 s,
  sum 205.7 s.
- `zfsClone`:
  median 0.157 s,
  slowest 1.751 s,
  sum 4.8 s.
- `zfsExchange`:
  median 0.123 s,
  slowest 33.554 s,
  sum 39.0 s.
- leave-out folders listed:
  median 39,027,
  least 39,025,
  most 39,030.
- leave-out walk:
  median 2.576 s,
  slowest 16.476 s,
  sum 75.8 s.

The 7 alone adds since `10:49` have whole median 22.43 s
and slowest 97.78 s.
The 4 together adds have whole median 180.05 s
and slowest 399.51 s.
The `zfsFinish` sums of those two groups are 59.2 s and 25.5 s.

## The slow adds named apart

These adds are not in the ranking of what the add itself makes long:

- The add started at `11:14:34` local (`16:14:34Z`) took 399.5 s.
- The add started at `11:16:58` local (`16:16:58Z`) took 286.0 s,
  and 202.7 s of it was `zfsSnapshot`.
  The pool was in two write rounds of 106 s and 151 s
  (`/home/user/temp/agent/resume-codex-session-01a295da-2026-12-22/keep/txg-now.txt`).
- The `Git's checkout` add recorded at `16:24:38Z` took 589.5 s.
- The `Git's checkout` add recorded at `15:33:50Z` took 144.3 s.

`zfsSnapshot` is left out of the ranking below because its long values belong to those pool rounds,
not to the work the add does itself.
Its total over the 23 successful `zfs` adds since `07:59` is 206.4 s,
and 202.7 s of that is the one add above.

## Ranking the steps by sum, without `zfsSnapshot`

Over the 23 successful `zfs` adds since `07:59` local:

- `zfsFinish`:
  113.8 s,
  median 4.151 s,
  slowest 17.662 s.
- `zfsLeaveOuts`:
  102.0 s,
  median 1.913 s,
  slowest 17.344 s.
- `git ls-files`:
  88.5 s,
  median 0.767 s,
  slowest 33.941 s.
- `zfsCaptureFromSnapshot`:
  68.5 s,
  median 0.919 s,
  slowest 13.058 s.
- `zfsProof`:
  66.5 s,
  median 0.879 s,
  slowest 10.371 s.
- `zfsRestore`:
  64.7 s,
  median 0.573 s,
  slowest 26.205 s.
- `zfsPreflight`:
  51.0 s,
  median 0.471 s,
  slowest 28.605 s.
- `git check-ignore`:
  46.5 s,
  median 0.264 s,
  slowest 18.466 s.
- `zfsExchange`:
  40.1 s,
  median 0.040 s,
  slowest 33.554 s.
- `zfsMount`:
  25.6 s,
  median 0.232 s,
  slowest 10.084 s.
- `git clean`:
  21.8 s,
  median 0.207 s,
  slowest 7.543 s.
- `zfsClone`:
  5.6 s,
  median 0.061 s,
  slowest 1.751 s.

Over the 11 successful `zfs` adds since `10:49` local:

- `zfsLeaveOuts`:
  88.6 s,
  median 10.233 s,
  slowest 17.344 s.
- `zfsFinish`:
  84.7 s,
  median 5.825 s,
  slowest 17.662 s.
- `git ls-files`:
  80.0 s,
  median 0.995 s,
  slowest 33.941 s.

The two largest sums there are close:
`zfsLeaveOuts` 88.6 s over 11 adds and `zfsFinish` 84.7 s over 11 adds.
Four of those 11 adds ran together,
the two named slow adds are among them,
and their `zfsLeaveOuts` sums are each 39.6 s in the together group.
The 7 alone adds since `10:49` put `zfsFinish` first at 59.2 s
and `zfsLeaveOuts` second at 49.0 s.
The median alone add waits 5.825 s in `zfsFinish`
and 2.231 s in `zfsLeaveOuts`.

## What takes the time in `zfsFinish`

`zfsFinish` is the repair of the new worktree.
Its steps inside the record are `relinkHandOver`,
`repairPnpm`,
`repairToolchain`,
and `repairCargo`.

Over the 24 successful `zfs` adds since `07:59` in the larger cutoff,
the relink records show:

- `relinkHandOver` was called 24 times,
  sum 36.5 s,
  median 2.019 s.
- `repairPnpm` ran 17 times,
  sum 45.3 s,
  median 1.119 s.
- `repairToolchain` ran 17 times,
  sum 30.7 s,
  median 0.895 s.
- `repairCargo` ran 24 times,
  sum 22.9 s,
  median 0.810 s.

The `relinkHandOver` value has two shapes:

- 6 adds had the service claim the record,
  every one in 79 ms or less.
- 17 adds waited and the service claimed nothing within the 2 s bound,
  then the add ran the two tools itself.
  The minimum timed-out wait is 1.703 s and the median is about 2.02 s.

One throwaway add on `2026-12-28T16:10:04Z` under strace for `execve`
took 97.78 s in all,
with `zfsFinish` 17.66 s,
`repairPnpm` 11.34 s,
and `repairToolchain` 4.20 s.
It listed 39,027 leave-out folders.
The successful `execve` calls in that trace were 529 in all.
Inside the repair:

- 1 `pnpm` shadow started 1 `pnpm install --offline --frozen-lockfile`.
- 1 `chromapm install --frozen-lockfile` ran.
- That `chromapm install` started 10 calls of `pnpm list --global --depth=0 --json`
  and 16 calls of the `bin` program with `list`.
- The Cargo repair started 256 `cargo` or `cargo-shadow` programs.

The two relink tools therefore each spend their time in their own programs,
and they write different state:
`pnpm` rewrites the worktree's `node_modules`,
while `chromapm` rewrites the launcher directory and its records.
Before this change the add ran them one after the other after the 2 s claim wait.

## The change built

Commit `ab583d2534a` makes two changes to the add's own relink:

- The claim wait after the wake is `RELINK_CLAIM_WAIT`,
  250 ms,
  not the 2 s greeting bound.
  The greeting bound is still what starts a cold service.
  The 250 ms is more than three times the slowest measured claim of 79 ms.
  A service that does not claim in 250 ms leaves the add to relink the worktree itself,
  as it already did when the 2 s bound ran out.
- When no service took the record,
  the add runs `pnpm` and `chromapm` side by side
  with `tokio::join!` instead of one after the other.
  Both still finish before the add returns,
  and the report still lists pnpm's finding before the toolchain's.

From the 24 adds since `07:59` in the larger cutoff,
the record model of these two changes removes 59.0 s of the 113.8 s of `zfsFinish`,
about 52%.
Since `10:49` it removes 43.5 s of 84.7 s,
about 51%.
The 6 adds where the service claimed are unchanged by the claim wait.
No file of the new worktree is moved behind the add,
and the leave-outs are untouched.

## The change not built: leaving the relink out of the add

A larger saving would leave the whole relink to the commit service after the add returns.
Its record-model saving over the same 24 adds is 112.2 s of 113.8 s of `zfsFinish`,
and 84.0 s of 84.7 s since `10:49`.
It is not built:
the worktree would return before `node_modules` or the toolchain launchers are relinked,
so the person's next command can meet links that still name the source checkout.
The owner decides whether a worktree may be handed over with that state and a notice
that names when the relink arrives.

## Controls shown red and green

Both controls were added in commit `0c338081338` and corrected in `d2b31642685`.

- `the_add_relinks_pnpm_and_the_toolchain_without_waiting_for_each_other`
  gives each fixture tool one second of sleep and bounds the repair below 1.7 s.
  Without the change it failed on the rented machine with 2.008 s.
  With the change the two-test run printed `Summary [1.026s] 2 tests run: 2 passed, 16186 skipped`.
- `a_service_that_reads_the_wake_and_never_claims_is_not_waited_for_the_whole_greeting_bound`
  asks for a claim with a one-second reach bound and expects the call to return within 0.5 s.
  Without the change it failed on the rented machine with 1.008 s.
  With the change it passed in the same two-test run.

The green run on commit `ab583d2534a` printed `FMT 0`,
`TESTS 0 after 108 s`,
and `end: green`.
The `compile` run on the same commit printed `FMT 0`,
`CLIPPY 0`,
and `end: green`.
The red and green test runs were on rented Beam machines of the same size;
the red run's summary line did not print because the tests failed,
so the side-by-side ratio is 2.008 s to the green two-test summary of 1.026 s,
at most 0.51.

## What these figures do not settle

- The adds that overlap others are also longer because a long add overlaps more adds.
- The records hold no computer load.
- The model saving is arithmetic on recorded step times,
  not a run of the changed wrapper against the changed timing log.
- The throwaway trace counted program starts,
  not opens,
  stats,
  or reads.
- The 10 `pnpm list --global` and 16 `bin list` starts inside `chromapm install`
  were seen but not yet removed.
- No ZFS guest suite was run in the time left.
