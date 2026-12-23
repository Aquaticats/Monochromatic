# The five controls of the executable's target where the fixture root can snapshot or reflink

Note 2026-12-15T19:07:00-05:00:
`toolchain:install` is now `chromapm:install`
(renamed on 2026-12-14 in `f6f0e0ef8b`).
This record keeps the names of its time.

Unapproved and non-final.
The owner declares completion.

Written by one round on branch
`fix/git-policy-cli-five-controls-of-the-executables-target-pass-where-the-fixture-root-can-snapshot-or-reflink`.
A whole run of this crate's `native_binary` target on a rented machine failed 17 of 1,447 controls on 2026-11-30.
Twelve of those cannot do their work on such a machine.
The package's guide named five more as faults of the code under test,
in `doc/how-to-write-this-packages-code-and-tests.md`
("What cannot run there" and "A whole run of the executable's target"):

- three in `worktree_add_source_proof`:
  `a_worktree_add_proves_its_source_under_the_alternate_directories_a_command_names`,
  `a_worktree_add_proves_its_source_under_the_object_store_a_command_names`,
  and `a_worktree_add_proves_its_source_under_the_replacement_base_a_command_names`;
- `worktree_checkout_workers::an_unset_checkout_workers_gets_parallel_checkout_before_the_subcommand`;
- `worktree_clone::a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned`.

This record says for each of the five what its failing assertion was,
which side of it was wrong with the source and `SPEC.md` lines that decide that,
what the mend was,
and what each arm shows afterwards:
the five on a rented machine whose fixture root can snapshot and reflink,
and the same five on a fixture root that can do neither.

Every claim below says what it rests on:
a real invocation,
whose output this record quotes by its log's name;
the producer's source at a path;
or a stand-in,
where one is used.

## 1. The five by name, and the assertion each one failed

The assertion each control failed was read from the whole run of 2026-11-30,
which is the run that first named the five.
Every one of them is an assertion about a route an add took.

The three `worktree_add_source_proof` controls fail at their own `assert_eq!(routes, nothing_routes, ...)`,
in `src/native/binary/binary_worktree_add_source_proof_tests.rs`:
The route with nothing held was real Git's own checkout,
for the reason the partial clone rung gives for a source whose recorded times are stale:

```text
this worktree was not made as a snapshot, so it took longer, because the add ended after it had read the source
(Git must write 1 of the 1 tracked files of <repo>: the file times recorded for 1 of them no longer match their
files, and 0 of them changed or were staged; that is more than the 0 the add clones before Git writes the rest.
Run `git status` once in <repo> to refresh the times, and the next add clones), so Git's own checkout wrote the
worktree.
```

The route with the variable held was the same checkout for another reason:

```text
this worktree was not made as a snapshot, so it took longer, because the add ended after it had read the source
(the object database has a layout the reader does not know), so Git's own checkout wrote the worktree.
```

`worktree_checkout_workers::an_unset_checkout_workers_gets_parallel_checkout_before_the_subcommand` fails at
`assert!(line.starts_with(ADDED) && line.contains(" worktree add "))`,
in `src/native/binary/binary_worktree_checkout_workers_tests.rs`.
The line the stand-in Git recorded opened with the wrapper's hook options and then ran
`worktree add --no-checkout -b topic ../topic`,
with no `-c checkout.workers=0` on it.
The add explained itself on standard error with
`this worktree was not made as a snapshot, so it took longer, because the main checkout is not a btrfs subvolume.`

`worktree_clone::a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned` fails at its
`assert!(!stderr_of(&created).contains("clones served"), ...)`,
in `src/native/binary/binary_worktree_clone_tests.rs`.
The run's own log holds `a partial clone chosen in 15 ms` and `clones served .../plain`.

## 2. Which side was wrong, and the source and `SPEC.md` lines that decide it

### The three `worktree_add_source_proof` controls: the code

The route the add takes with nothing held is the partial clone rung's own refusal.
A source whose recorded file times no longer match its files is a source with changes.
The rung refuses to leave Git more paths to write than its changed-file cut allows,
and that refusal is built in `src/native/worktree/worktree_clone_partial.rs`,
after `src/native/worktree/worktree_clone_partial_tracked.rs`'s `read_tracked` has read the split.

`read_tracked` opened the object database with `ObjectDatabase::open`,
and that call asks the environment first.
`environment_names_another_read` in `src/native/repo_read/repo_read_odb.rs` answers "another read" for
`GIT_OBJECT_DIRECTORY`,
`GIT_ALTERNATE_OBJECT_DIRECTORIES`,
`GIT_REPLACE_REF_BASE`,
and any `GIT_REFERENCE_BACKEND` but `files`:
`open` then answers nothing,
which `read_tracked` turned into "the object database has a layout the reader does not know".
So a variable naming the repository's own store turned the rung's own refusal into the reader's refusal of a store
the source never named,
and the add fell to Git's own checkout:
a different route for one and the same source.

The crate had already answered that question twice,
in the same words:

- `src/native/worktree/worktree_clean_state.rs`'s `read_state`,
whose doc says "a store or a base a command's environment names does not move that reading",
  opens with `ObjectDatabase::open_of_the_repository_alone`;
- `src/native/worktree/worktree_ladder_target.rs`'s `the_targets_database` does the same for the new `HEAD`'s tree.

`SPEC.md` decides it in the clean check's own text (:1420-1425),
which this round made explicit where the kinds are listed:

```text
The proof of a worktree's own files reads the repository's own object store,
as `main`'s reader did,
so a store,
an alternate object directory or a replacement base a command's environment names turns that proof into no refusal:
the question is about this worktree's own files,
and a store the environment moves is read by Git's own answers and not by this reader.
```

So the wrapper's choice of route was wrong,
and the control's expectation of the route was right.

Why this fault showed on the rented machine and not on this workstation:
the refusal is reached only where a source with stale recorded times gets as far as the clone rung's own split.
On ZFS the mean-file limit declines such a small source before any read of the tree,
in `src/native/worktree/worktree_clone_rung_limits.rs`'s `the_smallest_mean_tracked_file`.
A btrfs root has no such limit,
which `SPEC.md`:3234 states:

```text
**btrfs has no whole-tree rule**:
```

So the whole run on that machine read the tree,
and a run here would never reach that call.

### `worktree_checkout_workers::an_unset_checkout_workers_gets_parallel_checkout_before_the_subcommand`: the control

`SPEC.md`:2191-2215 says where the option belongs:

```text
Parallel checkout of the new worktree:
when Git's own checkout makes the new worktree (the person's `git worktree add` run as Git's checkout,
and the `git reset --hard`
that completes a worktree after a snapshot or clone attempt failed),
the wrapper puts `-c checkout.workers=0` ... before the subcommand ...
The snapshot and clone rungs run no Git checkout of the whole tree and are not changed.
```

The wrapper does that,
and the recorded lines show it.
When Git's own checkout makes the worktree the option is on that checkout's line,
and when the clone rung serves the add there is no checkout to give it to.
What was wrong was the control's premise.
Its fixture said the repository "holds an untracked file and is no subvolume,
so neither the clone rung nor the snapshot rung serves an add from it".
A source with no tracked change and one untracked file is served by the clone rung on a root that can reflink,
and the mean-file limit that declines it on ZFS has no value on btrfs.
So on that machine the add never reached the step the control judged.

`SPEC.md`:3252-3254 gives the filesystem-independent way to reach Git's own checkout:

```text
The measurements below were taken on ZFS,
so the whole-tree limit applies on ZFS and on a filesystem nobody measured,
while the changed-file cut applies on every filesystem.
```

So the control was wrong and the wrapper's route was right.

### `worktree_clone::a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned`: the control

The control's subject is the whole-tree size limit,
and `SPEC.md`:3223-3228 gives the filesystems it applies to:

```text
The whole-tree size limit sends a source **with changes** whose clones would copy fewer than 762,000,000 bytes to
Git's own checkout,
on ZFS and on a filesystem nobody measured.
```

A btrfs root therefore clones a dirty source whatever its size,
which is what the machine's log shows with `a partial clone chosen in 15 ms` and `clones served`.
The wrapper was right,
and the control asserted the ZFS arm of a decision on a root the decision exempts.

## 3. The mends

### The code: one call in `read_tracked`

`src/native/worktree/worktree_clone_partial_tracked.rs` asks `ObjectDatabase::open_of_the_repository_alone` now,
and says beside the call why that is the right store,
and which three controls fail without it.
No other release line changed for this,
and no name became published.

### The checkout-workers control: a fixture whose route is filesystem-independent

`src/native/binary/binary_worktree_checkout_workers_tests.rs`:

- `recorded_repository` commits one tracked file and then edits it,
  so the source has one changed tracked path.
  The clone rung's cut is a quarter of the tracked paths,
  so a one-path tree gives a cut of zero and one changed path is more than that on every filesystem.
  The snapshot rung needs a source that is a btrfs subvolume root,
  which a fixture folder is on no filesystem.
  Git's own checkout therefore writes the worktree whether the root can reflink and make subvolumes or neither;
- the control reads which step was that checkout from the recorded lines,
  as a `CheckoutStep` with two arms:
  the person's own `git worktree add`,
  where no `--no-checkout` reached Git;
  and the wrapper's own `reset --hard`,
  where one did.
  The option is asserted where the SPEC puts it:
  it opens the person's line,
  and it stands immediately before `reset --hard` in the wrapper's line,
  which already carries `-C <destination>`.

### The whole-tree-limit control, and its other arm

`src/native/binary/binary_support_whole_tree_limit_controls.rs` is new.
`on_a_filesystem_with_the_whole_tree_limit` and `on_a_filesystem_with_no_whole_tree_limit`
ask the crate's own function,
`the_fewest_tracked_bytes_that_keep_the_clone_rung`,
with the kind the fixture root's own filesystem gives,
so no control names a filesystem and each follows the decision if a value moves.
Where the answer is not the one the control states,
the control prints one line naming itself and the answer,
as `on_a_reflink_capable_fixture` does,
rather than passing as coverage it has not got.

`a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned` asks that first now,
and returns where the root's filesystem gives no limit.

`a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned` is the decision's other arm:
on a root the decision exempts,
the same dirty source below the limit is cloned;
and the new worktree's bytes equal Git's own checkout's.

## 4. Both arms after the mends

Arm one is the machine's own fixture root,
which this preparation makes on a loop-backed btrfs image
(`RENTED_BTRFS_ROOT` in `package/git-policy/cli.container-tests/src/remote_prepare_machine_constants.rs`,
exported to the action as `CLI_GIT_TEST_ROOT`):
a root that can make subvolumes and can reflink a file.
Arm two is a fixture root this round made on the machine,
one that can do neither (a loop-backed ext4 image),
and one that can reflink and cannot make a subvolume (a loop-backed XFS image).
Each arm ran the five by name,
plus their two siblings of the same modules,
through `cargo nextest run --locked --offline --test native_binary --features test-only-switches --no-fail-fast`
with those names,
the first on the action's own tree and the last two with `CLI_GIT_TEST_ROOT` naming a folder of that image.

### The red, before the mends

The same five,
run by name on the merged tree before this round's mends,
from a worktree of `main` at `65f7e06b1c` (a real invocation;
the log is `five-red-before-arm-one.log`):

```text
 Summary [   2.106s] 7 tests run: 2 passed, 5 failed, 1446 skipped
        FAIL  worktree_checkout_workers::an_unset_checkout_workers_gets_parallel_checkout_before_the_subcommand
        FAIL  worktree_clone::a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned
        FAIL  worktree_add_source_proof::a_worktree_add_proves_its_source_under_the_replacement_base_a_command_names
        FAIL  worktree_add_source_proof::a_worktree_add_proves_its_source_under_the_alternate_directories_a_command_names
        FAIL  worktree_add_source_proof::a_worktree_add_proves_its_source_under_the_object_store_a_command_names
```

and each failing assertion is the one section 1 quotes,
with this run's own paths:
`the object database has a layout the reader does not know` on the left of the three route comparisons,
`worktree add --no-checkout -b topic ../topic` with no `-c checkout.workers=0` for the checkout-workers control,
and `a partial clone chosen in 21 ms` with `clones served .../plain` for the limit control.

### Arm one, after the mends: the machine's btrfs fixture root

`final-five.log`,
on the committed tree,
the five and their siblings by name:

```text
 Starting 8 tests across 1 binary (1446 tests skipped)
        PASS (1/8) worktree_clone::a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned
        PASS (2/8) worktree_checkout_workers::an_unset_checkout_workers_gets_parallel_checkout_before_the_subcommand
        PASS (3/8) worktree_checkout_workers::a_typed_option_or_an_environment_value_is_left_alone
        PASS (4/8) worktree_clone::a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned
        PASS (5/8) worktree_add_source_proof::a_worktree_add_proves_its_source_under_the_alternate_directories_a_command_names
        PASS (6/8) worktree_add_source_proof::a_worktree_add_proves_its_source_under_the_object_store_a_command_names
        PASS (7/8) worktree_add_source_proof::a_worktree_add_proves_its_source_under_the_replacement_base_a_command_names
        PASS (8/8) worktree_checkout_workers::a_checkout_workers_in_the_configuration_is_left_alone
     Summary [   1.007s] 8 tests run: 8 passed, 1446 skipped
```

With the wrapper's debug log on,
on that same root (`arm-btrfs.log`,
a run of the tree one doc comment before this commit,
whose `CHECKOUT OF THE WORKTREE` line the committed control also prints):

```text
CHECKOUT OF THE WORKTREE: the person's worktree add (-c checkout.workers=0 -c core.hooksPath=/dev/null/... worktree add -b topic ../topic)
WHOLE-TREE LIMIT CONTROL NOT RUN: a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned (the fixture root ... is on Btrfs, whose filesystem the project's answer gives no whole-tree limit, ...)
     Summary [   6.283s] 8 tests run: 8 passed, 1446 skipped
```

So on the root that can snapshot and reflink,
the three route controls pass with the code's mend,
the checkout that makes the worktree is the person's own add and carries the option,
the whole-tree limit has no value and its control says so instead of passing,
and the btrfs arm of the decision is stated by `a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned`
and holds.

### Arm two, after the mends: a root that can neither snapshot nor reflink

`final-arm-ext4-log.log`,
on a loop-backed ext4 image mounted at `~/git-policy-cli-rented/ext4-fixture` (`ext4 /dev/loop1`,
`final-arm-ext4-mount.log`):

```text
CHECKOUT OF THE WORKTREE: the person's worktree add (-c checkout.workers=0 ... worktree add -b topic ../topic)
CLONE CONTROL NOT RUN: a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned (the fixture root ... cannot reflink a file, so the clone rung cannot serve an add there)
CLONE CONTROL NOT RUN: a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned (the fixture root ... cannot reflink a file, so the clone rung cannot serve an add there)
     Summary [   5.782s] 8 tests run: 8 passed, 1446 skipped
```

### Arm two, the other root: one that can reflink and cannot make a subvolume

`final-arm-xfs-log.log`,
on a loop-backed XFS image mounted at `~/git-policy-cli-rented/xfs-fixture` (`xfs /dev/loop1`,
`final-arm-xfs-mount.log`):

```text
CHECKOUT OF THE WORKTREE: the person's worktree add (-c checkout.workers=0 ... worktree add -b topic ../topic)
NO-LIMIT CLONE CONTROL NOT RUN: a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned (the fixture root ... is on Other, whose whole-tree limit is 762000000 bytes, so a dirty source below it takes Git's own checkout there)
     Summary [   6.006s] 8 tests run: 8 passed, 1446 skipped
```

This root is the one the crate reads as `FilesystemKind::Other`
(`src/native/subvolume/fs_kind.rs` has no XFS kind,
and `may_clone` adds XFS by its own probe),
so the decision's safest measured limit applies there as it does on ZFS:
the limit control runs and holds,
and the no-limit control says why it does not.

### What the three arms together show

- The three `worktree_add_source_proof` controls hold on a root that can snapshot,
on one that can reflink,
and on one that can do neither,
  with the code's mend.
  Without the mend they failed on the first
  (`five-red-before-arm-one.log`).
- The checkout-workers control holds on all three roots,
because its fixture now declines the clone rung by the changed-file cut,
  which applies on every filesystem,
  and on all three roots the checkout that made the worktree was the person's own add,
  which carried `-c checkout.workers=0`.
- The whole-tree limit's two controls divide the roots as the decision does:
  the ext4 root can carry neither answer (no reflink),
  the XFS root takes the limit,
  the btrfs root takes no limit.

## The tasks this round ran, and the test names their output held

Every call is a real invocation on this round's own machine,
and every one ran in its own `systemd-run --user --scope --slice=agent-work.slice`.

- `mise run //package/git-policy/cli:native:rented:test:binary -- xf-r1 --no-fail-fast <the five and their siblings>`
  on the merged tree before the mends:
  `7 tests run: 2 passed, 5 failed, 1446 skipped`
  (`five-red-before-arm-one.log`).
- `native:rented:check -- xf-r2`:
`Finished` from `cargo check --all-targets` in 1m 48s,
5,764 MiB at its highest,
on the committed tree (`refinal-check.log`).
- `native:rented:clippy -- xf-r2`:
`Finished` from `cargo clippy --all-targets -- -D warnings` in 59.15s,
6,058 MiB at its highest,
on the committed tree (`refinal-clippy.log`).
  Its first run failed,
  and that failure is how this round's own `git(&fixture, ..)` was found:
  `binary_worktree_checkout_workers_tests.rs:74` and `:76`,
  `this expression creates a reference which is immediately
  dereferenced by the compiler` (`clippy-arm-one.log.attempt-1`).
- `native:rented:test -- xf-r1 worktree_clone_partial source_guard worktree_clone_rung_limits add_timing`:
  `304 tests run: 304 passed, 11633 skipped` (`final-test-filtered.log`),
  which holds the whole `source_guard` module the guide asks for beside the modules the change touches.
- `native:rented:test:binary -- xf-r1 --no-fail-fast <the five and their siblings>`:
`8 tests run: 8 passed, 1446 skipped` (`final-five.log`).
- The three arms of the fixture root,
each a `cargo nextest run` inside the machine with `CLI_GIT_TEST_ROOT` naming
  that root:
  `arm-btrfs.log`,
  `final-arm-ext4-log.log`,
  `final-arm-xfs-log.log`,
  all `8 tests run: 8 passed`.
- `native:rented:destroy -- xf-r1`:
`'xf-r1' is destroyed and nothing of it is left` (`final-destroy.log`).
- `mise run //package/git-policy/cli:lint:oxlint`:
`Found 0 warnings and 0 errors.`
- `mise run //package/git-policy/cli:lint:types`:
exit 0.
- `mise run //package/git-policy/cli:format:rust` before each commit,
and `cargo fmt --check` by the same task.
- `monochromatic-lint` on every file this round changed,
from the worktree's root.
- The calls after `origin/main` was merged in:
`native:rented:check -- xf-r3`
(`Finished` in 1m 50s,
5,803 MiB,
`merged-check.log`);
then `native:rented:test:binary -- xf-r4 --no-fail-fast <the five and their siblings>`
(`8 tests run: 8 passed, 1446 skipped`,
`merged2-five.log`);
and after the last merge the same binary call on `xf-r6`
(`8 tests run: 8 passed, 1446 skipped`,
`merged4-five.log`).
- `mise run //package/mvm/cli:scan:branch -- --base origin/main --backend ovh`:
`branch-scan: nothing of a refusing class` over 674 added lines,
2 new file names and 41 commit message lines (`scan-branch.log`).

## The commit of `main` this work rests on

The work was made on `main` at `65f7e06b1c`,
and `origin/main` was merged in three times while the round ran;
the last of those merges is `601f750291`'s parent `74171c445422`.
Before the last merge,
the branch's own commits were `add2081e76` (the code mend,
the two controls and their helper),
`10db2fc00e` (the guide's paragraph and this record) and `8b53b85eda` (the checkout-workers control's own shape).
Every measurement above was made at or after `65f7e06b1c`,
and the calls on the merged tree are the ones the tasks section names with a machine of prefix `xf-r3` or `xf-r4`;
the merge after them changed documents only,
and the machine for its calls could not be made
(see "What this round did not verify,
and why").

## The machine of this round's prefix

This round used six machines of its prefix,
one after the other and never two at once:
`xf-r1` for the first build,
the red run,
the three fixture-root arms and the first round of tasks;
`xf-r2` for the check and the clippy of the committed tree;
`xf-r3` and `xf-r4` for the check and the five controls after the first two merges of `origin/main`;
`xf-r5` for the library modules after the last one;
and `xf-r6` for the five controls on the merged tree,
whose log is the one this record quotes.
A provider read answered `500` for stretches of the round,
and for about twenty-five minutes `mvm`'s own create refusal was
`no flavor named "c3-16-flex" is in stock in region DE1`
(`merged3-five.attempt-*.log`,
`merged4-five.attempt-1` to `:5`,
and `mvm-create.log`),
so a call that failed at a provider read or at a create was typed again until it answered.
That is why six machines served five rounds of calls.
Each machine was destroyed by `native:rented:destroy` before the next was made,
and `mise exec -- mvm --backend ovh list --prefix xf-` answers `no VM begins this round's prefix` (count 0).
No listing,
label,
address,
identifier,
project or key of a machine is in this file or in any commit of this branch.

## What this round did not verify, and why

- **The wrapper's own `reset --hard` arm of the checkout-workers control.**
  The control states both checkouts that can make a worktree,
  the person's `worktree add` and the wrapper's `reset --hard` after a rung's `--no-checkout` add.
  Every run of it this round (the red one,
  the three fixture roots,
  and the two runs after the merges) reached the person's add,
  which each run printed,
  and none reached the wrapper's own reset:
  a rung that ends after its `--no-checkout` add is what leaves that shape,
  and no fixture root of these arms made one end there.
  The second arm is stated and unexercised.
- **The empty subvolume a btrfs destination parent can receive.**
  On all three roots,
  btrfs,
  ext4 and XFS,
  the checkout that made the worktree was the person's own `worktree add`,
  which each run printed,
  so on the btrfs root the wrapper made no empty subvolume at the destination
  (`prepare_subvolume_destination` returns nothing unless the destination's parent reads as btrfs and its own
  `BTRFS_IOC_SUBVOL_CREATE` succeeds).
  Why it made none there I did not read from the run:
  the `MONOCHROMATIC_VERBOSE` I set for that arm reached the test process and not the wrapper's children,
  whose environment a fixture clears (`hermetic` in `binary_support.rs`),
  so that log holds no debug line.
  What would have read it is one debug line in that arm's log,
  and the arm has none.
- **Which tree each call was made on,
after the last merge.**
  The five ran on the tree of this branch's last merge of `origin/main`,
  `601f750291`,
  whose log is `merged4-five.log`.
  The check and the clippy ran on the tree before that merge,
  `26177dd569`,
  and the two trees' `src/` is byte-identical
  (`git diff --name-only 26177dd569 HEAD -- package/git-policy/cli/src` names no file),
  so the compile those tasks did is the compile of this branch's release code.
  That rests on the diff and not on a second run,
  and it is said here rather than called a run.
- **This workstation.**
Nothing of this crate was compiled here,
so the five were not run on this ZFS root,
  by the project's decision.
  What the arms above show is what a root that can reflink,
  one that can snapshot and one
  that can do neither give the five.
- **The `FilesystemKind` of XFS.**
The crate has no XFS kind;
`may_clone` adds XFS by its own `statfs` probe while every limit reads the kind,
  so an XFS root takes the safest measured limit.
  I read that in `src/native/subvolume/fs_kind.rs` and `src/native/worktree/worktree_clone_rung_limits.rs`,
  and the XFS arm's own
  `NO-LIMIT CLONE CONTROL NOT RUN: ... is on Other, whose whole-tree limit is 762000000 bytes` line shows the effect.
  Whether that is the intended answer for XFS is a question for the owner,
  not for this round.

## Choices this brief did not decide, and what each costs

- **One commit for the code mend and the two control mends,
then one for the checkout-workers control's own shape.**
  Taken:
  the first commit holds the three route controls and the code they failed on,
  because they are one fault and one measurement;
  the second holds what only the checkout-workers control needed,
  after the red run showed its fixture no longer reached Git's own checkout.
  Not taken:
  one commit per control,
  which would have hidden that the three `worktree_add_source_proof` controls share one code fault.
- **A new control for the arm the decision gives btrfs,
rather than a branch inside the old one.**
  Taken:
  `a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned` states the btrfs answer and the old
  control states the ZFS and unmeasured answer,
  each gated by the build's own limit function.
  Cost:
  one more test name,
  and a helper file.
  Not taken:
  one control asserting whichever answer the root gives,
  which would have made its own name false on one of the two roots.
- **The gate reads the crate's own limit function,
not a filesystem name.**
  Taken:
  `binary_support_whole_tree_limit_controls.rs` asks
  `the_fewest_tracked_bytes_that_keep_the_clone_rung(filesystem_kind(fixture.root))`,
  so a control follows the decision if a value moves,
  and no test names a filesystem.
  Cost:
  a control cannot state a second,
  independent opinion about which filesystem it is on.
  Not taken:
  a btrfs check by `FilesystemKind`,
  which is the same reading with a name typed into the test.
- **The checkout-workers fixture declines the clone rung by the changed-file cut.**
  Taken:
  one tracked file with an uncommitted change,
  which gives a cut of zero and one path to write,
  so Git's own checkout runs on every filesystem.
  Cost:
  the control now depends on `the_changed_file_cut`'s share (a quarter of the tracked paths),
  so a change to that share shows as this control failing,
  which is the guard working.
  Not taken:
  gating the control on a root that cannot reflink,
  which would have skipped it on ZFS (where it passes today) as well as on btrfs.
- **The second-arm script lives in the round's scratch folder,
not in the repository.**
  Taken:
  `arm-two.sh` is a measurement script of this round,
  kept with the round's logs.
  Cost:
  the next round that wants these arms rewrites it.
  Not taken:
  a `mise` task for a second fixture root,
  which would be a shipped way to run the target against a filesystem nobody decided on.
- **`System.fs` `--no-capture` in the second-arm script only.**
  Taken:
  the arms run nextest with `--no-capture` so the wrapper's own debug lines and each control's
  `CHECKOUT OF THE WORKTREE` line reach the log.
  Cost:
  8 tests' output interleaves.
  Not taken:
  `MONOCHROMATIC_VERBOSE` alone,
  which nextest still hides for a passing test.

## What this round did not run, and why

- No whole run of the executable's target and no whole-library run:
this round's subject is five controls,
and a whole
  run costs about eleven minutes of machine time for a result the twelve controls it cannot run would dominate.
- No container gate,
no mutation campaign,
no E2E suite,
and no ZFS guest arm.
- No `mise run toolchain:install` and no `pnpm install`.
- Nothing of this crate was compiled on this workstation,
by the project's decision.
- No release was published and no workflow dispatched.

## Nothing of this round is left running

No process,
`systemd-run` scope,
container or guest of this round is left:
`mise exec -- mvm --backend ovh list --prefix xf-` answers `no VM begins this round's prefix`,
all six machines are destroyed,
and `ps` names no command of this round's worktree.
The one worktree this round added beside its own (for the red run) was removed by `git worktree remove` after that run,
and the logs of every rented machine are under the worktree's ignored
`package/git-policy/cli/target/rented-machine-logs/`,
which no commit carries.
The extra worktree this round made to run the red (`...-before`) was removed after its run.
