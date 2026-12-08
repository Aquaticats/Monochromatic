# What `main`'s tip built and ran after the removal of re-exports

Unapproved and non-final:
the owner declares completion.
This page states what one round ran on a rented machine against `main`'s tip
after `c1d16c93bf` removed the re-exports outside index files,
and what it left open.

## The commits of `main` this page is about

`5507aa97e98c3ab50ab5cd098f90a978a69a3961`
(2026-12-08T08:32:37-05:00),
which the round fetched and merged with plain `git merge origin/main` before its first run;
the merge answered `Already up to date`, because the worktree was made at that commit.
The tip holds:

- `c1d16c93bf`
  (2026-12-08T07:24:25-05:00),
  which removed the re-exports outside index files;
- `a2b433cd14`
  (2026-12-08T08:24:44-05:00),
  the merge of the round whose two-file loop between the slot identity's publication and its one winner is gone;
- `486d75fa38`
  (2026-12-08T08:30:59-05:00),
  the merge of the round whose two-file loop between the landing location and the repository read adapter is gone.

While the round ran, `main` moved to
`d48392112828dadfc8bc7a2023a64000a5b40831`
(2026-12-08T09:12:06-05:00),
which the round merged with plain `git merge origin/main` as `c8e4e90958`
(its tree, `package/git-policy/cli` and its two test targets included,
changes 121 files with 5,765 lines added and 1,441 removed,
among them the ledger of unbounded test waits moved into `src/source_guard/test_waits_not_yet_bounded/`).
So this page holds two sets of runs:
the six of `main`'s tip at `5507aa97e9`, and the same six of the merged tip at `c8e4e90958`.

## The six runs of `main`'s tip at `5507aa97e9`

Each run was made once on one rented machine of the round's prefix `iv-`,
and each of its logs holds `git rev-parse HEAD` as its first line
and the run's exit status as its last.
The machine's name is left out of this page:
the round's rule keeps a machine's label out of every file of its branch.

### `cargo check`, every target

Green, exit 0.
The crate's own line, `cargo check --locked --offline --all-targets`,
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 54s``,
and the fuzz sidecar's line beside it
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 50.85s``.
No `error[` line and no crate warning stands in either line's output.
The call printed
`RENTED-MACHINE: sources changed since the last unpack: every file, because this machine holds no tree from an earlier call`,
which is what a machine's first call prints,
and its highest memory in use was 6,143 MiB.
The whole call took 387 seconds,
of which the machine's own creation and preparation is the first part.
Its log is the round's kept `check-every-target-at-5507aa97e9.log`.

### Clippy, every target, warnings denied

Green, exit 0.
`cargo clippy --locked --offline --all-targets -- -D warnings`
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 34s``,
and the log holds no `warning:` or `error` line of this crate's own.
Its highest memory in use was 6,257 MiB,
and the call took 161 seconds.
Its log is the round's kept `clippy-every-target-warnings-denied-at-5507aa97e9.log`.

### The format check

Green, exit 0, and nothing printed but the task's own line,
`[//package/git-policy/cli:format:rust] $ cargo fmt --check`.
This is the run at the round's first commit, `0edda4396c`;
the check is run again after the round's last commit and its last merge of `main`,
and the later run's exit status is the one this page reports in "The last format check" below.
Its log is the round's kept `format-check-at-0edda4396c.log`.

### The whole library target

Green, exit 0:
`Summary [ 265.568s] 12587 tests run: 12587 passed (1 slow), 61 skipped`,
from `Starting 12587 tests across 1 binary (61 tests skipped)`.
The log holds 12,587 `PASS [` lines,
so every test the run started printed one.
No test failed and none was left unrun.
Its highest memory in use was 8,021 MiB,
and the call took 478 seconds.
Its log is the round's kept `whole-library-target-at-5507aa97e9.log`.

### The whole `source_guard` module

Green, exit 0:
`Summary [  23.668s] 292 tests run: 292 passed, 12356 skipped`,
from `Starting 292 tests across 1 binary (12356 tests skipped)`.
The log holds 292 `PASS [` lines,
so every test the module started printed one.
The re-export guard the removal of re-exports left behind is among them:
`source_guard::no_file_outside_an_index_re_exports_a_name_tests::no_file_outside_an_index_re_exports_a_name_by_name`
is `PASS` at `(266/292)` in 9.801 seconds,
with the seven controls of its own scope before it.
Its highest memory in use was 896 MiB,
and the call took 94 seconds.
Its log is the round's kept `source-guard-module-at-5507aa97e9.log`.

### The executable's test target

Red, exit 100, and every failure in it is one this brief names as `main`'s own:
`Summary [ 322.390s] 1557 tests run: 1551 passed (4 slow), 6 failed, 4 skipped`,
from `Starting 1557 tests across 1 binary (4 tests skipped)`.
The six are named in "The executable's target at `5507aa97e9`" below,
and "Controls this brief names that passed here" records the ones the brief expected red
that passed in this run.
Its highest memory in use was 4,851 MiB,
and the call took 468 seconds.
Its log is the round's kept `whole-executable-target-at-5507aa97e9.log`.

## The six runs of the merged tip at `c8e4e90958`

Every run here is the same run as in the set above,
repeated because the merge of `d483921128` changed 121 files of the crate
and a green run counts only where its call's log names the sources the round changed.
That call's own line holds 121 paths.

### `cargo check`, every target

Green, exit 0.
The crate's own line ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 44.46s``,
and the fuzz sidecar's ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 15.50s``.
No `error[` line stands in either.
Its highest memory in use was 6,799 MiB,
and the call took 125 seconds.
Its log is the round's kept `check-every-target-2-at-c8e4e90958.log`.

### Clippy, every target, warnings denied

Green, exit 0.
`cargo clippy --locked --offline --all-targets -- -D warnings`
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 00s``,
and its output holds no `warning:` and no `error` line at all.
Its highest memory in use was 7,844 MiB,
and the call took 143 seconds.
Its log is the round's kept `clippy-every-target-warnings-denied-2-at-c8e4e90958.log`.

### The format check

Green, exit 0, and nothing printed but the task's own line.
Its log is the round's kept `format-check-2-at-c8e4e90958.log`.

### The whole library target

Green, exit 0:
`Summary [ 267.037s] 12591 tests run: 12591 passed (1 slow), 61 skipped`.
Its highest memory in use was 9,267 MiB,
and the call took 438 seconds.
Its log is the round's kept `whole-library-target-2-at-c8e4e90958.log`.

### The whole `source_guard` module

Green, exit 0:
`Summary [  23.482s] 293 tests run: 293 passed, 12359 skipped`,
one test more than the set above, which is the unbounded-wait ledger's own control.
Its highest memory in use was 898 MiB,
and the call took 92 seconds.
Its log is the round's kept `source-guard-module-2-at-c8e4e90958.log`.

### The executable's test target

Red, exit 100, and every failure in it is one this brief names as `main`'s own:
`Summary [ 328.022s] 1557 tests run: 1551 passed (4 slow), 6 failed, 4 skipped`,
from `Starting 1557 tests across 1 binary (4 tests skipped)`.
The six are named in "The executable's target at `c8e4e90958`" below.
Its highest memory in use was 4,796 MiB,
and the call took 480 seconds.
Its log is the round's kept `whole-executable-target-2-at-c8e4e90958.log`.

## Every failing test, and whose it is

### The library target

None.
All 12,587 tests it started passed at `5507aa97e9`,
and all 12,591 at `c8e4e90958`,
as did all 292 the `source_guard` module started at `5507aa97e9`
and all 293 at `c8e4e90958`.

### The executable's target at `5507aa97e9`

Six controls failed, and each is one the task names as `main`'s own red,
held by other rounds:
this round names it and leaves it.
No failure of either run is a control of this round's.

#### `fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository`

`main`'s own, a member of `fault_trace`, whose verdict is a `garbage` count over Git's own
temporary pack files, which its own listing names:

```text
1 of 12 kills left the repository unrecovered (rename count 12):
service-kill-rename-1: count: 8
size: 32
in-pack: 8
packs: 3
size-pack: 3
prune-packable: 6
garbage: 3
size-garbage: 1
pack directory: [".tmp-325562-pack-e960f65b04041659c94d399f50160340602164f6.idx", ...]
```

#### `fault_trace::a_service_killed_at_each_unlink_leaves_a_recoverable_repository`

`main`'s own, a member of `fault_trace`, with the same verdict:

```text
1 of 12 kills left the repository unrecovered (unlink count 15):
service-kill-unlink-3: count: 8
size: 32
in-pack: 8
packs: 3
size-pack: 3
prune-packable: 6
garbage: 4
size-garbage: 1
```

#### `fault_trace::lock_without_links::a_service_killed_at_each_step_of_taking_the_lock_without_links_leaves_a_recoverable_repository`

`main`'s own, a member of `fault_trace`, with the same verdict:

```text
1 of 10 kill points left the repository unrecovered:
lockless-kill-after-ref: count: 8
size: 32
in-pack: 2
packs: 2
size-pack: 2
prune-packable: 2
garbage: 2
size-garbage: 1
pack directory: [".tmp-364152-pack-d815ec8a99279fea348635e325b26ac3eabccdb3.idx", ...]
```

#### `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`

`main`'s own, one of the three `service_pruned::content_removed_...` controls:

```text
thread 'service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref' (469511) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
assertion `left == right` failed:
  left: Some(0)
 right: Some(1)
```

#### `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`

`main`'s own, one of the same three, at the same assertion of `binary_service_pruned_tests.rs:277`,
with `left: Some(0)` against `right: Some(1)`:

```text
thread 'service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again' (469728) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
assertion `left == right` failed:
  left: Some(0)
 right: Some(1)
```

#### `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`

`main`'s own, one of the same three, at the same assertion of `binary_service_pruned_tests.rs:277`,
with `left: Some(0)` against `right: Some(1)`:

```text
thread 'service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again' (470393) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
assertion `left == right` failed:
  left: Some(0)
 right: Some(1)
```

### The executable's target at `c8e4e90958`

Six controls failed here too, and all six are again `main`'s own:
the three `service_pruned::content_removed_...` controls at the same assertion,
and three members of `fault_trace`,
two of which the earlier run did not meet.
Which members of `fault_trace` fail differs run to run,
which is the same shape the round of the re-export removal recorded of them.

#### `fault_trace::a_service_killed_at_each_openat_leaves_a_recoverable_repository`

```text
1 of 12 kills left the repository unrecovered (openat count 203):
service-kill-openat-111: count: 8
size: 32
in-pack: 2
packs: 2
size-pack: 2
prune-packable: 2
garbage: 2
size-garbage: 1
```

#### `fault_trace::a_service_killed_at_each_renameat2_leaves_a_recoverable_repository`

```text
1 of 5 kills left the repository unrecovered (renameat2 count 5):
service-kill-renameat2-4: count: 8
size: 32
in-pack: 2
packs: 2
size-pack: 2
prune-packable: 2
garbage: 2
size-garbage: 1
```

#### `fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository`

```text
1 of 12 kills left the repository unrecovered (rename count 12):
service-kill-rename-6: count: 8
size: 32
in-pack: 2
packs: 2
size-pack: 2
prune-packable: 2
garbage: 3
size-garbage: 1
pack directory: [".tmp-813681-pack-ccf72aeaec8f627a12268b6abc1ef4dfca9ca071.idx", ...]
```

#### The three `service_pruned::content_removed_...` controls

They stop at the same assertion of `binary_service_pruned_tests.rs:277`
with `left: Some(0)` against `right: Some(1)`,
and their `panicked at` lines name them:

```text
thread 'service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref' (955558) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
thread 'service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again' (955608) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
thread 'service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again' (956207) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
```

### Controls this brief names that passed here

Five controls the brief expected red passed in both runs,
and their `PASS` lines are in both logs.
The positions below are the first run's; the second run's are `(69/1557)` in 0.941 seconds,
`(74/1557)` in 0.899 seconds, `(387/1557)` in 3.617 seconds, `(399/1557)` in 11.915 seconds
and `(1454/1557)` in 0.757 seconds, in the order below.
The first run's are:
`budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs`
at `(67/1557)` in 0.890 seconds,
`budget::a_warm_commit_stays_within_its_budget` at `(71/1557)` in 0.802 seconds,
`fault_limits::a_memory_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository`
at `(387/1557)` in 3.471 seconds,
`fault_limits::a_memory_limit_close_to_exhaustion_on_the_service_leaves_a_recoverable_repository`
at `(399/1557)` in 11.733 seconds,
and `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`
at `(1454/1557)` in 0.818 seconds.
A red a run does not meet is named as not met,
never as mended: no line of this round changed any of them.

## Mends

None.
Nothing this round wrote ran falsely:
the check, the clippy and the format check were green at both tips,
and every failure of both red runs is `main`'s own.
No test this round wanted to change was left red,
because no failure it met was outside the list its task names.

## What this page does not state

It is one round's run of one commit,
not a gate's result,
and it leaves open what the coordinating session does with a failure it names.
