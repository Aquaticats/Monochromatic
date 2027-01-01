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

The base this round works on is commit `34b8f2cb9f` of `main`,
and the branch was merged with `origin/main` twice while it ran,
the last time at `611b904676`,
whose checks are the green run below.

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
(`src/lean_mounts.rs:499`) by `table()` (`src/lean_mounts.rs:502`,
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

The machine was `vk-6842-r1`,
an OVHcloud `b3-8-flex` (2 vCPUs,
8 GiB,
Ubuntu,
kernel `7.0.0-28-generic`),
rented for this round and destroyed by it at 2026-12-01T16:12:34-05:00,
with one account that may mount through `sudo`,
as a workstation of this repository may not.
The listing answered `no VM begins this round's prefix` after the destroy,
and it answered that before this page's last sentence was written.
Nothing was built or compiled for this crate on the workstation.

The state,
built by `keep/mount-state-pass.sh` (the script is kept whole in the round's `keep/` folder):

- a 128 MiB file at `<world>/disk.img`,
  `mkfs.ext4` on it,
  attached with `losetup` and mounted at `<world>/data`,
  and a workspace folder `<world>/data/ws` inside it
  (`mountpoint` said it is a mountpoint,
  `findmnt --target` said `ext4`);
- a build base `<world>/base` of 4,000 trees,
  each `<shard>/<key>` with a `debug` profile,
  the build lock,
  a unit and times 10 days old
  (the aged shape the crate's own tests make,
  by `touch --date='10 days ago'`);
- the base's last tree in the pass's own order,
  `<base>/ff/00000000067932`,
  whose ledger names `<world>/data/ws`;
- a world the pass reads:
  `CARGO_HOME/config.toml` naming the base,
  an empty `rustup/settings.toml`,
  a checkout,
  and stand-ins named `cargo`,
  `rustup`,
  `podman`,
  `systemctl` and `systemd-run` on `PATH`.

How the pass was held between its first read of the mount table and its look at the tree:
the pass was started with `--only trees`,
its own record `$XDG_STATE_HOME/cargo-shadow/lean-mount-points` was waited for,
and that file proves the pass read the table
(it is written by `remember_what_is_mounted`,
which runs after `list_checkouts` has read the table,
`src/lean_run.rs:255`).
The record named `<world>/data`.
Then `kill -STOP` on the pass's own process number,
the file system was unmounted,
and `kill -CONT` resumed it;
the tree is the last in the pass's order
(`trees_in_order` sorts the paths),
so the pass had not reached it yet.
No loop burned a processor:
the wait was 20 ms polls of one file for at most 30 s.

What the unmount left,
as the script printed it:

- `<world>/data is not a mountpoint`;
- the mount table held no line for it (`0`);
- the bare mount point was still a folder and held no entry;
- the workspace answered `No such file or directory`.

The pass on `main` (commit `34b8f2cb9f`,
built in the guest with `cargo build --release`):

- `cargo-shadow lean: removed tree <world>/base/ff/00000000067932 (device 2049 inode 1034662): its workspace <world>/data/ws is gone; idle for 864000 s, longer than 604800 s; ...`
- `idle trees: 4001 of 4001 trees judged; removed 1 ...; kept 4000; skipped 0`
- the reason the pass gave for that tree,
  asked with `--why-tree`:
  `removed: its workspace <world>/data/ws is gone; idle for 864000 s, longer than 604800 s`
- `GONE: <world>/base/ff/00000000067932 was removed`

The whole output is kept in `keep/step-2-the-state-on-main-with-the-unchanged-build.log`
(78 lines,
the script's own lines and the pass's),
and the mend's run of the same script is `keep/step-7-the-state-with-the-mend.log`.

One earlier attempt of this state is recorded because it failed:
the first run of the script called `losetup` and `mount` without `sudo`,
so nothing was mounted and the script refused its own state
(`the record does NOT name .../data, so this state was not built`).
The script now calls both through `sudo` and checks `mountpoint` before the pass begins.

## Step 3: the control in the crate's own suite

The table's reader can be handed a reading,
as `crate::lean_mounts::install` hands one in,
and the one question this round adds can be handed an answer the same way
(`install_the_answer_about_mounts_now`).
So the state is built in the suite with no mount at all:
a folder under the crate's scratch folder stands where the file system was,
and the answer "no file system is mounted at it now" is handed in.

The controls,
red before the mend and green after it:

- `lean_mounts_tests::a_folder_the_table_named_and_no_file_system_is_mounted_at_now_keeps_the_absence_under_it`
- `lean_mounts_tests::a_mount_point_the_table_named_several_folders_above_the_workspace_keeps_the_absence_under_it`
- `lean_mounts_tests::the_base_a_mount_table_named_and_no_file_system_is_mounted_at_now_is_kept`
- `lean_idle_trees_tests::a_tree_whose_workspace_is_under_a_file_system_that_left_since_the_pass_started_is_kept`

The controls that must not move,
green before the mend and after it:

- `lean_mounts_tests::a_folder_a_file_system_is_mounted_at_now_is_still_a_folder_a_workspace_was_deleted_from`
- `lean_idle_trees_tests::a_tree_whose_workspace_is_gone_under_a_file_system_mounted_now_is_still_removed`

The red run of the three rule controls is kept whole in
`keep/cargo-shadow-tests-red-rule-controls-2026-12-01T14:06:09-05:00.log`,
and the red run of the tree control is kept in
`keep/cargo-shadow-tests-red-tree-control-2026-12-01T14:06:20-05:00.log`;
each failure reads `left: Gone` against the answer the state needs,
and the tree control's run prints the pass's own line:
`removed tree ... its workspace ... is gone`.
The red state is commit `4ee2588f2a` and the mend is commit `fd537377ca`.

The witness the question itself rests on has eleven controls of its own
(`is_a_file_system_mounted_there_now_tests`):
four this round added,
and seven the round of issue 6857 added,
which holds the three arms no control reached before it.
`/proc` answers mounted,
an ordinary folder under the crate's scratch folder answers not mounted,
a folder that is not there answers not mounted,
and a control can hand in the folders a file system is mounted at now.
The first three ask the real kernel,
so they are the controls here that depend on the mounts of the machine they run on,
and `/proc` is a mount root on every Linux the suite runs on.
The seven the round of issue 6857 added hand the decision a value and need no kernel of another age:
an `ENOSYS` refusal and an `EACCES` refusal answer mounted,
a missing folder answers not mounted,
an answer whose mask reports no mount-root attribute answers mounted,
an ordinary folder on this machine's kernel answers not mounted,
and the flags of the lookup are `AT_NO_AUTOMOUNT`,
which is what keeps the question from following an automount point.
The seventh asks about a real folder of mode 0o000 below which this account may not search,
and it takes the crate's skip where the account it runs as may search such a folder,
which root does.
The round's page says which arm each control holds and what the measurement of the automount arm rests on
(`doc/the-round-that-holds-three-arms-of-the-question-about-a-mount-2026-12-01.md`).

## Step 4: the ways, what each costs, and the way built

The three ways were built and run on the rented machine,
in alternation in the same round,
over one build base of a stated shape,
and each was built from this branch with `cargo build --release` in the guest.

### W-A: read the mount table file again for every question

`keep/w1-a-second-read-of-the-mount-table-for-every-question.patch`:
the question "is a file system mounted at this folder now" reads `/proc/self/mountinfo` whole and folds it again,
then looks for the folder among the mount points.
The mended rule and the walk are unchanged from this round's mend:
only the source of the answer changes.

Cost,
measured in five rounds with the arms alternating inside each round,
over a build base of 40,000 trees
(`keep/the-qualification-of-40,000-trees-timed.tsv`,
`keep/measure-the-qualification-of-40000-trees.log`),
a dry `lean run --only trees` whose 40,000 trees all name live workspaces,
so the arm is asked about every tree and removes nothing:

- unchanged build:
  wall 4.480 s to 4.589 s,
  median 4.537 s;
- W-A:
  wall 8.967 s to 9.178 s,
  median 9.131 s;
- paired ratio,
  round by round:
  **median 2.0000,
  range 1.9764 to 2.0382**.

So it costs a whole second pass's worth of time:
the table is one line per mount point and this machine holds 27,
and reading it is 4,000 times two questions for 4,000 kept trees.
It also divides the answer in two:
the reading in memory and the file disagree from the moment of the first unmount,
so a pass asks two different tables about two trees in the same second,
which is the state this round exists to end.
Disqualified by the cost and by that inconsistency.

### W-B: ask the table again just before each removal

`keep/w2-ask-the-table-again-before-each-removal.patch`:
`collect_idle_trees` reads a fresh `MountTable::real()` for the tree's workspace immediately before `collect_one`,
and keeps the tree when that answer is not `Gone`.

Cost,
measured in three rounds over a base of 400 trees that all qualify for removal,
so every tree pays the extra reading
(`keep/measure-the-removals-and-the-statx-counts.log`):

- unchanged build:
  2.679 s,
  2.715 s,
  2.855 s;
- W-B:
  2.604 s,
  2.980 s,
  2.821 s;
- paired ratio:
  **median 0.988,
  range 0.972 to 1.098**,
  which is inside this machine's own round-to-round spread for this workload,
  so the cost of 400 extra reads of the three files is not measurable here.

What disqualifies it is what it does not answer:
it keeps the tree only at the last moment,
after the pass has already counted it as judged on a gone workspace and printed the line that says the workspace is gone,
so the reason a person reads is a second fact contradicting the first;
and it answers nothing for the pins or for the base question,
because the toolchains pass runs before the trees pass
(`RUN_ORDER` in `src/lean_run/mechanisms_and_options.rs`) and retires a nightly long before any tree is judged.
Its own shape also carries a second cost that this measurement does not show:
it re-reads the record and the register with the table,
and its window is no narrower than the mend's,
because the locks,
the second activity read and the process scan still stand between its look and the rename.

Measured on the rented machine,
the pins state of step 5 keeps its nightly on `main` only when the file system stays mounted,
and W-B would not change that at all.

### W-C, built: ask the kernel whether the folder is the root of a mount now

`src/lean_mounts/is_a_file_system_mounted_there_now.rs`,
one `statx` of one path and the attribute `STATX_ATTR_MOUNT_ROOT`
(`statx(2)`,
since Linux 5.8),
asked in the two places the mounted reading decided:
the arm of the rule that answered `Gone` for the folder that held a missing path,
and the walk that stepped over a folder the table named.

Cost,
measured in the same five rounds and on the same base as W-A
(`keep/the-qualification-of-40,000-trees-timed.tsv`):

- unchanged build:
  wall 4.480 s to 4.589 s,
  median 4.537 s;
- W-C:
  wall 4.606 s to 4.704 s,
  median 4.610 s;
- paired ratio,
  round by round:
  **median 1.0251,
  range 1.0152 to 1.0296**.

The call count,
from `strace -c -f -e trace=statx` over a dry pass on the 4,001-tree world
(`keep/measure-the-removals-and-the-statx-counts.log`):

- unchanged build:
  92,173 `statx` calls,
  the traced process 0.611537 s;
- W-C:
  100,190 calls,
  0.665903 s,
  so 8,017 extra calls,
  which is the two questions per judged tree the rule asks,
  and one syscall each rather than one file read.

Why this is the way built:
it costs a fortieth of W-A,
it answers the same question at the same moment for the tree,
the pins and the base,
and it keeps the fold work the alpha.30 round removed
(`a_reading_prepared_for_the_match`),
because the table is still read once and only the two questions that could turn a keep into a removal consult the kernel.
The alternative within W-C,
comparing the folder's `st_dev` with its parent's,
was not built:
it answers "a file system begins here" for a bind mount of the same file system too,
so it would change what a bind mount answers,
which issue 6843 has its own round for.

## Step 5: the pins and the base question, and the window left

The same reading answers three questions before any removal is decided
(`src/lean_rustup_toolchains/pins/pin_sources.rs`):
whether a checkout a ledger leads to is gone (`:209`),
whether the build base itself,
or a folder above it,
is a mount point no file system is mounted at now
(`:322`,
through `absent_file_system_at`),
and whether the folder the ledgers live in may be such a mount point (`:355`).
The toolchains pass then retires every dated nightly no pin file it read names
(`src/lean_run/mechanism_dispatch.rs`,
`run_toolchains`).

In the state of this issue,
with the build base itself on the file system that leaves,
before the mend:

- `absent_file_system_at(base)` answers nothing,
  because the table names the base as a mount point and the walk passes over a folder the table names;
- `absence_of(base/toolchain)` answers `Gone`,
  because the base is a mount point of the table and nothing answers below it;
- so no ledger under the base is read,
  the workspace whose `rust-toolchain.toml` names the nightly is never found,
  and the nightly is retired.

After the mend the same two questions answer `AFileSystemLeftSinceThePassStarted` about the base,
the pass says no ledger was read and that the file system left while the pass ran,
and every dated nightly is kept
(`the_base_a_mount_table_named_and_no_file_system_is_mounted_at_now_is_kept`).
That is the answer the second-pass read of `0.1.5-alpha.27` wrote the base question for
(Medium 1 of that read),
and the mend is what makes it fire when the base's file system left *during* the pass:
before it the mounted arm of the rule answered first.

### The same state, measured on the rented machine

`keep/pins-state-pass.sh` puts the base on the file system:
the base is the mounted folder,
a keyed tree inside it is `<base>/toolchain/nightly-2026-01-01/ab/<key>`,
and its ledger names a workspace outside the base that is there and whose `rust-toolchain.toml` names
`nightly-2026-01-01`,
which rustup has installed,
10 days old.
So the pin is reachable only through the ledger inside the base.
The pass is `--only toolchains --dry-run`,
and it is held between its first read of the table and its read of the base by 3,000 registered worktrees:
`pinned_by` reads every checkout before the base
(`src/lean_rustup_toolchains/pins.rs:616` then `:638`),
and the script unmounts when the pass prints its first line,
which is after `list_checkouts` read the table.
No processor is burned to make the gap:
the gap is the work the pass does between the two.

Three runs,
each kept whole:

- `main` (`34b8f2cb9f`),
  unmounted during the pass:
  `cargo-shadow lean: would retire toolchain nightly-2026-01-01-x86_64-unknown-linux-gnu (12288 bytes): no pin file this pass reads names it, no process names or uses it`,
  and `toolchains: 1 dated nightlies judged; would retire 1 (0.00 GiB)`;
  `keep/step-5-the-pins-and-the-base-on-the-unchanged-build.log`.
- this branch,
  the same state:
  `toolchains: 1 dated nightlies judged; would retire 0 (0.00 GiB); retirement frozen by 1 pin file(s) or ledger(s) this pass could not read`,
  with the line
  `kept ...: a pin file or a ledger this pass could not read may name any dated nightly, so every dated nightly is kept until that file is read: <world>/base: no ledger was read, so no pin file a ledger leads to was read: no entry answers at it, and the mount table this pass read named <world>/base as the mount point of a file system and none is mounted there now, so it left while the pass ran, ...`;
  `keep/step-5-the-pins-and-the-base-with-the-mend.log`.
- the control,
  `main` with the file system mounted for the whole pass:
  `kept nightly-2026-01-01-x86_64-unknown-linux-gnu: a pin file of a checkout, a workspace, a folder above either, or rustup's settings names it: nightly-2026-01-01, written in <world>/workspaces/a-live-workspace/rust-toolchain.toml`;
  `keep/step-5-the-control-the-file-system-mounted-throughout.log`.

The pass was a dry run,
so the toolchains pass says "would retire" and the nightly stays installed:
the removal is what a real pass would have made,
and nothing was removed in this world.
The control is what says the fixture is right:
with the file system there the pin is found through the base's ledger,
so the retirement on `main` in the state above is the pin being out of reach,
not a fixture that names nothing.

### The window that is left

The last look at the kernel is inside the rule,
at the moment a folder is asked about,
and the removal follows a whole protocol
(`src/lean_idle_trees/qualified_tree_removal.rs`):
the profile directories' locks are taken,
the tree's activity is read again,
every process is scanned,
the tree's identity is read,
and the tree is renamed into the trash.
A file system unmounted inside that window was still removed,
and nothing short of a look at the rename closes it,
which is what the round that answers issue 6856 built
(`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`):
a tree the rule qualifies carries the mount points its reason rests on,
and the removal asks the kernel about each of them as the last act before its rename.
What that leaves is the instant between that look and the rename,
which no lookup covers,
and one unmount reaches it:
an ordinary unmount is refused with `EBUSY` while any process holds a descriptor on the file system,
so the removal also holds one `O_PATH` descriptor on each of those mount points from before it takes the locks to after its
rename,
and a lazy unmount (`MNT_DETACH`) is the only way past both halves.

## Step 6: the words

- `src/lean_mounts.rs`,
  the doc comment over `use std::sync::OnceLock`:
  it said "The table cannot change under a process" and now says that the table is read once,
  that what changes is the file systems it names,
  that a pass may last five hours,
  and that every answer resting on a folder being a mount point asks the kernel again.
  The comment over `static TABLE` says the same in its own words.
- `src/lean_mounts/the_walk_over_the_folders_above_a_path.rs`,
  the module doc and the doc of the walk:
  a fact counts only when the kernel does not say a file system is mounted at the folder now,
  and a folder the table named and the kernel denies is the file system that left.
- `src/lean_mounts/absence.rs`,
  the module doc:
  the four facts are five,
  and the fifth is a folder the table named and the kernel says no file system is mounted at now;
  the pseudocode of the rule carries the question and the new fact.
- `README.md`,
  the mount rule:
  five facts,
  the third one is the kernel's answer about one folder,
  the fourth is the file system that left during the pass,
  and the section then says what the question costs and what window is left.
- `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
  "What the pass does":
  step three is the kernel's answer,
  its second half is the file system that left,
  and a paragraph names the finding,
  the cost and the window.

## Step 7: the rented run after the mend

The same script as step 2,
with a binary of this branch (`fd537377ca`,
built in the guest):

- `idle trees: 4001 of 4001 trees judged; removed 0 ...; kept 4001; skipped 0`
- the reason the pass gave for that tree,
  asked with `--why-tree`:
  `kept, because its workspace <world>/data/ws exists or cannot be shown to be gone: no entry answers at it, and the mount table this pass read named <world>/data as the mount point of a file system and none is mounted there now, so it left while the pass ran, so ...: mount it and run again: the next pass reads the mount table when it starts, and the tree whose workspace it holds is judged then`
- `KEPT: <world>/base/ff/00000000067932 is there`

Kept whole in `keep/step-7-the-state-with-the-mend.log` (75 lines).

## What was run

On the workstation,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with a memory cap,
a CPU quota,
`TasksMax` of 1,024 or 2,048 and a runtime bound:

- `mise run //package/cargo-shadow/cli:lint` (`cargo check`),
  `Finished` in 1.06 s after the merge of `origin/main`,
  status 0;
- `mise run //package/cargo-shadow/cli:lint:clippy`
  (`cargo clippy --release --all-targets -- --deny warnings`),
  `Finished` in 4.78 s,
  status 0;
- `mise run //package/cargo-shadow/cli:test`
  (`cargo nextest run --release`):
  **`1392 tests run: 1392 passed, 28 skipped`** in 109.652 s,
  status 0,
  run once more after the second merge of `origin/main` (commit `611b904676`):
  check status 0,
  clippy status 0,
  `1392 tests run: 1392 passed, 28 skipped` in 108.647 s,
  status 0,
  kept as `keep/check-clippy-and-the-whole-suite-after-the-second-merge-2026-12-01T161357.log`,
  and the run's whole output is `keep/check-clippy-and-the-whole-suite-after-the-merge-2026-12-01T155552.log`.
  The names read from that output,
  for the controls this round added:
  `lean_mounts::is_a_file_system_mounted_there_now::is_a_file_system_mounted_there_now_tests::the_kernel_answers_that_a_file_system_is_mounted_at_a_folder_this_machine_has_mounted`,
  `...::the_kernel_answers_that_no_file_system_is_mounted_at_an_ordinary_folder`,
  `...::the_kernel_answers_that_no_file_system_is_mounted_at_a_folder_that_is_not_there`,
  `...::a_control_hands_in_the_folders_a_file_system_is_mounted_at_now`,
  `lean_mounts::lean_mounts_tests::a_folder_the_table_named_and_no_file_system_is_mounted_at_now_keeps_the_absence_under_it`,
  `lean_mounts::lean_mounts_tests::a_mount_point_the_table_named_several_folders_above_the_workspace_keeps_the_absence_under_it`,
  `lean_mounts::lean_mounts_tests::the_base_a_mount_table_named_and_no_file_system_is_mounted_at_now_is_kept`,
  `lean_mounts::lean_mounts_tests::a_folder_a_file_system_is_mounted_at_now_is_still_a_folder_a_workspace_was_deleted_from`,
  `lean_idle_trees::lean_idle_trees_tests::a_tree_whose_workspace_is_under_a_file_system_that_left_since_the_pass_started_is_kept`,
  `lean_idle_trees::lean_idle_trees_tests::a_tree_whose_workspace_is_gone_under_a_file_system_mounted_now_is_still_removed`.

An earlier run of the same suite on the tree before the merge was
`1383 tests run: 1383 passed, 28 skipped` in 109.530 s;
the two runs differ by the nine tests `origin/main` added.

On the rented machine:

- `cargo build --release` of `34b8f2cb9f` (the unchanged build) in 52.51 s,
  and of this branch in 29.57 s,
  and of the two other ways of asking in 29.29 s and 29.30 s each;
- `keep/mount-state-pass.sh` twice (the unchanged build and this branch) and `keep/pins-state-pass.sh` three times;
- `keep/measure-a-pass.sh` over 40,000 trees,
  fifteen passes in five rounds;
- `keep/measure-a-removing-pass.sh` over 400 removed trees,
  six passes in three rounds;
- `strace -c -f -e trace=statx` over one dry pass on the 4,001-tree world for each of two arms;
- one C probe of `statx`'s `STATX_ATTR_MOUNT_ROOT` around a real bind mount,
  kept as `keep/the-bind-mount-probe.log`:
  the source folder answers `MOUNT_ROOT=no`,
  the bind mount point answers `yes`,
  and after the unmount it answers `no` again.
  That is why nothing this round does changes what a bind mount answers:
  the table names a bind mount point and the kernel does too,
  so issue 6843's state is the state it was.

## What was not verified, what the brief did not decide, and what was not run

Not verified:

- that a real pass on a workstation of this account ever meets the state:
  the counts in issue 6842's comment are the coordinator's,
  and this round built the state rather than waiting for one;
- a kernel before Linux 5.8 was not run:
  the arm is held by a control over an answer of this machine's kernel with its mask cleared,
  which is what such a kernel reports,
  and by `fs/stat.c` of v5.7 and v5.8,
  not by a kernel of that age;
- the exact length of the window between the last look at the kernel and the rename:
  the protocol's steps were read,
  not timed;
- the answer at an automount point rests on a real automount point on a rented machine and on the source of the kernel it ran,
  not on a control,
  because a control may not mount anything:
  the flag the lookup passes is held by a control,
  and a lookup below an automount point still triggers it
  (`doc/the-round-that-holds-three-arms-of-the-question-about-a-mount-2026-12-01.md`,
  step 5);
- the whole suite twice in a row as a stability check:
  the two runs above are one before and one after the merge of `origin/main`,
  not a repetition of one tree.

Chosen by this round,
with the way not taken:

- the question is `statx` with `STATX_ATTR_MOUNT_ROOT`,
  not a second read of `/proc/self/mountinfo` (W-A:
  2.0000 times the unchanged pass,
  range 1.9764 to 2.0382) and not a second read before each removal
  (W-B:
  no measurable cost over 400 removals,
  range 0.972 to 1.098,
  but it answers nothing for the pins,
  the base,
  or the line a person reads);
- the answer is a fact of its own,
  `AFileSystemLeftSinceThePassStarted`,
  rather than reusing `APassSawItMounted`:
  the two say different things about who saw the file system,
  and the remedies differ (the record's line need not exist here);
- a kernel that cannot be asked leaves the reading standing rather than keeping everything:
  an older kernel would otherwise keep every absence under every mount point.
  What that costs is the state this issue names,
  on such a kernel,
  which is what it was before this change;
- the comparison with the folder's parent `st_dev` was not built,
  because it also answers "a file system begins here" for a bind mount of the same file system.

Not run:

- no editor,
  no `cargo-shadow lean run` against this account's own build folders,
  no service or timer of the cleanup started,
  stopped or enabled;
- nothing on the workstation mounted,
  no ZFS command,
  no `sudo` on the workstation;
- the release itself:
  this branch publishes no new alpha,
  and the owner declares completion.
