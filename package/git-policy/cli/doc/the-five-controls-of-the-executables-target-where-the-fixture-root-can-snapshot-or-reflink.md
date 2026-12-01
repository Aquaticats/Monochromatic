# The five controls of the executable's target where the fixture root can snapshot or reflink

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

## The tasks this round ran, and the test names their output held

## The machine of this round's prefix

## What this round did not verify, and why

## Choices this brief did not decide, and what each costs

## What this round did not run, and why

## Nothing of this round is left running
