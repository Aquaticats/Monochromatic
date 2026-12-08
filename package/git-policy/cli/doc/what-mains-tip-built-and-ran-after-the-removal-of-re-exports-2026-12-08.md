# What `main`'s tip built and ran after the removal of re-exports

Unapproved and non-final:
the owner declares completion.
This page states what one round ran on a rented machine against `main`'s tip
after `c1d16c93bf` removed the re-exports outside index files,
and what it left open.

## The commits of `main` this page is about

`5507aa97e98c3ab50ab5cd098f90a978a69a3961`
(2026-12-08T08:32:37-05:00),
which the worktree was made at:
before the round's first run,
`git rev-parse HEAD` and `git rev-parse origin/main` both named it,
and the plain `git merge origin/main` the round runs answers `Already up to date`.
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

While the round ran,
`main` moved to `d48392112828dadfc8bc7a2023a64000a5b40831`
(2026-12-08T09:12:06-05:00),
which the round merged with plain `git merge origin/main` as `c8e4e90958`
(that merge,
`package/git-policy/cli` and its two test targets included,
changes 120 files with 5,529 lines added and 1,441 removed,
among them the ledger of unbounded test waits moved into `src/source_guard/test_waits_not_yet_bounded/`).
So this page holds two whole sets of the six runs,
the one of `main`'s tip at `5507aa97e9`
and the one of the merged tip at `c8e4e90958`,
and the check and the `source_guard` module again at the last tip the round holds.

## The six runs of `main`'s tip at `5507aa97e9`

Each run was made once on one rented machine of the round's prefix `iv-`,
and each of its logs holds `git rev-parse HEAD` as its first line
and the run's exit status as its last.
That first line is `5507aa97e9` in the logs of the check and of the clippy run,
and `0edda4396c` in the logs of the whole library target,
of the whole `source_guard` module and of the executable's test target:
`0edda4396c` is the round's first commit,
its parent is `5507aa97e9`,
and its diff against that parent is this page alone,
in its first draft,
so those three runs read `main`'s own sources with that draft beside them.
The machine's name is left out of this page:
the round's rule keeps a machine's label out of every file of its branch.

### `cargo check`, every target

Green,
exit 0.
The crate's own line,
`cargo check --locked --offline --all-targets`,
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

Green,
exit 0.
`cargo clippy --locked --offline --all-targets -- -D warnings`
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 34s``,
and the log holds no `warning:` or `error` line of this crate's own.
Its highest memory in use was 6,257 MiB,
and the call took 161 seconds.
Its log is the round's kept `clippy-every-target-warnings-denied-at-5507aa97e9.log`.

### The format check

Green,
exit 0,
and nothing printed but the task's own line,
`[//package/git-policy/cli:format:rust] $ cargo fmt --check`.
This is the run at the round's first commit,
`0edda4396c`;
the check is run again after the round's last commit and its last merge of `main`,
and the later run's exit status is the one this page reports in "The last format check" below.
Its log is the round's kept `format-check-at-0edda4396c.log`.

### The whole library target

Green,
exit 0:
`Summary [ 265.568s] 12587 tests run: 12587 passed (1 slow), 61 skipped`,
from `Starting 12587 tests across 1 binary (61 tests skipped)`.
The log holds 12,587 `PASS [` lines,
so every test the run started printed one.
No test failed and none was left unrun.
Its highest memory in use was 8,021 MiB,
and the call took 478 seconds.
Its log is the round's kept `whole-library-target-at-5507aa97e9.log`.

### The whole `source_guard` module

Green,
exit 0:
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

Red,
exit 100,
and every failure in it is one this brief names as `main`'s own:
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
repeated because the merge of `d483921128` changed 120 files of the crate
and a green run counts only where its call's log names the sources the round changed.
That call's own line holds 90 paths,
all of them among the files that merge changed.

### `cargo check`, every target

Green,
exit 0.
The crate's own line ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 44.46s``,
and the fuzz sidecar's ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 15.50s``.
No `error[` line stands in either.
Its highest memory in use was 6,799 MiB,
and the call took 125 seconds.
Its log is the round's kept `check-every-target-2-at-c8e4e90958.log`.

### Clippy, every target, warnings denied

Green,
exit 0.
`cargo clippy --locked --offline --all-targets -- -D warnings`
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 00s``,
and its output holds no `warning:` and no `error` line at all.
Its highest memory in use was 7,844 MiB,
and the call took 143 seconds.
Its log is the round's kept `clippy-every-target-warnings-denied-2-at-c8e4e90958.log`.

### The format check

Green,
exit 0,
and nothing printed but the task's own line.
Its log is the round's kept `format-check-2-at-c8e4e90958.log`.

### The whole library target

Green,
exit 0:
`Summary [ 267.037s] 12591 tests run: 12591 passed (1 slow), 61 skipped`.
Its highest memory in use was 9,267 MiB,
and the call took 438 seconds.
Its log is the round's kept `whole-library-target-2-at-c8e4e90958.log`.

### The whole `source_guard` module

Green,
exit 0:
`Summary [  23.482s] 293 tests run: 293 passed, 12359 skipped`,
one test more than the set above,
which is the unbounded-wait ledger's own control.
Its highest memory in use was 898 MiB,
and the call took 92 seconds.
Its log is the round's kept `source-guard-module-2-at-c8e4e90958.log`.

### The executable's test target

Red,
exit 100,
and every failure in it is one this brief names as `main`'s own:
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

Six controls failed,
and each is one the task names as `main`'s own red,
held by other rounds:
this round names it and leaves it.
No failure of either run is a control of this round's.

#### `fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository`

`main`'s own,
a member of `fault_trace`,
whose verdict is a `garbage` count over Git's own temporary pack files,
which its own listing names:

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

`main`'s own,
a member of `fault_trace`,
with the same verdict:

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

`main`'s own,
a member of `fault_trace`,
with the same verdict:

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

`main`'s own,
one of the three `service_pruned::content_removed_...` controls:

```text
thread 'service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref' (469511) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
assertion `left == right` failed:
  left: Some(0)
 right: Some(1)
```

#### `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`

`main`'s own,
one of the same three,
at the same assertion of `binary_service_pruned_tests.rs:277`,
with `left: Some(0)` against `right: Some(1)`:

```text
thread 'service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again' (469728) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
assertion `left == right` failed:
  left: Some(0)
 right: Some(1)
```

#### `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`

`main`'s own,
one of the same three,
at the same assertion of `binary_service_pruned_tests.rs:277`,
with `left: Some(0)` against `right: Some(1)`:

```text
thread 'service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again' (470393) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
assertion `left == right` failed:
  left: Some(0)
 right: Some(1)
```

### The executable's target at `c8e4e90958`

Six controls failed here too,
and all six are again `main`'s own:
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

They stop at the same assertion of `binary_service_pruned_tests.rs:277`.
There `left: Some(0)` stands against `right: Some(1)`,
and their `panicked at` lines name them:

```text
thread 'service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref' (955558) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
thread 'service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again' (955608) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
thread 'service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again' (956207) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
```

### Controls this brief names that passed here

Five controls the brief expected red passed in both runs,
and their `PASS` lines are in both logs.
The positions below are the first run's;
the second run's are `(69/1557)` in 0.941 seconds,
`(74/1557)` in 0.899 seconds,
`(387/1557)` in 3.617 seconds,
`(399/1557)` in 11.915 seconds
and `(1454/1557)` in 0.757 seconds,
in the order below.
The first run's are:
`budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs` at `(67/1557)` in 0.890 seconds,
`budget::a_warm_commit_stays_within_its_budget` at `(71/1557)` in 0.802 seconds,
`fault_limits::a_memory_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository`
at `(387/1557)` in 3.471 seconds,
`fault_limits::a_memory_limit_close_to_exhaustion_on_the_service_leaves_a_recoverable_repository`
at `(399/1557)` in 11.733 seconds,
and `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`
at `(1454/1557)` in 0.818 seconds.
A red a run does not meet is named as not met,
never as mended:
no line of this round changed any of them.

## Mends

None.
Nothing this round wrote ran falsely:
the check was green at the three tips it ran at,
which are `5507aa97e9`,
`c8e4e90958` and `ccce3828759`,
the clippy at the two it ran at,
which are `5507aa97e9` and `c8e4e90958`,
and the format check at every tip it ran at,
and every failure of both red runs is `main`'s own.
No test this round wanted to change was left red,
because no failure it met was outside the list its task names.

## The runs at the last tip this round holds, `ccce3828759`

`main` moved once more,
to `59ee32d372e203f58efd3a738f3366a45dec6d93`
(2026-12-08T09:43:23-05:00),
which the round merged with plain `git merge origin/main` as `ccce3828759`.
That merge changed no `.rs` file of the crate:
`git diff --name-only c8e4e90958 ccce3828759 -- 'package/git-policy/cli/*.rs' 'package/git-policy/cli/**/*.rs'`
prints nothing.
It added a 14-line entry to a data file the source guards read,
`layout-placement/the-group-of-each-target-folder.json`,
which stood at `5507aa97e9` and now names the target folder of the guards' own folder,
and six lines to `doc/planning/cli-git-source-layout-groups.json`.
So the whole-target runs of `c8e4e90958` still describe this tip's code,
and the two runs a data file can reach were made again:

- `cargo check`,
  every target:
  green,
  exit 0.
  The crate's own line ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 19.11s``
  and the sidecar's ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 0.15s``.
  The call's own line names what changed:
  `RENTED-MACHINE: sources changed since the last unpack: doc/planning/cli-git-source-layout-groups.json,package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`.
  Its highest memory in use was 3,985 MiB.
  Its log is the round's kept `check-every-target-3-at-ccce3828759.log`.
- The whole `source_guard` module:
  green,
  exit 0,
  `Summary [  23.687s] 293 tests run: 293 passed, 12359 skipped`.
  Its highest memory in use was 5,319 MiB.
  Its log is the round's kept `source-guard-module-3-at-ccce3828759.log`.

### The last format check

`mise run //package/git-policy/cli:format:rust -- --check` ran at `ccce3828759`,
printed nothing but its task line,
and exited 0.
The commits after it add this page and change no Rust file,
which is why the check's answer cannot differ,
and it did not:
the check ran again at `25acddc45b` and at `8822d7d4ae`,
the commit this page ends at,
and exited 0 both times,
in the round's kept `format-check-4-after-the-last-commit-at-25acddc45b.log`
and `format-check-5-after-the-last-commit-at-8822d7d4ae.log`.
Its log is the round's kept `format-check-3-at-ccce3828759.log`.

The clippy run of `c8e4e90958` is not repeated,
because Clippy reads the crate's Rust and that merge changed none of it,
and neither is either whole test target,
for the same reason.
A run the round made and then stopped stands in `check-and-source-guard-at-ccce3828759.log`:
it holds three lines,
the commit `ccce3828759`,
the line of the unit that started the call,
and the task line of the rented check,
and no output of the check,
which is why it is not one run of this page and the two above are.

### The whole `source_guard` module at `25acddc45b`

The module is run once more on the tip the round ends at,
on a machine it rents for that run alone:
green,
exit 0,
`Summary [  23.279s] 293 tests run: 293 passed, 12359 skipped`,
with 8,373 MiB in use at its highest.
Its log is the round's kept `source-guard-module-4-at-25acddc45b.log`.

### The machines

The round rented two machines,
one at a time,
each named with its prefix `iv-`,
and destroyed them at 2026-12-08T09:53:04-05:00 and 2026-12-08T10:04:22-05:00.
After each,
`mvm --backend ovh list --prefix iv-` printed its one line,
`no VM begins this round's prefix`.
Those lines are the round's private listings and are not committed:
the round's rule keeps a machine's label out of every file of its branch,
and the count of the machines the round destroyed stands in their place,
which is two.

## Files this round writes

- `package/git-policy/cli/doc/what-mains-tip-built-and-ran-after-the-removal-of-re-exports-2026-12-08.md`,
  this page.
  No other file of the branch is the round's own:
  every other file of a commit of this branch came from `main` through one of its two merges.

## What this round chose that its brief did not decide

- **Two whole sets of the six runs,
  and a third tip's check and `source_guard`.**
  `main` moved into the crate twice while the round ran
  (120 files of the crate at `d483921128`,
  and a data file the source guards read at `59ee32d372`),
  and a run counts only for the tree its call's log names.
  The way not taken is one set at `5507aa97e9` with the merges recorded and no run after them:
  it costs fewer of the machine's calls and would state the tip's test population from an older tree.
- **The format check on the workstation,
  not on the rented machine.**
  The brief lists it among the six runs and the package's rule also fixes it in the worktree,
  `mise run //package/git-policy/cli:format:rust -- --check`;
  the way not taken is that task on the machine,
  which buys nothing here because `cargo fmt --check` reads sources and writes no build,
  and which the machine's preparation does not promise a nightly `rustfmt` for.
- **The reds are named and left.**
  The way not taken is to run the six failing controls under a filter and report a green run of them,
  which would report a whole that is not one.
- **This page stands alone rather than as a section of an existing record.**
  Rounds add to the crate's records all day,
  and a page of its own merges without touching theirs.

## What was not run, and why

- **Nothing of this crate was compiled on the workstation.**
  The project's decision is that its check,
  clippy and tests run on a rented machine,
  and this round typed only the machine's tasks.
- **The controls the guide has a round run on this workstation:**
  the one ZFS control a rented machine cannot run and the two mount-namespace walk controls.
  They belong to a round that changes the crate's Rust,
  and this round writes no line of it:
  every `.rs` file this branch holds came from `main` through a merge.
- **No whole container gate,
  no release,
  no mutation campaign.**
  A round runs no whole container gate,
  and this round publishes nothing.
- **The executable target and the library target at `ccce3828759`.**
  Their runs at `c8e4e90958` are the same code,
  as the diff of that merge's `.rs` files shows.

## What this page does not state

It is one round's runs of three commits of `main`,
not a gate's result,
and it leaves open what the coordinating session does with the reds it names.
It states nothing about a tip newer than `ccce3828759`.
