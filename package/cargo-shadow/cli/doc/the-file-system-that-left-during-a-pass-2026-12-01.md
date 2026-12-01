# The file system that left during a pass

Status:
**unapproved and non-final**.
Written by the round that answers issue 6842,
finding H-1 of the second-pass read of `0.1.5-alpha.30`;
the owner declares completion.

## What this round answers

Issue 6842:
`cargo-shadow lean run` reads the kernel's mount table once for the whole process,
a pass may last five hours (`src/lean_policy.rs`,
`RUN_DEADLINE_SECONDS`),
and a file system unmounted while a pass runs still reads as mounted.
A workspace that is missing below a folder the table names as a mount point answers "gone" before the
record of mount points is asked,
so the tree whose ledger names it is removed at its seven idle days
(`src/lean_policy.rs`,
`TREE_IDLE_SECONDS`).
The bar this counts against is the project's own
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The cleanup timer's bar"):
every finding goes to a fix round and a new alpha,
and the timer goes on only when a release's read names no wrong removal in any state.
This is a fault state,
so it is not the state the owner accepted on 2026-12-01:
there the answer was `B: keep the rule, accept the limit`
for a folder that nothing names as a mount point.

The base this round works on is commit `34b8f2cb9f` of `main`
(`git log --format=%cI -1` names its time in the log of this branch).

This page is the round's report,
one section per step of the brief.

## Step 1: every answer of a pass that rests on the table read at its start

The table is three readings (`src/lean_mounts.rs`):
`mounted` from `/proc/self/mountinfo`,
`declared` from `/etc/fstab`,
and `remembered` from this tool's own record `lean-mount-points`
(`src/lean_mounts/remembered_mount_points.rs`),
each prepared once into lookups (`src/lean_mounts/a_reading_prepared_for_the_match.rs`).

It is read once per process into `static TABLE: OnceLock<MountTable>`
(`src/lean_mounts.rs:464`) by `table()` (`src/lean_mounts.rs:476`,
`TABLE.get_or_init(MountTable::real)`),
and the doc comment that says so is at `src/lean_mounts.rs:49`.

The first question of a pass is the checkout list,
`list_checkouts(&options.start)` (`src/lean_run.rs:187`),
which asks `confirmed_gone` about the main checkout and about every registered worktree
(`src/lean_checkouts.rs:79` and `:92`).
So the table is read before any mechanism runs and before the pass prints its first line.
`remember_what_is_mounted` (`src/lean_run.rs:255`) reads `/proc/self/mountinfo` a second time,
fresh,
to write the record;
that second read is not the table.

Every answer below is the table's,
and every one of them is a decision about a path that may lie under a file system that has left since:

- whether the main checkout and each registered worktree is there (`src/lean_checkouts.rs:79`,
  `:92`),
  and so which checkouts' pin files are read at all;
- whether a pin file's absence may be inside a folder that is not mounted (`src/lean_rustup_toolchains/pins.rs:290`);
- whether a checkout a ledger leads to is not confirmed gone (`src/lean_rustup_toolchains/pins/pin_sources.rs:209`);
- whether the build base itself,
  or a folder above it,
  is a mount point no file system is mounted at
  (`src/lean_rustup_toolchains/pins/pin_sources.rs:322`,
  the question `absent_file_system_at`),
  and whether the folder the ledgers live in,
  `<base>/toolchain`,
  may be such a mount point (`:355`);
- whether the workspace a tree's ledger names is gone (`src/lean_idle_trees/tree_qualification.rs:206`),
  and whether the source a dependency file lists is gone (`:227`);
- the same two questions in the line a retired toolchain prints (`:156` and `:170`);
- whether a removal that rests on a gone lead counts as one (`src/lean_idle_trees.rs:326`);
- whether a tree's record that names a workspace inside it stays a guard (`src/lean_idle_trees/workspace_guards.rs:93`);
- whether a lead a tree's dependency information lists keeps the tree
  (`src/lean_build_trees.rs:495`,
  and the same question for a relative prerequisite,
  `src/lean_build_trees/dependency_information.rs:205`).

The answer that decides this issue is one arm of the rule
(`src/lean_mounts/absence.rs:378`):

> if readings.mounted.spellings().named_point(&folder).is_some() {
>     return Absence::Gone;

and its twin inside the walk over the folders above a path,
which steps over a folder the table names as mounted
(`src/lean_mounts/the_walk_over_the_folders_above_a_path.rs:163`):

> if mounted_names.named_point(above).is_some() {
>     continue;

Both are the question whether a file system is mounted at a folder,
answered from a reading taken when the pass started.

The one other reader of `/proc/self/mountinfo` is not this table:
`recording_of` (`src/lean_age_record.rs:175`) reads the file itself for each question about whether a
read is recorded on the file system a path sits on,
and it reads it at the moment it asks,
so it is not part of this finding.

## Step 2: the state built on the rented machine, and the pass on `main`

Not run yet.

## Step 3: the control in the crate's own suite

Not written yet.

## Step 4: the ways, what each costs, and the way built

Not measured yet.

## Step 5: the pins and the base question, and the window left

Not written yet.

## Step 6: the words

Not corrected yet.

## Step 7: the rented run after the mend

Not run yet.

## What was run

Not run yet.

## What was not verified, what the brief did not decide, and what was not run

Not written yet.
