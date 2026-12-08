# The two-file loop between the push lock clearing and the bounded push, and how it was cut

Unapproved and non-final.
This page records one of the twelve loops between files that `mise run //package/git-policy/cli:split:loops` printed on `main`,
what the command printed before the cut and after it,
and why the change is the one it is rather than the use the round's brief named.
The owner declares completion.

The loop is the tenth of the twelve,
of two files and two uses,
and the command's own page is [the-loops-between-files-folders-and-groups-read-by-the-command-2026-12-07.md](the-loops-between-files-folders-and-groups-read-by-the-command-2026-12-07.md).

The two files stood under `src/native/` when this round cut the loop,
and they stand one level up now:
`src/lock/push_lock_clearing.rs` and `src/push/bounded_push.rs`.
The command that takes that level out of the crate's sources merged as `9741d0e94d` on 2026-12-08.
Every path this page spells with the level is the path that file had before that merge:
the loop it records,
the two edges and the ledger row it names were all read on that tree.
The loop itself is unchanged by the move,
because the reading is of files and no file changed the folder it is in.

## What the command printed at the base

The base is `main`'s tip `6e6aee414c`:

- 4,569 source files read,
  of which 2,572 are files the build compiles and 1,997 are reached only through a test-gated declaration;
- 29,882 paths written by those files,
  and 24,727 uses followed to the file that defines the item;
- 12 loops between files,
  holding 103 of the 2,572 release files;
- one loop between target folders,
  holding 110 of the 126 folders,
  and one between groups,
  of 34 of the 40;
- 121 pairs of target folders that use each other,
  79 ended by a change of code and 42 by a placement row.

This loop is the smallest shape the command prints:
two files and two uses,
and the round's brief computed it as the loop with the fewest uses whose removal leaves no loop.

## The two edges

The command follows each use from the file that writes the name to the file that defines it,
so a loop of two files is one use in each direction.
Both are read out of the `--json` file the command writes:

- `native/lock/push_lock_clearing.rs` to `native/push/bounded_push.rs`:
  `crate::push::bounded_push::run_bounded_push_once_naming`,
  written once,
  at line 87 of the base file;
- `native/push/bounded_push.rs` to `native/lock/push_lock_clearing.rs`:
  `crate::lock::push_lock_clearing::run_clearing_locks_naming`,
  written once,
  at line 243 of the base file,
  inside `run_bounded_push_naming`.

The paths are written as the tree had them when the loop was cut.
Read on the merged tree they are `src/lock/push_lock_clearing.rs` and `src/push/bounded_push.rs`,
and the uses are the same two uses.

What the four names are,
and where they stand at the base:

- `run_bounded_push_once_naming` runs one push to its end or its deadline and keeps its output,
  entering the runtime for `run_bounded_push_awaiting_naming`,
  which is defined in the file that defines it.
  It has exactly one caller:
  `run_clearing_locks_naming`.
- `run_clearing_locks_naming` clears the reference locks of the command's repository that are proven stale,
  then runs that one push,
  and adds the clearing's notice to a failed attempt's output.
  It has two callers:
  `run_clearing_locks`,
  in its own file,
  and `run_bounded_push_naming`,
  in the push file.
- `run_bounded_push_naming` adds the judge of a stale reference lock to the clearing's arguments,
  and the server a stop names when the caller knows it.
  It has one caller in the release,
  `lfs/lfs_upload.rs`.
- `run_bounded_push`,
  which calls `run_bounded_push_naming`,
  has two callers in the release:
  `lfs/lfs_bounded_push.rs` and `push/auto_push_reconcile_basics_and_limits.rs`,
  the second under `cfg(test)`.

The clearing must run the push:
that is what the file does.
So the direction `push_lock_clearing` to `bounded_push` cannot go,
and the one that has to go is the other.

## The cut the brief named, and what the command said of it

The brief named the use of `run_bounded_push_once_naming` as the cut.
The round applied exactly that change on a copy of the base tree,
with the function moved into `lock/push_lock_clearing.rs` and `push/bounded_push.rs` importing it,
and ran the command again:

- the loop still prints,
  and it holds three uses rather than two:
  `push_lock_clearing` to `bounded_push` for `run_bounded_push_awaiting_naming`,
  `bounded_push` to `push_lock_clearing` for `run_clearing_locks_naming`,
  and `bounded_push` to `push_lock_clearing` for `run_bounded_push_once_naming`.

The reason is in the two directions above:
moving the synchronous face takes the clearing's own call of the push with it,
because that face is a bridge onto an awaited run that stays in the push file,
so the moved function names the push file itself once it runs from the clearing file.

The exact search that named that use counts uses in a graph,
and in that graph removing either of the two uses ends the loop.
Only one of the two can hold in code,
and it is the one the round cut.

## The change made

`run_bounded_push` and `run_bounded_push_naming` moved from `push/bounded_push.rs` to `lock/push_lock_clearing.rs`,
unchanged in body,
signature and docs:

- the file that clears a stale reference lock before a push runs now holds the two faces a caller starts that push with,
  and the judge it adds is its own import rather than a fully qualified path;
- the bounded run keeps `run_bounded_push_once`,
  `run_bounded_push_once_naming` and the awaited faces,
  and names nothing of the clearing file any more.

After the move the two files hold one direction only:
the clearing names the run.
The three release callers,
and the four test modules that named the two faces,
import them from the lock file.

Nothing else changed:
no value is passed in where it was not,
no file is split,
and no name is published or unpublished.
The two names change the module that publishes them,
so their two lines in `src/source_guard/items_nameable_from_outside_release.txt`,
which stood at `src/native/source_guard/items_nameable_from_outside_release.txt` until 2026-12-08,
move in the commit after the move,
and the control of that list is red by name between the two.

## The ways not taken, and what each costs

- **A closure passed in by the caller:**
  the clearing would take the push runner as a parameter.
  No name changes module and no ledger line moves,
  but the published `run_clearing_locks*` signatures gain a parameter the caller must supply,
  and a function pointer stands where a plain call says the same thing.
  It costs a harder API for a file-loop rule,
  and a published-signature change where this round makes none.
- **Deleting `run_bounded_push_naming`:**
  its caller would call `run_clearing_locks_naming` with `Judge::here()` itself.
  One published name is removed rather than moved,
  so the published surface shrinks,
  and the judge's construction leaks to the upload.
- **Moving the resting half instead:**
  `run_clearing_locks` and `run_clearing_locks_naming` into the push file,
  deleting `push_lock_clearing.rs`.
  That deletes a file,
  its placement row and its test module's home,
  and merges two files' jobs to satisfy a rule about files.
- **The brief's own cut.**
  Measured above:
  it leaves the loop.

## What the command printed after the change

Run against `main`'s tip just before this branch's last merge,
`de32eb42ac`,
and against this branch after that merge,
`4b710e7531`,
so the only difference between the two trees is this change:

- 12 loops between files on `main`,
  holding 103 of the 2,574 release files,
  and 11 on this branch,
  holding 101;
- the one that left is this loop,
  and no loop between files joined:
  the eleven that stand are `main`'s twelve but this one;
- the loop between target folders and the loop between groups are the same two loops on both trees,
  with the same members;
- 121 pairs of target folders use each other on both trees,
  so no pair joined and none left;
  77 are ended by a change of code on this branch against 79 on `main`,
  and 44 by a placement row against 42.

Run again after this branch's last merge of `main` at `2b4dc27241`,
which brought a round's placement rows and no Rust file,
the same comparison reads:
12 loops between files on `main` and 11 here,
105 pairs of folders on both trees,
and 75 ended by code here against 77 on `main`,
with 30 by a row against 28.
The rows that round moved take sixteen folder pairs out of the mutual set on both trees,
and this change still moves the same two pairs from `CODE` to `ROW`.

Two pairs moved from `CODE` to `ROW`:
`cli/pushing_what_the_commit_service_saved` with `cli/running_git_push_until_it_ends_or_stalls`,
and `cli/running_git_push_until_it_ends_or_stalls` with `starting-and-watching-programs/watching_a_started_program_until_it_stops_making_progress`.
The other two pairs whose file loop this was keep reading `CODE`,
because another loop between files stands between their folders:
the loop of 47 files,
and the loop of four.

The command still exits 1,
because eleven loops between files,
one between folders and one between groups stand,
and none of them holds a file this round touched.

## The runs that prove it

Every build,
clippy run and test of this page ran on a rented machine of the `c3-16-flex` size,
which this round made,
used and destroyed;
nothing of this crate was compiled or tested on the workstation.
The runs below are at this branch's tip after its last merge of `main`,
which brought `de32eb42ac`,
and the control run is on `main`'s tip itself,
in a worktree of its own.

- `native:rented:check`:
  the crate and the fuzz sidecar beside it compile,
  and the call ends 0.
- `native:rented:clippy` with `-D warnings` ends 0.
- the whole library target,
  `native:rented:test` with `--no-fail-fast` and no filter,
  reads `Summary [ 270.384s] 12585 tests run: 12585 passed (1 slow), 61 skipped`,
  and ends 0.
- the whole executable target,
  `native:rented:test:binary` with `--no-fail-fast` and no filter,
  reads `Summary [ 329.715s] 1557 tests run: 1552 passed (4 slow), 5 failed, 4 skipped`,
  and ends 100 because of the five controls the section below names.
- the three folders this change touches,
  by the top folder of each file changed,
  `lock::`,
  `push::` and `lfs::` together:
  1,236 tests run,
  all passed.
- the whole `source_guard` module by its module path:
  290 tests run,
  all passed,
  and the published-names control is one of them.

The same whole executable target on `main`'s tip,
in a worktree made at `de32eb42ac` and on a machine of its own,
failed the same count:
`Summary [ 328.710s] 1557 tests run: 1552 passed (5 slow), 5 failed, 4 skipped`.

## The red controls, and which of them stand on `main`

Five controls of the executable's target fail in a whole run here,
and four whole runs say what each one is:

- `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again` and `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again` fail in every one of the four:
  `main`'s whole run,
  and this branch's three.
- The `fault_trace` sweep fails two of its members in each whole run,
  and which two differ:
  on `main`'s tip `a_service_killed_at_each_pwrite64_leaves_a_recoverable_repository` with `a_service_killed_at_each_rename_leaves_a_recoverable_repository`;
  on this branch's first whole run `pwrite64` with `a_service_killed_at_each_unlink_leaves_a_recoverable_repository`;
  on its second `a_service_killed_at_each_openat_leaves_a_recoverable_repository` with `rename`;
  and on its third `openat` with `unlink`.
  This round changes no file the sweep reads.
  The family runs twice more with itself as the only filter on `main`'s tip at `f01451a054`.
  One of those two runs failed one of its 60 tests:
  `a_service_killed_at_each_mkdir_leaves_a_recoverable_repository`.
  The other passed all 60.
  This branch's own run of that filter failed four of the 60:
  `openat`,
  `unlink`,
  `unlinkat` and `renameat2`.
  So every member that fails here fails on `main`'s tip in some run too,
  and which member it is changes from run to run on both trees.
- `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes` failed on `main`'s whole run and passed in all three of this branch's.

No control failed in the whole library target,
in the `source_guard` module,
or in the three folders this round changed.

## What this does not prove

- The command's reading is a reading of source text:
  it counts a name's uses through the file that defines it,
  and builds nothing.
  That the change compiles and that the tests pass is the rented machine's answer,
  not this reading's.
- The `fault_trace` family rotates its failures between runs,
  as the section above measures.
  A run of this size names two of its members,
  and this page has not run it often enough to say how often any one member fails.
- One rented machine of one size and one distribution answered every run here,
  with a fresh `btrfs` fixture root and no ZFS pool,
  so the ZFS controls of the executable's target state their own `ZFS CONTROL NOT RUN` line and pass.
- Nothing was built or run on macOS or Windows,
  and no release was made.
