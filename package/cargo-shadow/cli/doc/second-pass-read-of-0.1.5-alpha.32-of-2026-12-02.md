Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-02 as the reader wrote it,
with the line breaks this repository's Markdown linter asks for and no other change;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

FINDINGS:
0 High,
1 Medium,
3 Low A second pass by Claude Sonnet,
which did not write the code;
unapproved and non-final.

VERDICT:
DOES NOT MEET THE BAR A second pass by a Claude model,
not an independent review;
unapproved and non-final

# Second-pass release read of `monochromatic-cargo-shadow` 0.1.5-alpha.32, against 0.1.5-alpha.31

Finished at 2026-12-02T04:17:46-05:00 (`date --iso-8601=seconds`).
Only the owner declares completion.
This is a second pass by a Claude model (Sonnet 5.5) on a release whose rounds were written and merged by agents of the same vendor.
It is not an independent review.

Tags read:
`monochromatic-cargo-shadow-v0.1.5-alpha.32` (`dbb4d3d9c6`) and `monochromatic-cargo-shadow-v0.1.5-alpha.31` (`103cf56d95`).
Both were exported with `git archive` into my scratch folder,
and every path below is relative to `package/cargo-shadow/cli` of the newer export.
Every line number is a line of the file as the newer tag holds it,
read from the export and never from a diff.
The one exception is a line of the alpha.31 read,
which I name as that read's own.

How I know each thing:
"Reasoned" means I read the source and traced it and ran nothing of the crate.
"Ran" means a command of mine,
in my scratch folder,
showed it.
"Fetched" means I read a source file of the Linux kernel or of systemd from GitHub's `master` or `main` branch into my scratch folder or the reply of the fetch tool.
Those are not the versions on this machine (kernel 7.3.6) and I say so where it matters.

Severity scale I used,
since the brief gives none:
High is a wrong removal that needs no fault,
or one fault,
in a state a real account can be in without doing anything unusual.
Medium is a wrong removal at one fault or none in a state that needs something unusual of the account,
or a sentence that would make a person act wrongly.
Low is a sentence that says more or less than the code does,
or a wrong removal at one fault in a state this account cannot be in.
The bar counts a wrong removal at no fault or one fault whatever its severity,
so the severity says how much a person should worry,
and the fault count says whether the verdict moves.

## The answer to the bar's question

The bar is a read that names no wrong removal that needs no fault or one fault.

This release does not meet it,
by two findings,
both reasoned from source and neither run:
M-1 (a mount of the same file system inside a claimed tree is walked into by the deletion) and L-1 (an automount point whose daemon is dead answers `Gone`).
Each needs exactly one fault.
Neither state has been met by a real run,
and this account is in neither (it has no mount inside any build tree,
and its only automount is `binfmt_misc`:
`findmnt` shows one `autofs` line,
at `/proc/sys/fs/binfmt_misc`).
M-1 loses something that cannot be made again if the bound folder is a person's own.
L-1 loses a build tree,
which a build makes again.
By the project's rules `SZ2` and `SZ3` M-1 earns the cheapest change that makes it safe and one control,
and L-1 earns one sentence where its users meet it.
The verdict follows the brief's definition,
which has no exception for a state this account is not in,
and the owner's own record kept that kind of state in the bar on 2026-11-29 ("Keep the bar,
ask less").

I found no wrong removal in the five rounds' own work:
the mend of H-1 of the alpha.31 read (issue 6878),
the mark's descriptor (6879),
the hold and the last look before the rename (6856),
the four lows and the carry-over (6881),
and the test-only guard (6873) each do what their sentences say,
and each only keeps more.
Of the eight findings of the alpha.31 read,
none is left as a wrong removal:
four are mended in code or controls (H-1,
M-1,
L-2,
L-4),
one is mended in words (L-3),
two are stated as limits in the README (M-2,
L-1),
and one is mended in part and stated (L-5).

One thing the coordinating session should know about issue 6856 before it carries the lazy-unmount state forward as a state of the bar:
I cannot construct a wrong removal that needs the instant at all (section "The four states you sized,
counted",
state 1).

## Findings

Count by severity:
High 0,
Medium 1,
Low 3.

### Medium

#### M-1: a mount of the same file system below a claimed tree is walked into, and what the bound folder holds is deleted

Faults needed: 1.
The fault is a mount (a bind mount of a folder of the same file system) placed inside a build tree,
which ordinary use of a build folder does not do.
It is not one of the faults the owner listed,
so I name it as the one thing out of the ordinary and leave the owner to say whether it counts.
A tree idle for seven days whose workspace is gone,
a held lock,
and a quiet process scan are all ordinary.

What is lost when it is met:
the files of the folder the mount shows,
deleted through the mount point.
If that folder is a person's own,
it cannot be made again.
The mount point itself stays (a directory with a mount on it cannot be removed),
and the removal's line then reads "partly removed",
which names the part that stayed and nothing of what went.

Where,
in the export of the newer tag:
- `src/lean_removal/deletion_walk.rs:187` is the only mount test the walk makes:
  `if metadata.dev() != walk.device {`.
  The doc at `:137` to `:141` says what it means:
  "An entry on another device is a mount inside the claimed tree,
  and the walk leaves it and everything under it".
  A bind mount of a folder of the same file system has the same `st_dev` as the claimed tree,
  so the test passes and the walk goes on:
  `:196` `if metadata.is_dir()`,
  `:212` `fs::read_dir(path)`,
  `:214` to `:216` `for child in entries { ... delete_entry(&entry.path(), walk) }`.
- The claim does not stop it.
  `src/lean_removal/claim_into_trash.rs:172` renames the tree with `RENAME_NOREPLACE`.
  The kernel's `vfs_rename` refuses only when the renamed entry itself,
  or its target,
  is a mount point (`fs/namei.c:6194` on `master`,
  fetched:
  `if (is_local_mountpoint(old_dentry) || is_local_mountpoint(new_dentry))` then `-EBUSY`).
  A mount nested below the renamed directory is not asked about.
- No guard reads mounts below the tree.
  `rg` over `src` (tests left out) for `mountinfo`,
  `mnt_id`,
  `MNT_ID`,
  `MOUNT_ROOT`,
  `is_mount` and `mountpoint` finds code that reads mounts only in `src/lean_mounts*`,
  `src/lean_age_record.rs` (the build folder's own mount options,
  for the age rule of units) and `src/control_group*`;
  the other hits (`src/lean_proc_scan.rs`,
  `src/lean_lock_probe.rs`) are comments.
  None of that code is on the removal path of a tree.
  `src/lean_proc_scan.rs` asks processes,
  and a bind mount needs no process.
- The README says the opposite of the state:
  `README.md:3871` to `:3872`,
  "Only a directory the walk enters is changed and a symbolic link is removed as a link,
  so nothing outside the claimed entry is touched."
  The walk does enter the mount's folder.

How I know:
reasoned from the walk's source and the kernel rule above.
I did not run it,
because a run needs a mount and the brief forbids mounting.
The weakest link is the claim step,
which I read in the kernel's source and did not exercise.
If a kernel did refuse the rename of a directory with a mount below it,
the claim would refuse and this finding would not stand.

Why no control holds it:
The one control of the walk's mount test is `src/lean_removal_tests.rs:62` (`an_entry_on_another_device_than_the_claimed_tree_is_left_and_named`),
which tells the walk a device number other than the tree's (the procfs's) and makes no mount,
so it holds the other-device case and no mount of the same device.
`rg` for `device` over the test files that call `delete_claimed` or `delete_within` finds only that file.

Cheapest change that makes it safe (the size `SZ2` asks for):
keep the tree,
with a line naming the folder,
when any directory the walk would enter is the root of a mount.
The crate already asks that question about one folder (`src/lean_mounts/is_a_file_system_mounted_there_now.rs:200` to `:230`,
`STATX_ATTR_MOUNT_ROOT`),
and the walk could make the same `statx` once per directory it enters,
or compare the mount id of each directory with the claimed root's.
One control:
a tree with a mount of the same file system below it,
in a user and mount namespace,
kept whole.

### Low

#### L-1: an automount point whose daemon is dead answers `Gone`, and the README files automounts under "cannot be asked"

Faults needed: 1.
The fault is the automount daemon being killed (a process killed),
which leaves the autofs mount catatonic.
The configuration (a workspace under an autofs mount) is ordinary where it exists,
and this account does not have it.

What is lost:
a build tree,
which a build makes again.

Where:
- `README.md:2636` to `:2643` lists "an automount point,
  which `AT_NO_AUTOMOUNT` leaves as the mount that is there" among three arms where "the question cannot be asked at all",
  and `:2644` to `:2656` says what that costs:
  a file system that left during a pass is not seen to have left.
- That is not what an automount point does here.
  The kernel's answer for an automount point is "mounted" whether or not the real file system is on it,
  because the autofs trigger is itself a mount.
  I ran the question on the one automount this machine has,
  `/proc/sys/fs/binfmt_misc` (`findmnt` lists an `autofs` mount and a `binfmt_misc` mount at that path),
  and the kernel answered "root of a mount" with the mask set,
  with and without `AT_NO_AUTOMOUNT`.
  That run shows the answer for the stacked pair;
  it does not show an autofs mount with nothing stacked on it,
  which I reasoned from the kernel's mount-root rule.
  The README's reading (a file system that left is not seen) is true of the real file system under the trigger,
  and it is harmless for a healthy automount:
  a lookup below an automount point triggers the mount,
  which the README itself says at `:2671` to `:2674`,
  so a workspace that is there is found,
  and one that is absent from the mounted file system is gone.
  When the trigger fails,
  systemd's automount answers `-ENODEV` to the waiting lookup (`src/core/automount.c`,
  `automount_trigger_notify`,
  `main`,
  fetched),
  which `missing` (`src/lean_identity.rs:92`,
  `NotFound` only) does not read as absence.
- The state that does remove is a catatonic autofs mount.
  When the daemon's pipe is gone the kernel makes the mount catatonic (`fs/autofs/waitq.c`,
  `autofs_catatonic_mode_for_pipe`,
  `master`,
  fetched),
  and `autofs_wait` then returns `-ENOENT` to every lookup that needs the mount ("In catatonic mode,
  we don't wait for nobody").
  So `lstat` of a path below the mount point answers `NotFound`,
  `missing` is true (`src/lean_mounts/absence.rs:332`),
  the table names the mount point (`src/lean_mounts/declared_and_mounted.rs:103` to `:115` filters no file system type),
  the kernel question answers "mounted" (autofs root is a mount root),
  `named_where_a_mount_leads` finds nothing,
  and `:463` answers `Gone`.
  The record is not asked in this arm unless it could not be read,
  so a record that names the folder does not keep it.

How I know:
reasoned from the crate's source,
the kernel's `fs/autofs/waitq.c` and systemd's `src/core/automount.c`;
the probe of the automount on this machine ran.
I did not start an autofs daemon or kill one.

Sized by `SZ3`:
no real run has met it,
and it loses a rebuild,
so one sentence in the README where the arms are listed ("an automount point whose daemon is gone is read as a mount point with nothing in it") is the size.
This is also where my count for the third arm differs from the coordinating session's (section "The four states you sized,
counted",
state 2).

#### L-2: the README says what is read for a volume's age, and never says what a person loses; it says nothing of an image's age

Faults needed:
not a wrong removal by the owner's decision,
so no count applies to the removal itself.
For a clock step to remove a volume before its grace:
one fault,
and one the owner accepted (state 4 below).

What a person can lose:
a Podman volume removed by creation age loses its contents for good,
and `podman volume rm` is given no `--force` (`src/lean_podman_real.rs:423`),
so only a volume no container mounts goes.
The owner decided that on 2026-11-07 and restated it on 2026-11-28 ("a Podman volume no container mounts is removed by its creation age",
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:2969`).

Where the README falls short:
- `README.md:3008` to `:3010` says the pass "removes Podman images and volumes that no container uses and no current source names ... each after `GRACE_SECONDS`",
  and `:3130` to `:3135` says a volume's age is "when it was created and never when anything last used it" and that "a data volume an occasional `--rm` container mounts looks dangling between two runs".
  No sentence says that the volume's contents are deleted and cannot be made again.
- The three clock limits the owner accepted are worded in the owner's own generic words at `:3410` to `:3415` ("can make a pass delete things that look old only because of the step") with a build tree as the one example in the decision record (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5387` to `:5390`,
  "its next build compiles from scratch").
  The acceptance covers "every mechanism of a pass that weighs an age" (`:5394` to `:5396`),
  a volume among them,
  and the README does not tell a reader that the one thing in that set that cannot be made again is a volume.
- An image's age is its own creation time (`src/lean_podman_real.rs:228` to `:231`,
  the `Created` field;
  `src/lean_podman_cleanup/judgement.rs:72` to `:78`),
  which for a pulled image is the date it was built upstream and not the date it arrived here.
  So an image pulled today and built a month ago is past the grace at once,
  and is removed if no container holds it,
  no current source names a tag of it,
  and a newer image of its repository exists.
  The line of removal says only "it is older than N s" (`src/lean_podman_cleanup.rs:130`).
  That Podman reports a build time and no pull time is from my knowledge of Podman,
  not run here.
  The owner's words ("each after the grace period",
  `doc/planning/lean-build-dirs.md:725` to `:726`) do not say which age;
  the dry run the owner read named "this repository's gate images older than seven days",
  which are built here.
  What is lost is a pull or a rebuild.

Remedy by `SZ3`:
two sentences in the README.

#### L-3: sentences about the window of issue 6856 say more than any state shows

Where:
- `doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md:26` to `:28`:
  "A file system unmounted inside that protocol was still read as mounted,
  and the tree was removed although its workspace only went away with its file system."
  The state the round built (`:57` to `:65`) has a ledger naming a workspace "which is not inside that file system",
  so the removal it measured was a correct one,
  and the page's own list at `:98` to `:102` ends in a removal of a workspace that was never on the file system it unmounted.
- `README.md:2698` to `:2708` calls "the instant between that last look and the rename" what is left,
  "and one unmount reaches it".
  No state I can construct is a wrong removal because of that instant (section "The four states you sized,
  counted",
  state 1).
- The page says the hold costs "microseconds of one removal" (`:210` to `:213`).
  The hold runs from `src/lean_idle_trees/qualified_tree_removal.rs:106` to `:182`,
  so across the lock-taking (`:107` to `:112`),
  the second activity read of the tree (`:114`) and the scan of every process (`:138`).
  That is milliseconds to seconds,
  and a person's ordinary `umount` of `/home` or the build base is refused with `EBUSY` for that long.
  The README does not state a duration,
  so only the page is wrong,
  and nothing is removed because of it.

Grade:
Low.
Reasoned from source.
The code of the round only keeps more (section "What holds up").

## States that need two or more faults

Each is stated,
none is a finding.

1. A file system leaves during a pass on a kernel that cannot answer the question about it (a kernel before 5.8 with no mask bit,
   a kernel before `statx`,
   a refusal such as a seccomp filter's).
   Faults:
   the kernel cannot answer (1),
   and a file system leaves during the pass (2).
   On this machine's kernel every file system I asked reports the bit (section "The four states you sized,
   counted").
2. The record of mount points loses a line to two passes that write at once on one state folder (`README.md:2728` to `:2741`,
   the carry-over of issue 6881;
   the page `doc/the-record-of-mount-points-written-with-no-lock-2026-12-02.md`).
   Faults:
   a lost update (two passes at once,
   which a person's own dry run can cause,
   and which one copy never starts by itself) (1),
   and the file system away before the next pass writes the line again (2).
   The next pass re-adds the missing line if the file system is still mounted,
   so the lost line matters only for the hours before it.
3. The register of mounts cannot be read (`/etc/fstab`),
   and a mount point that only the register names is away.
   Faults:
   the register unreadable (1),
   the file system away (2),
   and no pass ever saw it mounted (the state the owner accepted on 2026-12-01 as a limit).
   The round on 6878 named this state and did not mend it (`doc/every-answer-of-gone-and-what-makes-each-certain-2026-12-01.md:122` to `:158`).
4. A mount point that this account may search but not list (mode `0111`),
   named by no reading,
   with its file system away.
   Faults:
   the odd mode (1),
   the file system away (2),
   and never seen mounted (accepted).
   Also named by that page,
   at `:160` to `:181`,
   and `src/lean_mounts/absence.rs:684` to `:689` is the listing that fails to `false`.
5. A clock set back and then forward between two passes (`README.md:3426` to `:3431`).
   Faults:
   two steps (2),
   and no pass between them.
6. A clock stepped forward while `/proc/uptime` cannot be read (`src/lean_clock.rs:192` to `:201`).
   Faults:
   the step (1),
   the boot clock unreadable (2).
7. A mount point that no pass of this tool ever saw mounted and a register does not name,
   with its file system away,
   is the mount-point state the owner accepted on 2026-12-01 (`README.md:2828` to `:2842`).

## The four states you sized, counted

### State 1: the instant between a pass's last look at a tree and its rename, reached by a lazy unmount

Your count was two.
Mine differs:
I cannot make this instant a wrong removal at all.

The removal of a tree whose reason is "the workspace is gone" rests on one reading:
`missing(path)` came back `NotFound` (`src/lean_mounts/absence.rs:332`,
then `:355`),
and the kernel was asked afterwards whether a file system is mounted at the folder the table names (`:421`).
The order is lookup,
then question.
A file system that leaves after the question leaves after the workspace was read as absent from a mounted file system,
so the workspace was gone when it was read,
and unmounting the file system does not bring it back.
A wrong removal needs the workspace to be on the file system and read as absent,
which needs the file system to be away at the lookup (an unmount,
fault 1) and mounted again at the question (a mount,
fault 2),
two events within the span between two adjacent calls.
The lazy unmount in the later instant adds nothing to that.
For the `Lead` arm the same holds:
every lead is confirmed gone by its own lookup and question in `workspace_of` (`src/lean_build_trees.rs:495`),
and the first one is asked again in `qualifies`.
The round's own measurement agrees:
its state has a workspace that was never on the file system (`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md:63` to `:65`).
Reasoned from the order of the calls;
not run.

### State 2: a tree below a mount point whose file system leaves during a pass, on the three arms where the question cannot be asked

Your count was two.
I agree for the first two arms and differ for the third.

- A kernel before `statx`,
  or a refusal other than `ENOENT` (`src/lean_mounts/is_a_file_system_mounted_there_now.rs:271` and `:280`):
  two faults,
  the refusal (1) and the file system leaving during the pass (2).
  The `EACCES` case is rarer than the README suggests:
  `lstat` of a path below the same folder fails with `EACCES` too,
  and `missing` reads only `NotFound`.
- A kernel or file system whose mask lacks the mount-root bit (`:210` to `:215`):
  two faults,
  the same two.
  I ran the question on this machine,
  with the empty request mask the crate uses and with the full one,
  for `/`,
  `/home`,
  `/home/user/.cargo/build`,
  `/boot` (vfat),
  `/var/mnt/encrypted` (btrfs),
  `/proc`,
  `/sys`,
  `/dev`,
  `/run`,
  `/tmp`,
  `/dev/shm`,
  `/sys/fs/cgroup`,
  `/run/user/1000/gvfs` and `/run/user/1000/doc` (fuse),
  `/var/lib/libvirt/images` and `/var/log` (zfs),
  and the automount `/proc/sys/fs/binfmt_misc`:
  every one reported the mount-root bit in the mask and answered "root of a mount" for a mount point,
  and the plain folders `/home/user`,
  `/home/user/.cargo` and `/home/user/Monochromatic` answered "not a mount root" with the mask set.
  So on kernel 7.3.6 the second arm is a kernel before 5.8 and nothing else I could find.
- The automount arm:
  one fault,
  not two (L-1).
  It is not an arm where the question cannot be asked,
  and a healthy automount cannot lose a workspace to it.

### State 3: the three clock states the owner accepted, and the clock stepped back and forward

- The first pass on an account (or after `lean-clock` was removed by hand):
  one fault,
  a clock set forward before the pass,
  and one ordinary condition,
  there being no earlier reading.
- The first pass after a reboot:
  one fault,
  a clock set forward before the reboot or a clock that boots ahead,
  and the reboot.
  The pass that finds a smaller boot clock than the record's trusts the wall clock (`src/lean_clock.rs:227` to `:242`).
- A machine with no state folder (`:576` to `:581`):
  one fault and one configuration.
- A clock stepped back and then forward between two passes:
  two faults,
  two steps.
  The pass pins its clock once (`src/lean_clock.rs:470` to `:512`,
  a `OnceLock`) so a step during a pass changes nothing for that pass,
  and every other clock read in the lean code goes through `pass_now()` (`rg` for `now_seconds`,
  `SystemTime::now` finds the read only in `src/lean_clock.rs:508`,
  the guard `src/lean_no_recursion_tests.rs:319` to `:398` holds it).
- The first three are the owner's accepted limits (2026-12-01T09:11:48-05:00),
  one fault each by my count,
  and the fourth is stated since 2026-12-02.
  A step the passes can see is subtracted from every age,
  so nothing is removed early for it.

### State 4: a Podman volume removed by creation age, and the clock

It is not a wrong removal:
the removal by creation age is the owner's decision of 2026-11-07,
restated 2026-11-28.
How many faults a clock step needs to remove a volume before its grace:
one fault,
a forward step of the wall clock by at least the grace less the volume's age,
and one ordinary condition that leaves no earlier reading to compare with (the first pass,
a reboot between the step and the next pass,
or no state folder).
These are exactly the three states the owner accepted,
and the decision text says they cover "every mechanism of a pass that weighs an age",
so none counts against the bar.
Podman's removal uses `lean_clock::pass_now()` (`src/lean_run_steps.rs:374`),
so a step a pass can see is subtracted and shortens nothing;
`judge_volumes` compares `now - volume.created` with the grace (`src/lean_podman_cleanup/judgement.rs:125`),
and a creation date Podman prints in a form the crate cannot read becomes `i64::MAX` and keeps the volume (`src/lean_podman_real.rs:284` to `:291`).
Two faults:
a step the next pass cannot see because `/proc/uptime` cannot be read (state 6 above),
or two steps (state 5).
Does the README say plainly what a person can lose?
No (L-2):
it says what age is read and nowhere says that the volume's contents are deleted and cannot be made again,
and the clock paragraph names no volume.

## What the alpha.31 read found, and what became of each

The read is `doc/second-pass-read-of-0.1.5-alpha.31-of-2026-12-01.md` (1 High,
2 Medium,
5 Low).

H-1,
a workspace below a bind mount answers `Gone` when the record of mount points cannot be read (issue 6878):
mended.
`src/lean_mounts/absence.rs:449` to `:454` asks the record before the answer at `:463`,
and keeps the absence with `TheRecordCouldNotBeRead`.
The reading note in `src/lean_mounts.rs:655` now says "every absence the record could have qualified is kept open" and the code agrees (`:662` and `:509` of `absence.rs` keep the other arms).
`README.md:2780` to `:2783` and `:2751` say it.
Four controls:
`src/lean_mounts_tests.rs:1441`,
`:1527`,
`:1594` (a link,
a text with no final line feed,
a file this account may not read,
each red before the mend per the round's page) and `:1682` (a record that is read still answers `Gone`).
I traced every answer of `Gone` of the rule,
`absence.rs:364`,
`:463` and `:586`,
and the `None` of `file_system_not_mounted_at` at `:668`,
and agree with the round's own list (`doc/every-answer-of-gone-and-what-makes-each-certain-2026-12-01.md`) that the record and the table are asked before each of them,
and that the register is not.

M-1,
descriptor 9 taken by the caller makes every bounded call fail where the manager refuses the deadline (issue 6879):
mended,
with one state left and stated.
`src/scope_start_mark.rs:379` to `:467`:
the channel's reading end is moved above 9 (`:402` to `:416`),
then the mark takes the lowest free number from 3 (`:427` to `:431`) and answers no mark only when that number is above 9 (`:441`).
`src/bounded_run_start.rs:445` and `:501` configure the standard streams of each arm after the channel,
and `src/bounded_run.rs:511` no longer does it before.
Every path that spawns a child still configures its streams (`rg` finds `configure_stdio` in both arms of `start_contained`).
The state left is every number from 3 to 9 held,
stated at `README.md:1619` to `:1626`,
with controls `src/bounded_run_deadline_refusal_tests.rs:617` and `:737`,
and `src/scope_start_mark_tests.rs:679` for what the command inherits.
One sentence of the README is looser than the code:
`:1627` to `:1631` says a process limit of open files below 11 "costs the evidence and not the command",
while the same section says at `:1623` to `:1625` that where the manager refuses the deadline the command runs no time.
A limit below 11 is not a state I would size.

M-2,
on a kernel before 5.8 the mend of H-1 of alpha.30 does nothing and no sentence says so:
stated.
`README.md:2636` to `:2656` names the three arms,
the kernel before 5.8,
and what the removal's last look does on them,
and `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md:52` now says Linux 5.8.
Controls for each arm exist (`src/lean_mounts/is_a_file_system_mounted_there_now_tests.rs:128`,
`:144`,
`:176`,
`:223`,
`:239`).

L-1,
the staging-file reaper takes `/proc/<number>` in its own PID namespace for the writer's liveness:
stated as a limit,
code unchanged.
`README.md:3526` to `:3533` says it holds inside one PID namespace and names issue 6865,
which the owner's answer of 2026-12-02 closed as a stated limit.

L-2,
a read error that will not pass is called one that will:
mended.
`src/lean_clock_record_reading.rs:136` adds `NotKnown`,
`:327` to `:339` lists only `EMFILE`,
`ENFILE`,
`ENOMEM`,
`EAGAIN` and `EINTR` as passing and sends every other number to `NotKnown`,
and `:409` prints a line that says a later pass printing the same line is the sign to look.
`README.md:3672` to `:3679` and `doc/how-a-pass-tells-its-own-clock.md` say the same.
The pass keeps everything for each of the three kinds (`src/lean_run/mechanism_dispatch.rs:106` to `:120`).

L-3,
sentences that say more than the code or the measurement does:
mended in words.
The reading note for the record (see H-1),
the record's reader ("with an open that refuses to follow a link ... checks neither who owns the file nor what its mode is",
`src/lean_mounts/remembered_mount_points.rs:42` to `:50`),
the clock tolerance (`src/lean_policy.rs:62` to `:70`,
"about six weeks",
with the clock page at `:97`;
0.01 s in 600 s is 1.7e-5,
and 60 s over that is 3.6e6 s,
which is 41.7 days),
and the kernel version of the page (`how-a-pass-tells-a-file-system-that-is-not-mounted.md:52`).

L-4,
the guard that every variant of `RunError` is constructed counts a mention in a pattern:
mended.
`src/run_error_construction_tests.rs:362` (`a_pattern_stands_before`),
`:485` (`is_a_test_file`),
`:502` (`places_that_construct_in`) and a control at `:542` that shows a match arm and a construction in a test file are not constructions.
The guard is test code and compiles into no release.

L-5,
where a bind mount leads is worked out by comparing every mount line with every other,
twice per pass,
cost not measured:
mended in part,
and stated.
`src/lean_mounts.rs:712` (`read_mounted_points`) is what the record's writer now reads (`:1033`),
so the answer a pass threw away is no longer built.
The cost of the one build that remains is measured and printed at `README.md:2803` to `:2812` (a table of 4,000 binds of one file system,
24.8 times the same table with none;
this account's own table of 41 lines costs about a thirteenth of a millisecond).
I did not re-measure it.

Carry-over of issue 6881,
the record of mount points read,
extended and written with no lock:
stated,
not mended.
`README.md:2728` to `:2741` and the page `doc/the-record-of-mount-points-written-with-no-lock-2026-12-02.md`;
two faults (state 2 of the section above).

## What holds up

- The mend of 6878 (see above),
  with controls that were red first.
- The mark's number (6879),
  including the inheritance:
  a descriptor the caller handed down is never taken,
  because the mark takes a number the process does not hold,
  and the marker closes the mark before the command (`src/scope_start_mark.rs:486` to `:497`).
- The hold and the last look (6856) only keep more.
  The kernel is asked before the rename (`src/lean_removal/claim_into_trash.rs:165` against `:172`),
  a refusal returns before the rename,
  `claim_into_trash` calls the same function with no mount point (`:103`),
  so the run records and the units pass are unchanged,
  and the hold is dropped after the claim (`qualified_tree_removal.rs:182`).
  A mount point the hold cannot open is skipped without error,
  and the question after it still asks.
- The code that is test-only is test-only:
  `src/lean_mounts.rs:170` carries `#[cfg(test)]` over the re-export of `the_file_system_leaves_now`,
  the answer installed for a test is `#[cfg(test)]` and the release arm is `ask_the_kernel` alone (`is_a_file_system_mounted_there_now.rs:180` to `:183`),
  the failpoint calls in `src/lean_idle_trees.rs:482` to `:483` are `#[cfg(test)]`,
  and `refuse_unless_stated` in `src/shadow_identity/start_name_directory.rs:381` and its call at `:428` sit inside `#[cfg(test)]`.
  The release's other change is a `sha2` patch bump in `Cargo.toml` and `Cargo.lock` (0.11.2 to 0.11.3),
  which feeds the tree key.
- The kernel question is the right shape.
  I asked it on this machine for the folders listed in state 2,
  and every answer was as the crate reads it.
- The deletion walk never follows a link (`symlink_metadata`,
  `remove_file` of a link),
  never crosses to another device,
  and changes a mode only on a directory this user owns (`src/lean_removal/deletion_walk.rs:104` to `:132`),
  apart from M-1.
- The trash sweep deletes only entries whose name is the claim's own shape (`src/lean_removal/trash_sweep.rs:103` to `:120`).
- Every dependency lead is checked with the full rule (`src/lean_build_trees.rs:495`),
  so one lead on a file system that is away keeps the tree.
- Podman removes by `podman rmi <tags>` and `podman volume rm <name>` with no `--force` (`src/lean_podman_real.rs:411` to `:423`),
  so Podman's own refusal of a volume or an image in use stands;
  that refusal is from my knowledge of Podman,
  not run.
  Images are asked again by reference just before removal (`src/lean_podman_cleanup.rs:163` to `:196`).
- A pass whose `lean-clock` record cannot be read keeps everything in every mechanism (`src/lean_run/mechanism_dispatch.rs:106` to `:120`),
  and the age rule,
  the older-compiler sweep and the size caps all read the one clock (`src/lean_run_steps.rs:123`).
- States this release states as limits and I did not re-open,
  because the owner's definition of what a dated nightly is pinned by decides them:
  a nightly named only by a `+toolchain` argument or `RUSTUP_TOOLCHAIN` is not pinned (`README.md:3067` to `:3077`),
  and its cost is a download.

## What I did not read or run, and why

Not run,
and not built:
no `cargo`,
no tests,
no `podman`,
no `mvm`,
no mount,
no clock set,
no released program,
no `cargo-shadow lean` in any form,
no archive of the release downloaded.
What I ran:
`git archive` of both tags into my scratch folder,
the `diff` and `rg` commands over those exports,
`findmnt`,
`man 2 rename`,
a small Python program of my own (`tools/statx_probe.py` in my scratch folder,
which calls `statx` read-only on named folders and prints the mount-root bit and whether the mask reports it),
and the `date`.
I fetched three source files from GitHub into the reply of the fetch tool or into my scratch folder:
`systemd/src/core/automount.c` (`main`),
`torvalds/linux/fs/autofs/waitq.c` and `fs/namei.c` (`master`).
These are not the versions on this machine and I did not check their history.

Reasoned and not run:
M-1 (needs a mount),
L-1 (needs an autofs daemon),
L-3,
state 1 (the order of two calls),
state 4.
The weakest link of M-1 is that a rename of a directory with a mount below it succeeds,
which I read in `vfs_rename` and did not run.

Read whole,
as code with comment lines stripped where the file is mostly comments:
`src/lean_mounts/absence.rs` (from `:230`,
not the first 229 lines),
`src/lean_mounts/the_walk_over_the_folders_above_a_path.rs`,
`src/lean_mounts/is_a_file_system_mounted_there_now.rs`,
`src/lean_mounts/declared_and_mounted.rs`,
`src/lean_mounts/remembered_mount_points.rs` (code lines),
`src/lean_mounts/the_nearest_entry_that_is_there.rs`,
`src/lean_clock.rs`,
`src/lean_idle_trees.rs`,
`src/lean_idle_trees/qualified_tree_removal.rs`,
`src/lean_idle_trees/tree_qualification.rs` (from `:100`),
`src/lean_removal/claim_into_trash.rs`,
`src/lean_removal/deletion_walk.rs`,
`src/lean_removal/trash_sweep.rs`,
`src/lean_podman_cleanup.rs`,
`src/lean_podman_cleanup/judgement.rs`,
`src/lean_podman_real.rs`,
`src/lean_run_steps.rs`,
`src/lean_run/mechanism_dispatch.rs`,
`src/lean_run/toolchain_step.rs`,
`src/lean_run/retired_toolchains.rs`,
`src/lean_run.rs` (from `:60`),
`src/lean_age_plan.rs`,
`src/lean_unit_removal.rs`,
`src/lean_run_records.rs`,
`src/lean_service_units.rs`,
`src/scope_start_mark.rs`,
`src/lean_build_trees.rs` (`workspace_of` and the enum),
`src/lean_build_trees/dependency_information.rs` (`leads_in`),
`src/lean_identity.rs` (`missing`).
Read by diff only:
`src/lean_clock_record_reading.rs`,
`src/bounded_run.rs`,
`src/bounded_run_start.rs` (read whole from `:400` to `:541`),
`src/shadow_identity/start_name_directory.rs`,
`src/failpoints_idle_tree_reads.rs`,
`src/run_error_construction_tests.rs`,
`src/lean_policy.rs`,
`Cargo.toml`,
`Cargo.lock`.
Test files:
names of the added controls were listed and a few bodies read where a finding rests on one;
their bodies were not read otherwise,
and no green run proves anything about M-1 or L-1,
which no control holds.

README:
read at `:1500` to `:1650` and `:2308` to `:3984`.
Not read:
`:1` to `:1499`,
`:1651` to `:2307` and `:3985` to `:4506`.

Documents read:
the alpha.31 read (whole),
`doc/every-answer-of-gone-and-what-makes-each-certain-2026-12-01.md` (whole),
`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md` (`:1` to `:260`),
the three sentence-fix diffs (`how-a-pass-tells-its-own-clock.md`,
`how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
`src/lean_policy.rs`),
`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` (`:1` to `:200` and `:965` to `:1010`),
and the decision record sections named in the brief and their neighbours.
Not read:
`doc/the-mark-takes-a-descriptor-the-process-does-not-hold-2026-12-02.md` beyond a search for the descriptor numbers,
`doc/the-record-of-mount-points-written-with-no-lock-2026-12-02.md`,
`doc/the-cost-of-building-the-mount-table-2026-12-02.md` and its table,
`doc/whether-a-refusal-from-a-start-with-no-mark-is-remembered-2026-12-02.md`,
and the rest of the file that lists the earlier reads.

Not read at all,
which a removal path passes through:
`src/lean_rustup_toolchains.rs` and its `pins` folder (the pin reading that decides a dated nightly's retirement),
`src/lean_proc_scan.rs`,
`src/lean_guard.rs`,
`src/lean_lock_probe.rs`,
`src/lean_sweep_plan.rs`,
`src/lean_size_caps.rs`,
`src/lean_unit_reader.rs`,
`src/lean_keyed_folder.rs`,
`src/lean_age_record.rs`,
`src/lean_progress.rs`,
`src/lean_container_references.rs`,
`src/lean_build_trees/token_readings.rs` and the rest of `src/lean_build_trees/`.
None of them is in the diff of this release (`git diff --stat` lists none),
and the earlier second-pass reads covered most of them.
So for those paths I report nothing,
and a read that must cover them should say so.

Two questions I could not settle:
whether a rename of a directory with a mount below it succeeds on this machine (I did not mount),
and which error number systemd's automount returns to a lookup on the version installed here (I read `main`).
