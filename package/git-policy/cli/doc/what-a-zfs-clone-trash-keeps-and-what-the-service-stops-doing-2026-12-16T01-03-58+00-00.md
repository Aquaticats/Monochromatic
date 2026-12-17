# What a ZFS clone's trash keeps and what the service stops doing

Measured on 2026-12-16 in a disposable OVH `c3-16-flex` guest with kernel 6.8.0-136-generic and OpenZFS 2.4.4.
The before executable was built from commit 7626767621 and the after executable from commit 80068fcd7d.
Both report release 0.6.1-alpha.107.

## The fixture at 2026-12-16T01:02:10+00:00

The guest held a 4 GiB file-backed encrypted pool (aes-256-gcm,
recordsize 32K,
compression zstd-3) whose checkout dataset mounted `/home/zfs-measure-fixture/monochromatic-git-checkout`.
A snapshot named `@clean` held ten ignored directories `.claude/worktrees/w0` to `.claude/worktrees/w9`,
each with 50 folders of 100 empty files,
which is 50,000 files per clone.
The repository ignored `.claude/`.
The root-owned identity store held the `.parent` record for `.claude/worktrees`,
and the readiness record named the pool and checkout.

Each measurement took the same starting snapshot,
started ten
`/root/zfs-measure/bin/git worktree add --quiet --detach .claude/worktrees/aN` commands at once from the main
checkout with a clean home and runtime directory,
and mounted each clone when its durable mount intent appeared.
The wrapper's link named the before or after executable.
Every add in both executables exited zero and recorded `notes.route` as `zfs`,
so all forty adds in these two pairs used the clone route.
After the service drained its trash work items the next measurement destroyed the ten clones and rolled the checkout
back to `@clean`.

The measurements alternated between the two executables after,
before,
after,
before.

## Before at 2026-12-16T01:02:42+00:00 and 2026-12-16T01:03:48+00:00

The ten adds returned after 0.664 to 0.907 seconds in the first measurement and 0.588 to 0.940 seconds in the second.
At the return of the last add,
9 and then 8 trash work items were still pending and none was done.
The commit service finished all ten trash work items 9.121 and 9.115 seconds after the adds returned.
By then the service process had used 24.92 and 24.64 seconds of CPU time (2492 and 2464 ticks at `CLK_TCK` 100) and
read 25,856,000 and 23,398,912 bytes from disk (`/proc/<pid>/io`).
Each of the ten clones ended with no `.claude/cli-git-trash` left,
because `delete_trash` had emptied every entry and settled the trash directory.

The service's queued trash records accounted for 50,000 empty files per clone,
or 500,000 across the ten clones.

## After at 2026-12-16T01:02:10+00:00 and 2026-12-16T01:03:15+00:00

The ten adds returned after 0.567 to 0.885 seconds in the first measurement and 0.689 to 0.865 seconds in the second.
When the adds returned,
pending was 0,
claimed was 0,
and 10 trash work items were done and 0 failed in both measurements.
The service process had used 0.11 seconds of CPU time in both measurements (11 ticks at `CLK_TCK` 100) and read
202,240 and 204,800 bytes from disk.
Each clone kept one trash with 50,001 files:
the 50,000 payload files and the trash's own `.manifest`.
The copied Git administration the exchange had moved into the trash was gone.

The kept trash's files are the clone's share of the source snapshot blocks,
and the work that would have unlinked them was not done.

## The add's steps at 2026-12-16T01:02:10+00:00 through 2026-12-16T01:03:49+00:00

Each executable produced twenty add-timing records,
ten in each of its two measurements.
The numbers below are the median and the smallest to largest range of each step in milliseconds across those twenty
records;
`totalMs` is the foreground add total.

- `totalMs`:
  before median 858.167 ms (565.503 to 920.736);
  after median 812.037 ms (547.015 to 866.872).
- `git ls-files`:
  before median 11.829 ms (7.035 to 30.013);
  after median 10.227 ms (7.793 to 15.042).
- `git check-ignore`:
  before median 1.771 ms (0.604 to 4.984);
  after median 1.902 ms (0.668 to 9.720).
- `zfsPreflight`:
  before median 148.225 ms (111.562 to 217.608);
  after median 136.899 ms (108.453 to 212.929).
- `zfsRegistration`:
  before median 14.386 ms (7.905 to 20.302);
  after median 13.956 ms (8.830 to 22.023).
- `zfsSnapshot`:
  before median 61.804 ms (21.725 to 143.189);
  after median 68.365 ms (21.390 to 184.544).
- `zfsClone`:
  before median 29.354 ms (20.712 to 44.653);
  after median 31.555 ms (18.387 to 43.341).
- `zfsMount`:
  before median 210.903 ms (62.159 to 394.970);
  after median 178.693 ms (65.694 to 383.323).
- `zfsReadCapture`:
  before median 0.085 ms (0.076 to 0.117);
  after median 0.098 ms (0.078 to 0.623).
- `zfsProof`:
  before median 0.119 ms (0.106 to 0.562);
  after median 0.122 ms (0.110 to 3.331).
- `zfsLeaveOuts`:
  before median 141.439 ms (86.176 to 194.576);
  after median 136.218 ms (105.483 to 193.135).
- `zfsPrivateIndex`:
  before median 0.017 ms (0.009 to 0.249);
  after median 0.010 ms (0.009 to 0.023).
- `git clean`:
  before median 2.222 ms (1.582 to 5.037);
  after median 1.862 ms (1.506 to 5.243).
- `git diff-index`:
  before median 3.135 ms (1.827 to 20.088);
  after median 2.568 ms (1.729 to 19.132).
- `git diff-files`:
  before median 2.042 ms (1.524 to 5.868);
  after median 1.757 ms (1.572 to 5.504).
- `zfsRestore`:
  before median 3.205 ms (1.888 to 7.915);
  after median 2.319 ms (1.906 to 5.286).
- `git check-attr`:
  before median 2.090 ms (1.618 to 8.018);
  after median 2.026 ms (1.681 to 19.626).
- `git ls-tree`:
  before median 2.141 ms (1.584 to 7.089);
  after median 2.330 ms (1.607 to 16.432).
- `zfsConversions`:
  before median 0.056 ms (0.044 to 0.183);
  after median 0.050 ms (0.044 to 0.067).
- `zfsCheckWrites`:
  before median 0.068 ms (0.054 to 0.666);
  after median 0.062 ms (0.055 to 0.076).
- `zfsExchange`:
  before median 99.260 ms (21.505 to 188.666);
  after median 90.941 ms (25.084 to 143.809).
- `zfsFill`:
  before median 30.200 ms (11.549 to 53.593);
  after median 22.369 ms (14.251 to 42.578).
- `handOverTrash`:
  before median 0.893 ms (0.391 to 31.639);
  after median 0.777 ms (0.420 to 31.821).
- `zfsFinish`:
  before median 5.508 ms (1.378 to 14.721);
  after median 6.008 ms (2.420 to 10.620).

The foreground add totals overlap between the two executables and these two measurements do not separate their spread
from the change,
so the foreground milliseconds are context for the service result,
not a speed improvement claim.
The service work differs by the work item's targets:
before,
`removal_targets` named every set-aside entry and the service unlinked them,
while after it names only the copied Git administration and the counted inherited entries,
and `delete_trash` returns without settling a kept trash.

## What the records and the tests establish

- A ZFS clone's trash is marked kept and records its copied Git administration apart from its set-aside entries.
- The commit service takes away the copied Git administration and any inherited old trash entries,
  and leaves the clone's set-aside entries,
  trash directory and manifest until the worktree is removed.
- A btrfs snapshot's or copied worktree's trash keeps the old manifest and is still emptied wholly.
- Removing a worktree takes a kept trash with it,
  whether the service ran or not;
  controls are in `src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash_safety_tests.rs`.
- A later command's scan is silent about a kept trash once its copied Git administration and inherited entries are
  gone;
  a kept trash with either still standing is recorded with the service's work named.
- An old manifest without the kept,
  copied,
  or inherited markers decodes with all three absent,
  and a resume of an old add before its swap migrates the copied administration entry apart from the set-aside entries.

The package's `SPEC.md` and `README.md` state the same behavior for users and for future changes.
