# Where a ZFS worktree add spends its time

Codex started the two workstation measurements at 2026-12-14T01:34:46+00:00 and 2026-12-14T01:52:34+00:00.
These observations are open for owner review.

Checking and setting aside copies of other registered worktrees accounted for most of each add.
The dataset clone took about 10 ms in both runs.

## What the two development builds did

Both runs used `git worktree add --quiet --detach` on the same workstation.
The scope allowed 526% CPU and 9,200 MiB of memory.
Both executables still reported `0.6.1-alpha.100`.
The commit identifies the source used for each build.

- The sequential build at `1ec277b7a9` took 47.088 seconds.
  Checking and setting aside omitted entries took 39.358 seconds.
  Running `git checkout-index` took 3.250 seconds.
  Creating the snapshot took 325 ms,
  cloning took 11 ms,
  mounting took 106 ms and verifying the new mount took 479 ms.
- The concurrent build at `a6f29b9436` took 26.700 seconds.
  Checking and setting aside omitted entries took 20.021 seconds.
  Running `git checkout-index` took 3.006 seconds.
  Creating the snapshot took 312 ms,
  cloning took 10 ms,
  mounting took 108 ms and verifying the new mount took 444 ms.

The runs used different revisions and ran in that order.
Filesystem caches,
other activity and the set of files needing conversion could all change.
These records identify where time went on this checkout.
The two runs have no interleaved control to establish a typical speedup.

## Which checks run together

The wrapper estimates how many folders it can inspect using the host budget and the number of copies.
It considers up to eight at a time.
With one copy,
a small budget or no deferred cleanup,
it can use the sequential path.
Workers inspect directories.
The calling thread moves entries in the original order.

A checked directory stays open during the handoff.
The wrapper verifies that the directory being moved still has the identity it checked.
A test replaced an inspected folder before the move.
The first concurrent implementation accepted the replacement in one case.
Commit `2feb5e059e` closed that gap and the test now checks that the replacement keeps its Git pointer.
The identity check on a folder does not freeze writes to files below it.

## How to read an add record

Read the last matching entry in `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl`.
Check the time,
release,
`exitCode` and `notes.route` before comparing runs.
A declined route must leave the record to the route that handles the command.

- `totalMs` measures the foreground add.
  Sum the `ms` values in `steps` and add `otherMs`.
  The rounding differences were 0.014 ms and 0.013 ms in the two development runs.
- `work` and `quiet` describe activity that can overlap the steps.
  Adding them again counts some time twice.
- `notes.copiedWorktrees` and `notes.copyScanWorkers` in alpha.101 give the copy count and worker budget.
  A budget does not say how many workers the operating system actually scheduled together.
- Relinking,
  deferred removal and Cargo preparation can finish after Git returns.
  Check the completion records separately before removing the worktree.

## The installed release at 2026-12-14T02:17:41+00:00

The released alpha.101 client,
commit service and root handler matched the same verified x86-64 GNU executable.
One detached add of `8235ce9f56` produced exactly one record with exit code zero.
It counted 28 copied worktrees and chose groups of up to four.
There were 29 registrations before the test.

The foreground total was 27,319.116 ms.
Setting aside omitted entries accounted for 20,743.486 ms,
about 76% of that total.
Git spent 3,016.629 ms in `checkout-index`.
The snapshot took 325.809 ms,
the clone 9.620 ms,
the mount 107.870 ms and verification 448.098 ms.
The sum of steps and unassigned time came within 0.011 ms of the total.

The completed job records appeared in order for deferred removal,
relinking and Cargo preparation.
The last record changed about 74 seconds after the command returned.
All three recorded zero retries.
These are observations of one run on the workstation.
For a user waiting for the checkout to be ready,
the completion of those jobs can matter as well as the foreground time.

See [the matching mount and removal checks](../../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha101-on-the-workstation-at-2026-12-14t0220030000) for the LFS verification,
preserved snapshots and recovery record.
