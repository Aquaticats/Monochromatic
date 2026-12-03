# The round that answers issue 6440: a directory that holds nothing of Cargo's is not a build tree

Status:
**unapproved and non-final**.
Written by the round that answers the fifteenth state of issue 6440,
the one the read-only survey of 2026-12-02 calls S15:
a directory that is not a build folder is left alone.
Only the owner declares completion.

This run was ended by a provider's server error,
with every provider this run can use held at one moment,
and it was resumed.
Nothing in the task changed.

Every claim about what the code does is a line of this branch,
named by file and by symbol or line number,
or a command of this round and what it answered.
The machine this round built on was rented on OVHcloud,
named `zd-1` first,
then `zd-2`,
then `zd-3`,
and no machine of that prefix stands.

## The state on `main`, at `569318daa1`

The trees pass lists every directory below a shard of the base as a build tree,
in both layouts.
`src/lean_build_trees/list_trees.rs:146` to `:157` takes every child directory of `toolchain/<toolchain>/` for a shard,
and every directory below it for a tree.
`:158` to `:165` takes every directory below a two-hex-digit folder for a tree.
A tree that nothing identifies is removed once it has been idle longer than `UNIDENTIFIED_TREE_IDLE_SECONDS`,
twenty-one days (`src/lean_policy.rs:95`),
which the rule applies at `src/lean_idle_trees/tree_qualification.rs:299` to `:305`.
A directory holding no Cargo profile directory is not kept by the lockless-profile arm,
which needs one to find (`src/lean_build_trees/profile_directories.rs:206`).
So a directory of a person's in either place,
holding nothing Cargo writes,
was removed after that bar with no copy of what it held.

A real pass printed this for one,
which is a line of a run of this round and not a reading:

```text
cargo-shadow lean: removed tree <base>/ab/notes-of-mine (device 2049 inode 795858): nothing identifies its workspace;
idle for 2592000 s, longer than 1814400 s; proof: /proc scan: ...
```

The summary line of the same pass counted it among the trees it judged,
`idle trees: 4 of 4 trees judged; removed 4`.

## The test, and what it does with the four shapes

A directory is a build tree when it holds any of four things,
each of them something the code already knew a tree to hold or Cargo puts at a build directory's top.
The first is a profile directory,
found by the walk that already answers a folder it could not list
(`profile_dirs_read` in `src/lean_build_trees/profile_directories.rs`).
The second is `.rustc_info.json`.
The third is `CACHEDIR.TAG`.
The fourth is the ledger `.cargo-shadow-workspace` the shadow leaves in a folder it keys
(`LEDGER_FILE` in `src/lean_keyed_folder.rs`).
The question is `not_a_build_tree` (`src/lean_build_trees/what_a_build_tree_holds.rs`),
asked by both layouts at one place in the listing
(`fn tree_or_a_directory_left_alone` in `src/lean_build_trees/list_trees.rs`).
The pass names every directory it answers for
(`src/lean_run_trees.rs` in the block that prints a line per entry of `directories_left_alone`).

The two Cargo files are a capture and not a guess.
A throwaway crate built with `CARGO_BUILD_BUILD_DIR` set on the machine this round rented,
at `2026-12-02T21:50-05:00`,
left `.rustc_info.json`,
`CACHEDIR.TAG` and `debug` at the top of that build directory.
The second of the two is why a tree Cargo has made and a build has not yet written a profile directory into is
still a tree.

What the question does with the four shapes the brief names:

- An empty directory holds none of the four and is left alone,
  named in the pass's lines and not removed.
  It holds nothing of Cargo's.
  By construction it is the one shape whose removal stops.
- A tree whose removal was cut short is two states.
  A claim cut short sits in `.cargo-shadow-trash`,
  which the listing has never read as a shard,
  so the next pass's sweep finishes it exactly as before.
  A tree the deletion walk left part of (`TreeVerdict::PartlyRemoved`) still holds any profile directory,
  top file or ledger that survived,
  and is judged and removed as before.
  When none survived,
  what is left is a directory of another user,
  or another owner's folder.
  It may also be a mount's root,
  or an entry on another device.
  None of that is anything Cargo wrote.
  Such a remainder is left alone and named rather than removed after the bar,
  and it also stops being partly removed again by every pass.
- A tree an older release of this tool wrote holds a profile directory,
  because Cargo wrote it.
  It may also hold the ledger the shadow has always left,
  and is judged and removed as before.
- A tree of a toolchain that is no longer installed holds Cargo's own profile directories,
  and is judged as before.
  A keyed folder whose toolchain nothing pins is retired and removed at the seven-day bar as before,
  because the retirement arm is untouched.

A folder whose files this pass could not read is answered `None` by the question,
so a profile directory behind the failure keeps it under the rules that already keep such a tree,
which are `last_activity` and `workspace_of` (`src/lean_build_trees.rs`).

## The control

`a_directory_that_holds_nothing_of_cargos_is_left_alone_and_named_in_both_layouts_while_the_tree_beside_it_goes`
in `src/lean_run_tests.rs`.
Below a two-hex-digit shard and below a toolchain shard it makes three directories:
a directory of a person's holding one file inside one subfolder,
a real build tree of the same age,
and one directory under `ab/` holding only the bytes of `CACHEDIR.TAG` that the capture above gave.
All of them are dated thirty days back.
The pass it drives is the run's own dispatch (`run_mechanism(Mechanism::Trees, …)`).
It asserts that each directory of a person's is still there,
that a line of the pass names each as one it left alone,
that the build tree beside each is gone,
that the directory holding only the tag is gone,
that three of three trees were judged,
and that three were removed.

The red is `2a8f3faf90`,
which is `main` at `569318daa1` plus that test and nothing else:
`0 passed, 1 failed`,
with the pass having removed four of four trees and `notes-of-mine` among them.
Green at the tip this page lands on:
`1 passed, 0 failed`.

## How the change narrows

The listing drops a directory from the trees it answers,
and adds nothing to them.
`tree_or_a_directory_left_alone` pushes either a `Tree` or a `NotABuildTree`,
and the only arm that answers nothing (`Err(_)`) leaves the directory a tree as before.
So the set of trees a pass judges is a subset of what it judged,
and every path it removes was removed before.

That is what a run of the whole library suite shows,
in one clone with the one toolchain `toolchain.lock.json` pins (`nightly-2026-11-30`),
before (`569318daa1` plus the control and nothing else) and after the round's work.
The tests that passed before all pass after.
The only test that failed before and passes after is the control.
No test fails after that did not fail before.
The counts and the two name lists are in the round's log folder.

Two failures appear in one run and not another,
and the machine's file system and descriptor numbering cause both.
`a_path_swapped_for_another_entry_is_not_claimed` and
`a_claimed_entry_that_changed_before_the_unlink_is_not_deleted` need an inode number the file system does not hand
out again inside the test.
`a_command_holds_every_descriptor_the_caller_handed_it_and_not_the_marks` passed alone,
and failed in the suite of the third merge,
on a descriptor number the process already held.

## The checks, and what each answered

Every one is the crate's own command on the machine this round rented,
with `nightly-2026-11-30`:

- after the first merge of `main` (main `27ebe57594` merged at `8ac767ca35`):
  `cargo fmt -- --check` 0,
  `cargo check --all-targets` 0,
  `cargo clippy --release --all-targets -- --deny warnings` 0,
  the control 1 passed of 1,
  and the library suite 1338 passed and 39 failed of 1377.
  All 39 fail at `569318daa1` in the same clone.
- after the second merge (main `facf2c023d` merged at `d89387a634`):
  `cargo fmt -- --check` 0,
  `cargo check --all-targets` 0,
  `cargo clippy --release --all-targets -- --deny warnings` 0,
  the control 1 passed of 1,
  and the library suite 1339 passed and 38 failed of 1377.
- after the third merge (main `3070da05ca` merged at `7b33ff882f`):
  that merge carries the crate's release of `0.1.5-alpha.34`.
  `cargo fmt -- --check` 0,
  `cargo check --all-targets` 0,
  `cargo clippy --release --all-targets -- --deny warnings` 0 with no warning and no error line,
  the control 1 passed of 1,
  and the library suite 1338 passed and 39 failed of 1377.

`main` moved again after that third merge,
and no check was run after it.

## Size outside the test files

By `git diff --numstat` against `569318daa1`,
outside test files:
`README.md` 4 added and 0 removed,
`src/lean_build_trees.rs` 16 and 0,
`src/lean_build_trees/list_trees.rs` 77 and 10,
`src/lean_build_trees/what_a_build_tree_holds.rs` 205 and 0,
`src/lean_run/mechanism_dispatch.rs` 1 and 0,
`src/lean_run_trees.rs` 31 and 3.
92 of the added lines and 10 of the removed ones are code.
The rest are comments and blank lines of both kinds.
The test file `src/lean_run_tests.rs` gains 169 lines and loses none.

## What this round did not verify

- No pass of this tool over a real build base of this machine was run.
  The change is shown by the crate's controls and by one run over a fixture base,
  never by a real host base.
- No removal that a person's directory survived was observed on a real base.
- The suite's failures on the rented machine are the machine's and not `main`'s own state.
  The guest has no `mise`.
  It has no program that some tests start,
  and its file system hands an inode number out again.
  A run of the suite on the workstation was not made because of the load it costs.
- Whether the tree rule keeps a directory whose name is not a build layout's was not tried.
  The survey proposed that instead.
  This round answers by what a directory holds.
  A name cannot tell a person's directory from a tree.
