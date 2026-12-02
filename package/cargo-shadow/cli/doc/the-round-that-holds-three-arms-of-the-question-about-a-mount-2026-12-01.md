# The round that holds three arms of the question about a mount

Status:
**unapproved and non-final**.
Written by the round that answers issue 6857,
the three arms of `ask_the_kernel` that no control reached;
the owner declares completion.

## What this round answers

Issue 6857:
`ask_the_kernel`
(`src/lean_mounts/is_a_file_system_mounted_there_now.rs`,
merge `37170653dd`,
issue 6842),
decides whether a folder the mount table named still has a file system mounted at it.
Three of its arms decide between keeping a tree and removing it,
and no control reached them:
every refusal of `statx` other than `ENOENT`;
a kernel or file system whose `stx_attributes_mask` does not report the mount-root attribute;
and what the lookup's `AT_NO_AUTOMOUNT` makes of an automount point.
The controls the crate had hand the process a whole answer
(`install_the_answer_about_mounts_now`),
so they stop before the function's own decisions.

Done means,
as the issue words it:

- the decision over what `statx` returned is reachable by a control without a kernel of another age,
  and each of the two "cannot be asked" arms has a control that is red with the arm's answer changed and green with it back;
- the refusal arm is also shown once with a real folder this account may not search,
  in a fixture of the test's own;
- what an automount point answers is established from the kernel's source at a named version or on a rented machine with a real automount,
  and a control or a sentence says which of the two it rests on;
- no behaviour changes,
  and the README and `doc/the-file-system-that-left-during-a-pass-2026-12-01.md` say which arms are held and by what.

This page is the round's report,
one section per step of the brief.
Every claim on it about behaviour says what it rests on:
a real invocation on the rented machine,
the kernel's own source,
or a control of the crate.

## Step 1: what each arm answers, and what a pass does with the tree

`ask_the_kernel` put one `statx` of one folder
(`:202` at the merge this round started from),
and turned that answer into `MountedNow`,
which has two words.
`Mounted` means a file system is mounted there now,
or the question could not be answered and the reading stands.
`NotMounted` means the kernel answered that the folder is not the root of any mount now.
Nothing else of the kernel's answer was read.

The three arms this round holds,
each copied from that file at the merge this round started from:

- the refusal arm
  (`:226`),
  `Err(_) => return MountedNow::Mounted`:
  every refusal other than `ENOENT` answers `Mounted`.
  The comment names the two a reader meets:
  a kernel before `statx` (`ENOSYS`) and a folder this account may not search (`EACCES`).
- the mask arm
  (`:237` to `:242`),
  `if !found.stx_attributes_mask.contains(StatxAttributes::MOUNT_ROOT) { return MountedNow::Mounted; }`:
  a kernel or a file system that does not report the attribute at all answers `Mounted`,
  because a kernel that cannot say "not a mount root" must not be read as having said it.
- the automount arm
  (`:202`),
  the lookup's `AT_NO_AUTOMOUNT`:
  the question neither triggers an automount nor answers about what a trigger would mount.

What a pass then does with a tree whose workspace is below that folder,
read from the source:

- the rule asks the question about the deepest folder the mount table named at or above the path
  (`src/lean_mounts/absence.rs:421`),
  and the walk asks it about every folder above a path it passes over
  (`src/lean_mounts/the_walk_over_the_folders_above_a_path.rs:285`).
- `Mounted` means the table's reading stands.
  In the rule that is `Absence::Gone` for the absent path
  (`src/lean_mounts/absence.rs:446`),
  unless the line of a bind mount,
  the register or the record names a folder at or above it.
  In the walk it is `continue`
  (`src/lean_mounts/the_walk_over_the_folders_above_a_path.rs:310`),
  so the folder counts as a mounted file system and the walk goes on above it.
- `Absence::Gone` is the qualification
  (`src/lean_idle_trees/tree_qualification.rs:219` to `:221`),
  whose reason reads "its workspace <path> is gone",
  and the tree goes when its last activity is older than `TREE_IDLE_SECONDS`,
  seven days
  (`src/lean_policy.rs:81`),
  through `src/lean_idle_trees/qualified_tree_removal.rs`.

So each of the three arms,
answering `Mounted`,
makes a workspace that is missing below that folder read as a live file system's missing entry,
and the tree whose ledger names it is removed at the seven-day bar.
The three are one answer by three roads,
and none of the three is a keep of its own:
they are the state the pass had before the question was added,
which is the state this round keeps.

## Step 2: the shape that makes the decision reachable

The one call into the kernel stays one call and stays where it was,
in `ask_the_kernel`
(`src/lean_mounts/is_a_file_system_mounted_there_now.rs:328`,
`statx(CWD, folder, the_flags_the_lookup_is_made_with(), StatxFlags::empty())`),
and every decision over what it returned stands in a function a control hands a value to.
The file names `statx` on six lines:
that call,
and five comment lines
(`rg -n 'statx\(' src/lean_mounts/is_a_file_system_mounted_there_now.rs`).

- `fn the_answer_about_what_the_kernel_answered(what_the_kernel_answered: Result<Statx, Errno>) -> MountedNow`
  (`:234`),
  which takes the whole return value of `statx`.
  It decides the folder that is not there
  (`:259`,
  `Err(Errno::NOENT) => return MountedNow::NotMounted`),
  the refusal arm
  (`:268`,
  `Err(_) => return MountedNow::Mounted`),
  and hands an answer to the function below.
- `fn the_answer_about_the_attributes(answered: &Statx) -> MountedNow`
  (`:188`),
  which takes the two attributes.
  It decides the mask arm and the attribute itself
  (`:198` to `:204` and `:211` to `:216`).
- `fn the_flags_the_lookup_is_made_with() -> AtFlags`
  (`:293`,
  `return AtFlags::NO_AUTOMOUNT;`),
  which is the whole of what this file says about an automount point,
  so a control holds that word and fails when a later hand drops it.

The mask arm is reached without a kernel of another age:
a control asks this machine's kernel about a folder it made,
clears that answer's mask
(`StatxAttributes::empty()`),
and hands the answer to the decision,
which is exactly what a kernel before Linux 5.8 reports.
The refusal arm is reached by handing the decision an `Err`,
and the real folder of step 4 is what keeps that handed-in `Err` in step with the kernel's own refusal.

The file's own module doc says which arms are held and by what,
in the same words the README and the page of step 6 use.

## Step 3: the controls, red then green

Seven controls are added to `src/lean_mounts/is_a_file_system_mounted_there_now_tests.rs`,
beside the four the question already had:

- `a_kernel_before_the_extended_stat_leaves_the_reading_of_the_table_standing`
  (`:128`),
  handed `Err(Errno::NOSYS)`,
  which is `ENOSYS`;
- `a_refusal_other_than_a_folder_that_is_not_there_leaves_the_reading_of_the_table_standing`
  (`:144`),
  handed `Err(Errno::ACCESS)`,
  which is `EACCES`;
- `a_folder_that_is_not_there_answers_that_no_file_system_is_mounted`
  (`:160`),
  handed `Err(Errno::NOENT)`,
  the one refusal that overturns a reading;
- `a_kernel_that_does_not_report_the_mount_root_attribute_leaves_the_reading_standing`
  (`:176`),
  handed a real answer whose mask is cleared,
  which is what a kernel before Linux 5.8 reports;
- `a_kernel_that_reports_the_mount_root_attribute_answers_that_no_file_system_is_mounted_at_an_ordinary_folder`
  (`:198`),
  handed a real answer unchanged,
  and the control that shows the decision can answer the other way;
- `the_lookup_is_made_with_the_automount_flag_and_no_other_flag`
  (`:223`),
  which holds `AtFlags::NO_AUTOMOUNT`;
- `a_folder_this_account_may_not_search_leaves_the_reading_of_the_table_standing`
  (`:239`),
  the one real folder,
  which step 4 reports.

All of them run on the rented machine,
and the crate is compiled there;
nothing of this crate was built for these runs on the workstation.

The red state is commit `f6b0c8c7ea`,
which answers the other way in the three arms:
the refusal arm and the mask arm answer `NotMounted`,
and the flags of the lookup are `AtFlags::empty()`.
The run is kept whole in `keep/rented-machine-red-the-three-arms-changed.log`,
whose own `Compiling monochromatic-cargo-shadow` line shows the crate was built after those changes,
and it ends `11 tests run: 6 passed, 5 failed`.
The five failures,
each copied from that log:

- `a_kernel_before_the_extended_stat_leaves_the_reading_of_the_table_standing`,
  `left: NotMounted` and `right: Mounted`;
- `a_refusal_other_than_a_folder_that_is_not_there_leaves_the_reading_of_the_table_standing`,
  `left: NotMounted` and `right: Mounted`;
- `a_kernel_that_does_not_report_the_mount_root_attribute_leaves_the_reading_standing`,
  `left: NotMounted` and `right: Mounted`;
- `a_folder_this_account_may_not_search_leaves_the_reading_of_the_table_standing`,
  `left: NotMounted` and `right: Mounted`;
- `the_lookup_is_made_with_the_automount_flag_and_no_other_flag`,
  `left: AtFlags(0x0)` and `right: AtFlags(NO_AUTOMOUNT)`.

The green state is commit `3328dc9866`,
the commit that puts each arm back to the answer it gives on main,
and its run is `keep/rented-machine-green-the-arms-back.log`:
`11 tests run: 11 passed`,
with the crate compiled in that same run.
A second green run of the same eleven,
after the mend of step 4,
is `keep/rented-machine-green-after-the-skip-return.log`:
`11 tests run: 11 passed`.
The eleven before the red state,
which is the tree of step 2 with its controls,
is `keep/rented-machine-module-debug-1.log`.

## Step 4: the refusal arm with a real folder

The seventh control makes a folder of mode 0o000 under the crate's scratch folder,
asks the real kernel about a path below it,
and expects `Mounted`.
As this machine's account that is the real refusal:
`keep/statx-probe.c` asks the same folder and is answered `Permission denied`,
which is `EACCES`
(section 5 of `keep/rented-machine-the-automount-probe.log`).
The control is green in the green run and red in the red one,
so it holds the arm and not merely the code.

A test run as root is the other case,
and both halves were run on the rented machine:

- root holds `CAP_DAC_OVERRIDE`,
  so mode 0o000 denies it nothing:
  `fs::read_dir` of the fixture answers,
  and the probe asks the same folder as root and is answered `No such file or directory`,
  which is `ENOENT`,
  so the function answers `NotMounted` there and the arm answers nothing.
- so the control asks the fixture whether this account may search it,
  and when it may it takes the crate's own skip:
  run as root without the variable the control fails naming that reason
  (`keep/rented-machine-root-refusal-fixture-as-root.log`,
  status 101),
  and with `CARGO_SHADOW_ALLOW_SKIPS=1` it prints the skip and passes
  (`keep/rented-machine-root-refusal-fixture-with-the-skip-variable.log`,
  status 0,
  the line `skipped: this account may search a folder of mode 0o000, as a test run as root does, ...`).

The first of those two root runs found a defect in the control,
which is what the runs were for:
`skip_or_fail` prints its line and returns,
and the assertion after it then ran against the answer only a root account can produce,
so the control failed even with the variable set.
Commit `5d892c7344` adds the missing `return;`,
which is how every other caller of `skip_or_fail` in this crate ends its skip,
and the run above is the one after that mend.

## Step 5: what an automount point answers

The sentence this round adds:
an automount point answers that a file system is mounted at it,
so the table's reading stands there and a pass decides nothing on that arm's account.

What that rests on:
a real automount point on the rented machine this round made,
and the kernel's own source at the version that machine ran.
The machine ran `7.0.0-28-generic`,
an Ubuntu 26.04 image on an OVHcloud `b3-8-flex`,
and the automount point is a systemd `.automount` unit over a 32 MiB ext4 image.
It is made and taken down by `keep/the-automount-probe.sh`,
and the whole output is `keep/rented-machine-the-automount-probe.log`.
The question is the crate's own,
asked by `keep/statx-probe.c`,
which prints the two attributes and the mask around one `statx` of one path.

Four things that log holds,
in the order it prints them:

- `AT_NO_AUTOMOUNT` at the automount point:
  `/mnt/am | flags=AT_NO_AUTOMOUNT | MOUNT_ROOT=yes AUTOMOUNT=no | mask reports MOUNT_ROOT=yes AUTOMOUNT=yes`,
  and the mount table holds one line for `/mnt/am`,
  the `autofs` one,
  both before and after the question.
  That is the crate's own call,
  the mask reports the bit and the attribute is set,
  so the crate answers `Mounted` and mounts nothing.
- the positive control:
  the same point asked with no flag at all,
  the answer is still `MOUNT_ROOT=yes`,
  and the mount table gains a second line at `/mnt/am`,
  `ext4 /dev/loop0`.
  So the flag is what keeps the question from mounting anything,
  and this probe is proven able to show the difference.
- the point put back to a bare one by restarting the automount unit,
  and then `AT_NO_AUTOMOUNT` at a path below it:
  refused `No such file or directory`,
  and the mount table gains the `ext4` line.
  So the flag covers the last component only,
  and a lookup below an automount point still triggers it.
  The question of this file is asked about folders the mount table names,
  never about a folder below one,
  and the pass's other reads of a workspace below such a point are lookups below it,
  which is a limit this round states rather than closes.
- section 5 of the same log is the refused real folder of step 4,
  as this account and as root.

The kernel's source at v7.0,
the version that machine ran:

- `statx_lookup_flags` (`fs/stat.c:284` to `:294`) adds `LOOKUP_AUTOMOUNT` only when `AT_NO_AUTOMOUNT` is absent
  (`fs/stat.c:290` to `:291`);
- `vfs_statx_path` sets `STATX_ATTR_MOUNT_ROOT` when `path_mounted(path)`
  (`fs/stat.c:311` to `:312`),
  and always reports that attribute in the mask
  (`fs/stat.c:313`);
- `path_mounted` is `path->mnt->mnt_root == path->dentry`
  (`fs/internal.h:351` to `:354`),
  and an autofs mount's root is the automount point itself,
  so the attribute is set for it;
- `follow_automount` returns `-EISDIR` for a lookup whose flags hold none of `LOOKUP_PARENT`,
  `LOOKUP_DIRECTORY`,
  `LOOKUP_OPEN`,
  `LOOKUP_CREATE`
  and `LOOKUP_AUTOMOUNT`
  (`fs/namei.c:1548` to `:1551`),
  and its own comment says it will not mount for a stat unless the name ends with a slash;
  `__traverse_mounts` calls it only for a dentry that needs an automount
  (`fs/namei.c:1609` to `:1613`),
  and turns `-EISDIR` into the path it was called with
  (`fs/namei.c:1619` to `:1620`).

The mask arm's "a kernel before Linux 5.8" is measured the same way,
and it is not an estimate:
`fs/stat.c` of v5.7 names no mount-root attribute at all,
and v5.8's sets it at `:210` and reports it in the mask at `:211`.

Held by a control where a control can hold it:
the flag,
by `the_lookup_is_made_with_the_automount_flag_and_no_other_flag`,
which is red with the flag dropped;
and the answer the attribute gives at such a point,
by the two controls over a handed-in answer.
What no control holds is the automount point itself:
a control may not mount anything,
so that part rests on the measurement and the source,
not on a control.

## Step 6: the sentences

- `README.md`,
  the mount rule:
  a paragraph now names the three arms,
  says what each answers,
  says that the two "cannot be asked" arms are held by one control each over a handed-in answer and that the refusal is also held by a real folder of the test's own,
  and says that an automount point answers `Mounted` because `AT_NO_AUTOMOUNT` leaves the lookup at the automount's own mount.
- `doc/the-file-system-that-left-during-a-pass-2026-12-01.md`:
  step 3 said the witness had four controls and that the mask arm and the automount arm had none.
  It now says which controls hold which arm,
  and the two bullets of "What was not verified" that said the mask arm was asserted by no control and the automount arm had no control are gone,
  in the words of what was measured.
- `src/lean_mounts/is_a_file_system_mounted_there_now.rs`,
  the module doc:
  the arms are named as held by the tests of this file,
  and the lookup's flag is named as held too.
- `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`:
  its bullet on `statx(2)` said the mount-root attribute came in Linux 6.11.
  It came in 5.8,
  which is what `fs/stat.c` of v5.7 and v5.8 show,
  and the bullet now says 5.8.

## What was run

On the rented machine,
whose name is `<the machine this round made>`:

- `cargo check` of the crate,
  which is the package's `lint` task's own words
  (`keep/rented-machine-check-1.log`,
  status 0);
- `cargo check --all-targets`
  (`keep/rented-machine-check-2.log` and `keep/rented-machine-check-3.log`,
  the first of which failed on a fixture file the tree did not carry and is kept whole for that);
- `cargo nextest run --no-fail-fast is_a_file_system_mounted_there_now` five times,
  which are the module runs of step 3 and step 4;
- `keep/the-automount-probe.sh` and `keep/statx-probe.c`,
  which are step 5;
- `keep/run-the-refusal-control-as-root.sh`,
  which is step 4's root runs.

On the workstation,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with a memory cap,
a CPU quota,
`TasksMax`,
`IOWeight` and a runtime bound:

- `mise run //package/cargo-shadow/cli:lint`
  (`cargo check`),
  `Finished` in 6.10 s,
  status 0;
- `mise run //package/cargo-shadow/cli:lint:clippy`
  (`cargo clippy --release --all-targets -- --deny warnings`),
  `Finished` in 11.58 s,
  status 0;
- `mise run //package/cargo-shadow/cli:test`
  (`cargo nextest run --release`),
  whose totals and names are the lines below.

## What was not verified, what the brief did not decide, and what was not run

Not verified:

- a real pass meeting any of the three arms on this account's own build folders:
  the states are built in the suite and on the rented machine,
  and no `cargo-shadow lean run` was pointed at this account's folders;
- what a kernel before Linux 5.8 answers:
  no such kernel was run,
  and the arm is shown by a control over a handed-in answer and by the source of v5.7 and v5.8;
- a lookup below an automount point as this crate makes it:
  the probe shows it triggers the automount,
  and this round states that limit rather than closing it;
- the whole suite twice as a stability check:
  the two full runs are one before and one after the last merge of `origin/main`,
  not a repetition of one tree.

Chosen by this round,
with the way not taken:

- the decision is split into two functions over a whole return value and over the two attributes,
  rather than one function that takes a small struct the control fills.
  The way not taken costs one more concept,
  a type of this file that stands for part of another crate's answer,
  and it buys nothing the rustix answer does not already carry,
  because the two fields a control changes are `pub`.
- the automount arm is held by a control over the flags rather than by a control that builds an automount point.
  The way not taken is a control that mounts nothing but asks a real automount point,
  which no control may build,
  since a control of this crate mounts nothing and this machine mounts nothing at all.

Not run:

- no editor,
  no `cargo-shadow lean run` against this account's own build folders,
  and no service or timer of the cleanup started,
  stopped or enabled;
- nothing mounted on the workstation,
  no ZFS command,
  no `sudo` on the workstation;
- no release of this crate,
  and the owner declares completion.
