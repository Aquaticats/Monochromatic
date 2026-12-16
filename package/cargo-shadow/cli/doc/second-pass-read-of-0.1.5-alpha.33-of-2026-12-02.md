Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-02 as the reader wrote it,
with the line breaks this repository's Markdown linter asks for and no other change;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review;
unapproved and non-final

FINDINGS:
0 High,
0 Medium,
3 Low

VERDICT:
DOES NOT MEET THE BAR

# Second-pass release read of `monochromatic-cargo-shadow` 0.1.5-alpha.33, against 0.1.5-alpha.32

Finished at 2026-12-02T07:51:49-05:00 (plain `date`).
Only the owner declares completion.
This is a second pass by a Claude model (Sonnet 5.5) on a release whose rounds were written and merged by agents of the same vendor.
It is not an independent review.
The brief said how to count and what to open;
nothing below says a thing was run that I did not run.

## The tags read, and how I know each thing

Tags read:
`monochromatic-cargo-shadow-v0.1.5-alpha.33` (`256951ca2c`) and `monochromatic-cargo-shadow-v0.1.5-alpha.32` (`dbb4d3d9c6`).
Both were exported with `git archive <tag> package/cargo-shadow/cli package/dependency-catalog | tar --extract --directory <folder>`
into two folders of my scratch folder (`export-alpha-33`,
`export-alpha-32`).
Every path below is relative to `package/cargo-shadow/cli` of the alpha.33 export,
and every line number is a line of the file as that tag holds it,
read from the export and never from a diff.

How I know:
"Reasoned" means I read the source and traced it and ran nothing of the crate.
"Ran" means a read-only command of mine showed it
(`git archive`,
`diff`,
`rg`,
`sed --quiet`,
`gh issue view`,
`findmnt`,
plain `date`,
and two small Python programs of my own in `tools/` of my scratch folder that tokenise Rust and compare it).
"Fetched" means I read a file of the Linux kernel from GitHub's `master` branch into the fetch tool's reply.
That file is not the version on this machine (kernel 7.3.6),
and I say so where it matters.
`findmnt` shows this machine's state at one instant,
2026-12-02T07:45 -05:00,
and is one sample.

I ran no build,
no test,
no `cargo`,
no `mise run`,
no `pnpm`,
no program of the crate,
no mount,
no `sudo`,
no `systemctl`.
I set no clock.

How I read "the diff between the two exports whole":
122 Rust files of `src` and `tests` differ between the tags and 2 are new;
`Cargo.toml` and `Cargo.lock` change only the version;
`package/dependency-catalog` is identical (`diff --recursive --brief` printed nothing);
three Markdown pages change or are new (the 6856 page,
the 6891 round's page,
the kept alpha.32 read),
and the README changes.
Most of the 122 Rust files changed because main's format round (issue 6877) was merged into this release.
A line diff of that is 10,379 lines,
so I compared token streams instead:
a tokenizer of mine (`tools/token_diff.py`,
`tools/multiset_diff.py`) splits each file into comments,
strings,
identifiers and punctuation,
drops commas outside strings and comments,
and prints where the two streams differ and which tokens one file holds more of than the other.
Result,
Ran:
59 files have equal token streams (layout only);
35 differ only by moved `use`,
`mod` and doc-comment items (the same tokens in another order,
no net token);
16 differ by a pair of braces or a semicolon (a block added or removed around one statement,
a match arm wrapped);
1 shows a method chain reflowed (`lean_rustup_toolchains_tests.rs`,
a tokenizer artefact of `0.unread_reason`,
read in the plain diff);
I read the plain diff of two of the 16 (`git_settings.rs`,
`lean_rustup_toolchains/.../member_pattern.rs`) and the token hunks of three more removal-path files (`lean_run_steps.rs`,
`lean_run_trees.rs`,
`lean_idle_trees.rs`) and they are layout;
the remaining 11 files and the 2 new ones hold every real change.
Those I read as diffs and as whole files:
`lean_removal/deletion_walk.rs`,
`lean_mounts/is_a_file_system_mounted_there_now.rs`,
`lean_mounts/an_automount_point_nothing_is_mounted_over.rs` (new),
`lean_mounts/absence.rs`,
`lean_mounts/the_walk_over_the_folders_above_a_path.rs` (a doc and the new enum variant),
`lean_mounts/where_a_bind_mount_leads.rs`,
`lean_mounts/a_reading_prepared_for_the_match.rs`,
`lean_mounts.rs`,
`test_scratch.rs` (one `mod` line),
and the tests `lean_removal_tests.rs`,
`lean_mounts_tests.rs`,
`test_scratch/in_a_private_mount_namespace.rs` (new),
`test_scratch/fixture_root_taking_any_name.rs` (the move checked below).
The limit of that method:
it shows that no token was added,
dropped or reordered other than the ones named,
so it cannot miss a changed condition or a swapped argument,
and it cannot see a meaning that changes through layout alone (none in Rust of this kind).
It does not replace a build,
and I ran none.

Severity scale I used,
the alpha.32 read's own:
High is a wrong removal that needs no fault,
or one fault,
in a state a real account can be in without doing anything unusual.
Medium is a wrong removal at one fault or none in a state that needs something unusual of the account,
or a sentence that would make a person act wrongly.
Low is a sentence that says more or less than the code does,
or a wrong removal at one fault in a state this account cannot be in.
The bar counts a wrong removal at no fault or one fault whatever its severity,
so the severity says how much a person should worry and the fault count says whether the verdict moves.

## The answer to the bar's question

The bar is a read that names no wrong removal that needs no fault or one fault.

This release does not meet it,
by one finding,
L-1,
reasoned from source and not run.
L-1 needs one fault:
a mount of any file system inside a unit's folder of a build profile directory.
That is the same one thing M-1 of the alpha.32 read counted as one fault,
and it is the one thing out of the ordinary;
the alpha.32 read left it to the owner to say whether it counts,
and the project has so far counted it (issue 6891 was mended for it).
So L-1 is the twin of M-1 in a second walker.
If the owner rules that a mount inside a build tree is no state the bar counts,
this read names nothing else at no fault or one fault and the verdict would read MEETS THE BAR.
I did not take that decision for the owner.

M-1 itself is mended,
and I found no wrong removal in the two mends' own work:
the deletion walk leaves a directory that is the root of a mount,
on the same file system and on another,
and it leaves it where the kernel cannot say;
an absence below an automount point whose table line is `autofs` and is named once is kept.
What I opened to say so is the list under "What holds up" and "What I opened that the earlier reads did not".
Neither state of the two mended findings has been met by a real run,
so far as the repository's records show,
and this account is in neither (one `findmnt` sample:
one automount,
the kernel's `binfmt_misc` at `/proc/sys/fs/binfmt_misc`,
with a file system mounted over it;
two zfs mounts that are the build base and the cargo registry;
no mount below a build tree).

## Findings

Count by severity:
High 0,
Medium 0,
Low 3.
Only L-1 counts against the bar.

### Low

#### L-1: the size walk counts bytes through a mount, and the size cap evicts older units on that figure

Faults needed: 1.
The fault is a mount (a bind mount,
or a mount of another file system) inside a unit's folder of a profile directory:
the same thing M-1 of the alpha.32 read counted.
One ordinary condition goes with it:
the profile directory's own bytes sit under its cap by less than the mount shows,
and units older than the grace period exist.
Nothing else has to go wrong.

Where:
- `src/lean_sizes.rs:76` to `:116`,
  `add_tree_bytes`:
  `:97` `if metadata.is_dir() {` adds the directory's own bytes and `:99` `if let Ok(children) = fs::read_dir(&current) {` pushes every child.
  There is no device comparison and no mount question,
  while the deletion walk has both (`src/lean_removal/deletion_walk.rs:187` and `:208`).
  A mount point lists the mounted file system,
  so the walk adds what the mount shows.
- `src/lean_size_caps.rs:101` to `:114` sums `add_tree_bytes` over every path of every unit and over every incremental folder,
  `:116` `if total <= self.cap_bytes || self.deadline.passed() {` returns no removal,
  `:119` sorts oldest first,
  and `:122` to `:133` takes units while `total` is over the cap and the unit is older than the grace period (`:123` `if total <= self.cap_bytes || time >= grace_start {`).
- `src/lean_run_steps.rs:204` to `:221` applies `SizeCap` to every listed profile directory of every pass.
- `src/lean_run_records.rs:265` and `:325` to `:331` take the byte cap of the verification records from the same function.
  That folder is the tool's own output,
  so I do not size a mount there.

What is lost when it is met:
units older than the grace period (seven days) that a measure of the profile directory's own files would have kept:
compiler outputs,
which a build makes again.
The deletion itself is safe:
each unit goes through `delete_claimed`,
and the walk now leaves the mount (`:208`),
so nothing the mount shows is deleted.
The wrong part is that the figure which says "over its cap" includes a file system that is not the profile directory's,
and the pass's line then says "the profile directory held {over} bytes,
over its cap of {} bytes" (`src/lean_size_caps.rs:134`).

Has a real run met it:
no,
so far as I can find.
The 6891 round names "a real build tree with a mount inside it" as not verified,
and this account's sample shows no mount below a build tree.

Reasoned from source;
not run.
The weakest link is that a listing of a bind mount's point shows the mounted file system,
which is what the 6891 control's own assertion shows
(`src/lean_removal_tests.rs`,
the control asserts `mount_point.join("a-person's-own-file").exists()` before the removal).

Smallest mend:
make the measuring walk skip what the deleting walk skips:
do not enter an entry on another device and do not enter a directory `a_mount_begins_at` answers for
(`src/lean_mounts/is_a_file_system_mounted_there_now.rs:205`,
already `pub(crate)`),
so the measured size is the size that can be deleted.
One control:
a unit with a bind mount of a large folder below it,
in the namespace the 6891 control already builds
(`src/test_scratch/in_a_private_mount_namespace.rs`),
asserting the cap's total does not include the mount.
By `SZ3` the state loses a rebuild and no run has met it,
so one README sentence ("a mount below a unit counts toward the cap") is the size of the remedy for the words;
but a sentence does not move a one-fault state out of the bar,
so only the code change moves the verdict.

#### L-2: the README says a volume's contents are lost and says "no current source names", and never says which sources are read

Faults needed:
not a wrong removal by the owner's decision,
so no count applies.
The owner decided on 2026-11-07,
restated on 2026-11-28,
that "a Podman volume no container mounts is removed by its creation age"
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:2969`,
read at the tag),
and the same record's account of the service says "container images and volumes that no container uses and no current source names" (`:1034`).

Where the README falls short:
`README.md:3022` and `:3144` to `:3171` now say the age read,
the loss of a volume's contents ("A removed volume takes its contents with it,
and nothing makes those again") and no `--force`.
They do not say what a "current source" is.
The code reads only the main checkout (`src/lean_run_steps.rs:363` `collect_references(main_checkout, deadline)`),
only files with one of six extensions (`toml`,
`ts`,
`rs`,
`sh`,
`yml`,
`yaml`) and files named `Containerfile*` or `Dockerfile*` (`src/lean_container_references.rs:51`,
`:66` to `:77`),
none larger than 512 KiB (`:54`,
`:116` to `:121`),
none inside a folder named `node_modules`,
`target`,
`.git`,
`dist`,
`.claude`,
`.cache`,
`doc`,
`.pnpm-store` or `LICENSES` (`:38` to `:48`,
`:180`),
and a file that a symbolic link names is not read at all (`:183`,
`entry.file_type()` does not follow a link).
A volume is kept only when its name is among those words or it is within the grace period (`src/lean_podman_cleanup/judgement.rs:123` to `:135`).
So a volume that holds another project's data,
or that a Markdown page,
a JSON file or a script under `doc` names,
goes after seven days if no container mounts it.
That is the owner's decision;
what is missing is that a person who reads "no current source names" can tell what protects a volume.

What is lost:
the volume's contents,
which cannot be made again.
Has a real run met it:
not that I can find (the alpha.21 dry run in the 2026-11-28 record "would remove no image,
no volume").

Remedy by `SZ3`:
one sentence naming the scan's scope.
Reasoned from source.

#### L-3: the README says the walk "leaves the directory too" where the kernel cannot say, and does not say that this is every directory, the claimed tree's own folder first

Faults needed:
not a wrong removal (it keeps),
so no count applies.

Where:
`README.md:3931` to `:3936`:
"Where the kernel cannot say whether a directory is the root of a mount (a kernel before Linux 5.8,
a refusal such as `EACCES`,
or an answer whose mask does not report that attribute),
the walk leaves the directory too".
The walk asks the question of every directory it would enter,
and the first directory it asks about is the claimed tree's own folder (`src/lean_removal/deletion_walk.rs:361` `delete_entry(claimed, &mut walk)`,
then `:196` and `:208`).
On a host where the answer is "cannot say" (`src/lean_mounts/is_a_file_system_mounted_there_now.rs:262` to `:267` for a mask without the attribute,
`:332` `Err(_) => return MountedNow::Mounted,` for a refusal),
every claim has already renamed the tree into the trash (`src/lean_removal/claim_into_trash.rs:173`),
the walk then leaves the tree's own folder,
the result is a partial removal of nothing,
with a line naming one part that stayed,
and the trash sweep leaves it again on every later pass (`src/lean_removal/trash_sweep.rs:243`).
Nothing is freed,
and the trash grows by a tree for each tree the pass judges removable.
The README says this much for the first two arms of the alpha.30 mend ("the mend of issue 6842 does not reach") and for this arm only "leaves the directory too".
This host (kernel 7.3.6) is not such a host:
the alpha.32 read asked the kernel about 17 mount points here and every answer carried the attribute,
and the kernel source I fetched sets the attribute for every file system (see "What holds up").

What is lost:
nothing is deleted;
disk is not freed.
Has a real run met it:
no.
Remedy by `SZ3`:
one sentence.
Reasoned from source.

## What the controls hold, and one line none reaches

The control of M-1,
`a_folder_bound_below_a_claimed_tree_is_left_and_every_file_of_it_stays` (`src/lean_removal_tests.rs:455`,
read whole),
builds a real bind mount in a user and mount namespace of its own,
asserts the mount point and the tree share a device number,
asserts the mount point shows the bound folder's file,
claims the tree,
removes it,
and then asserts every file of the bound folder is there,
that what the tree held outside the mount is gone,
and that a line names the mount point and says "is the root of a mount".
It can fail:
a walk that tested the device alone deletes the bound folder's files and the first assertion after the removal fails.
The repository's record says it was red at `d1e89d13ed` and green at `486a48a840` on a rented machine (the merge commit `6ded959952`);
I did not run it,
and that is that record's claim and not mine.
The helper that re-executes it cannot pass without running:
where no unprivileged user namespace is allowed it panics with the crate's not-run prefix
(`src/test_scratch/in_a_private_mount_namespace.rs:217` to `:250`),
and a run as root is refused by its guard (`:140` to `:170`).

The one line of the mend that no compiled test reaches is the shipped one:
`src/lean_mounts/is_a_file_system_mounted_there_now.rs:234`,
`return ask_the_kernel(folder) == MountedNow::Mounted;`,
under `#[cfg(not(test))]`.
The test build compiles the arm at `:217` to `:224` instead,
which returns `false` when no answer is installed and otherwise `answer.answer(folder) == MountedNow::Mounted`.
So a change of line `:234` to `false` leaves the suite green.
I read it;
it is the same call and the same comparison as the control's arm.
This is the same shape the alpha.32 read named for the release arm of the other question (`is_a_file_system_mounted_there_now`),
and it loses nothing today,
so by `SZ1` to `SZ3` it is one stated sentence and not a finding.

The two controls of 6892 (`src/lean_mounts_tests.rs:1916` and `:1968`) are built from a table's text with no mount and no daemon.
The first asserts the whole answer (`Absence::MaybeNotMounted` at the point with `WhyNotConfirmed::AnAutomountPointNothingIsMountedOver`) and the sentence "an automount whose daemon is gone answers as an absent folder does";
the second keeps the other arm (a file system mounted over the trigger,
the point named twice,
answers `Gone`) and uses a real stacked pair of lines from this machine's table.
Both can fail,
and the issue's closing comment says the first was red on the parent.
I did not run them.

## States that need two or more faults

Each is stated here as a limit the README should state,
and none is a finding.

1. An automount trigger with a file system mounted over it when the pass read the mount table,
   whose file system then expires during the pass,
   and whose daemon is then killed.
   Faults:
   the file system over the trigger leaves during the pass (1),
   the daemon is killed (2).
   Path:
   the table (read once at the start of a pass of up to five hours,
   `src/lean_mounts.rs:776` onward,
   `RUN_DEADLINE_SECONDS` at `src/lean_policy.rs:192`) names the point twice (trigger and file system),
   so `AutomountPointsNothingIsMountedOver` does not hold it (`src/lean_mounts/an_automount_point_nothing_is_mounted_over.rs:195` to `:207`);
   the kernel is asked and answers "mounted" because the trigger is a mount of its own (`absence.rs:432`);
   the arm answers `Gone` (`:494`) and the removal's last look asks the same question and gets the same answer.
   The mend of 6892 reads the table's text,
   and the table is the pass's first reading,
   not the kernel's present state,
   for this arm.
   An expiry is the file system leaving,
   which the project counts as a fault (state 2 of the alpha.32 read:
   "the file system leaving during the pass (2)"),
   so the state is two faults by the project's own count.
   Does the README state it?
   No.
   `README.md:2644` to `:2659` says the trigger is the root of a mount whether or not anything is mounted over it and what the table's line does,
   and nothing of this combination.
   One sentence is the size.
   What I could not settle:
   whether a direct trigger whose own point answers `ENOENT` (not only the folders below it) falls into another arm;
   that needs a catatonic autofs I did not build and a kernel file I did not fetch.
2. A mount made inside a trash entry at the instant between the walk's kernel question and its listing (`deletion_walk.rs:208` and `:230`).
   Faults:
   a mount made at a path nobody holds (1),
   at that instant (2).
   Does the README state it?
   No.
3. A directory of a trash entry swapped for a link between the walk's `lstat` (`:169`) and its `read_dir` (`:230`),
   which follows a link,
   by a process that writes into a claimed folder.
   Faults:
   that writer (1),
   at that instant (2).
   Unchanged by this release.
   The README states the interval for the claim's identity reads (`README.md:3898`,
   "The interval between the two reads is the one a swapped path has to fit in"),
   not for the walk.
4. The staleness of the table for the first two arms where the question cannot be asked (a kernel before `statx` or before 5.8):
   unchanged,
   two faults,
   stated at `README.md:2636` to `:2643`.
5. The states of the alpha.32 read's list that are not changed by this release,
   each still stated in the README at the tag (I grepped each sentence):
   a mount point that no pass ever saw mounted and no register names,
   with its file system away:
   accepted by the owner on 2026-12-01,
   `README.md:2842` to `:2848`;
   the register unreadable and the file system away:
   `README.md:2875` to `:2877` ("a register it cannot read keeps nothing"),
   and the page `doc/every-answer-of-gone-and-what-makes-each-certain-2026-12-01.md:122` to `:158`;
   a mount point this account may search and not list (mode `0o111`) that no reading names,
   with its file system away:
   two faults and an accepted never-seen-mounted;
   the page names it (`:160` to `:181`) and the README does not (`rg` for `0111` and "search but not list" over `README.md` finds nothing),
   so it is a limit the README should state,
   one sentence,
   and it was so at alpha.32;
   the record of mount points written with no lock by two passes at once:
   `README.md:2745` to `:2756`;
   the three clock states accepted on 2026-12-01 and the clock set back and forward:
   `README.md:3435` to `:3465`;
   a clock stepped forward while `/proc/uptime` cannot be read:
   `README.md:3409` to `:3415` ("a machine whose `/proc/uptime` cannot be read");
   a record of mount points an older release's power loss cut between two lines:
   `README.md:3650` to `:3665`;
   the staging-file reaper in another PID namespace:
   `README.md:3555` to `:3567` (issue 6865).

## The four states, counted

The four states are the alpha.32 read's section "The four states you sized,
counted".
None of them changed in code between the tags except state 2's third arm.

1. The instant between a pass's last look and its rename,
   reached by a lazy unmount:
   count unchanged.
   `src/lean_idle_trees/qualified_tree_removal.rs` and `src/lean_removal/claim_into_trash.rs` are token-identical between the tags (layout only).
   The alpha.32 read's argument stands on the order of the calls (lookup of the workspace first,
   kernel question second,
   `absence.rs:341` to `:432`);
   I agree I cannot make this instant a wrong removal.
   The 6856 page now says the same (`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`,
   diff read).
2. A tree below a mount point whose file system leaves during a pass,
   on the arms where the question cannot be asked:
   the refusal arm and the mask arm are unchanged (two faults each).
   The automount arm changes from one fault (alpha.32 L-1) to:
   no wrong removal for the state the read sized (table names the trigger once),
   and two faults for the state in "States that need two or more faults",
   number 1.
   So this release did change that count,
   by mending it.
3. The three clock states and the clock stepped back and forward:
   unchanged;
   `lean_clock.rs` and its record readers differ by layout only.
   The first three are the owner's accepted limits,
   one fault each;
   the fourth is two steps.
4. A Podman volume removed by creation age and the clock:
   unchanged in code (`src/lean_podman_cleanup/judgement.rs:114` to `:138`).
   The README now says what a person loses (L-2 of the alpha.32 read,
   mended in words;
   see below),
   so the question "does the README say plainly what a person can lose" is now answered yes for the contents and no for which sources protect a volume (L-2 here).

## What the alpha.32 read found, and what became of each

### M-1: the walk entered a mount of the same file system below a claimed tree: mended in code, in the README, and by a control

What the walk does now,
`src/lean_removal/deletion_walk.rs`:
- At an entry on another device (a mount of another file system,
  or a mount point whose file system is another one),
  `:187` `if metadata.dev() != walk.device {` leaves the entry and everything under it and pushes a line "is on device N and the claimed tree on device M" (`:188` to `:194`).
  That test comes first and is unchanged.
- At a directory that is the root of a mount on the same file system (a bind mount of a folder of the tree's own file system),
  `:196` enters the directory arm and `:208` `if crate::lean_mounts::a_mount_begins_at(path) {` asks the kernel before the mode is widened (`:215`) and before the listing (`:230`);
  on "mounted" it pushes "is the root of a mount below the claimed tree,
  or the kernel could not say it is not one,
  so neither it nor anything under it was removed" (`:209` to `:213`) and returns.
  The walk does not enter it,
  does not list it,
  does not change its mode,
  does not unlink under it.
  The mount point itself stays,
  which the kernel would require anyway (a mount point cannot be removed;
  the issue's own measurement on kernel 7.3.6 shows `Device or resource busy`).
- Where the kernel cannot say:
  `a_mount_begins_at` is `ask_the_kernel(folder) == MountedNow::Mounted` in the shipped build (`src/lean_mounts/is_a_file_system_mounted_there_now.rs:205`,
  `:234`),
  and `ask_the_kernel` (`:383` to `:405`) hands one `statx` return value to `the_answer_about_what_the_kernel_answered` (`:298` to `:343`).
  `Err(Errno::NOENT)` answers `NotMounted` (`:323`),
  which for the walk means the directory vanished after its `lstat` (`deletion_walk.rs:169`);
  the listing that follows then fails and is pushed as "could not be listed" (`deletion_walk.rs:242` to `:245`),
  a part that stays and removes nothing;
  every other refusal answers `Mounted` (`:332`);
  a mask without the mount-root bit answers `Mounted` (`:262` to `:267`).
  So the walk leaves the directory where the kernel cannot say,
  as the README says (`README.md:3931` to `:3936`),
  and L-3 says what that costs.
- A file with a file bind-mounted over it:
  `:266` `match fs::remove_file(path)` fails,
  and I expect `EBUSY` from `unlink` of a mount point (from my knowledge of `vfs_unlink`,
  not fetched,
  not run);
  the failure is pushed (`:269` to `:272`) and nothing under a file exists.
- Everything else of the walk is unchanged:
  `symlink_metadata` (`:169`),
  a link removed as a link (`:258` to `:273`),
  a mode widened only on a directory this user owns (`:104` to `:132`).

The kernel facts,
Fetched:
`fs/stat.c` of `master` (2026-12-02):
`vfs_statx_path` sets `STATX_ATTR_MOUNT_ROOT` when `path_mounted(path)` and always sets the attribute in `attributes_mask`,
whatever file system the path is on,
after `vfs_getattr` succeeds;
`statx_lookup_flags` sets `LOOKUP_FOLLOW` unless `AT_SYMLINK_NOFOLLOW` is given,
and the crate gives only `AT_NO_AUTOMOUNT` (`:357` to `:367`,
`:391` to `:396`),
so a link at the final component is followed (only the swap race above reaches it,
state 3).
A bind mount of a folder has `mnt_root` at the bound folder's dentry,
so its mount point answers "root of a mount".
This is the kernel on GitHub and not the one here.

Whether anything else walks a tree to delete it without that check,
Ran (`rg` over `src`,
tests left out,
for `remove_dir_all`,
`remove_dir`,
`remove_file`,
`unlink`,
`read_dir`,
`rename`,
`exchange`,
`WalkDir`) and Reasoned:
- Every deletion of a build tree,
  a unit,
  a verification record and a trash entry goes through `delete_claimed`,
  whose callers are `src/lean_idle_trees/qualified_tree_removal.rs:186`,
  `src/lean_unit_removal.rs:224`,
  `src/lean_run_records.rs:373` and `src/lean_removal/trash_sweep.rs:243` (all four read).
  So all four now carry the check.
- `fs::remove_dir_all` appears once,
  `src/journal_done_marker.rs:134`,
  on the wrapper's own completed journal folder (a folder the tool made),
  outside the cleanup.
- Flat removals of files or empty folders:
  `lean_service_units.rs:260` (the timer file),
  `lean_progress.rs:583` (a staging file),
  `lean_idle_trees.rs:517`,
  `lean_run_records.rs:419` and `lean_unit_removal.rs:256` (`remove_dir` of the empty trash),
  `shadow_identity/start_name_directory.rs:700` to `:705` (files of a folder it made).
- A toolchain is retired by `rustup toolchain uninstall <name>` and an image or volume by `podman rmi` and `podman volume rm` (`src/lean_run/toolchain_step.rs:154`,
  `src/lean_podman_real.rs:411`,
  `:423`):
  those programs delete,
  and I did not read their code.
- Walks that measure and do not delete cross mounts:
  `add_tree_bytes` (L-1 here).
  The activity read (`src/lean_build_trees.rs:200` to `:227`,
  `:260` to `:302`) reads only the newest time of the entries of a folder and can only raise it,
  so a mount there can keep a tree and never free one.

The README says it:
`README.md:3920` to `:3936` adds the paragraph,
and the sentence "so nothing outside the claimed entry is touched" (`:3919`) is now true of the code except for the measuring walk's figure (L-1).
The line that stays when the sentence is true:
the removal's own line names what stayed (`qualified_tree_removal.rs:211` to `:231`).

### L-1 of the alpha.32 read: an automount point whose daemon is dead answers `Gone`: mended for the state the read sized; two stated limits are not in the README

What answers what,
for a workspace below a trigger point:
- the entry's lookup answers `NotFound` (`missing`,
  `src/lean_identity.rs`,
  `NotFound` only;
  `absence.rs:341`);
- the nearest folder that is there is the trigger's point (`:366`);
- the mount table's own text names that point (`:420`,
  `:421`);
- the kernel is asked and answers "mounted" because a trigger is a mount of its own (`:432`;
  flags `NO_AUTOMOUNT` at `is_a_file_system_mounted_there_now.rs:357` to `:367`);
- the register of bind leads finds nothing (`:442` to `:449`) and the record is read (`:461`);
- and now the table's text is asked once more:
  the point's line must be of type `autofs` and the point must be named once (`an_automount_point_nothing_is_mounted_over.rs:165` to `:211`);
  if both hold the absence is kept (`absence.rs:480` to `:485`) with the line "the folder ... is the mount point of an automount trigger and no file system is mounted over it,
  and an automount whose daemon is gone answers as an absent folder does" (`:258` to `:265`);
  else `Gone` (`:494`).
The type is read from the first word after the ` - ` separator of the table's line (`src/lean_mounts/where_a_bind_mount_leads.rs:193` to `:200`,
  `:214`);
a path in `mountinfo` has its spaces escaped,
  so the first ` - ` is the separator.
A mis-read can only drop an `autofs` line (the state is then `Gone`,
  as in alpha.32) or keep more;
  no other type is read.
The kernel can tell neither case apart,
  and that is why the table decides.
README:
  `:2644` to `:2659` states what the code does,
  and it matches (I read each clause against `:480` to `:494`).
The state of the read is mended;
the two stated limits of 6892's closing comment (a healthy automount point that nothing has triggered and whose map entry was deleted keeps its idle tree;
  a build base that is itself such a point is unchanged) are in no file of the tag I could find (`rg` over `README.md` and the 6891 page for "untriggered",
  "map entry",
  "triggered"),
  only in the issue's comment,
  and both are on the keeping side.
The residual that needs two faults is state 1 of "States that need two or more faults".

### L-2 of the alpha.32 read: Podman volumes and image age: mended in words

`README.md:3144` to `:3158` (an image's age is its `Created` time,
built upstream for a pulled image,
"an image pulled today that was built a month ago is past the grace period the moment it is pulled") and `:3160` to `:3171` (a removed volume's contents and no `--force`).
Against the code:
`parse_images` reads `Created` (`src/lean_podman_real.rs:229`);
`remove_volume` runs `podman volume rm <name>` with no `--force` (`:419` to `:423`);
`judge_images` keeps an image used by a container,
within the grace period,
with a tag a current source names,
or the newest of its repository,
and removes the rest (`src/lean_podman_cleanup/judgement.rs:76` to `:98`),
which is the README's four conditions;
`judge_volumes` keeps a volume named by a reference or within the grace period (`:122` to `:135`).
All hold.
What the sentences do not say is L-2 here.

### L-3 of the alpha.32 read: sentences about the window of issue 6856: mended in part

The page `doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`:
the sentence "the tree was removed although its workspace only went away with its file system" is replaced by what the state measured has (a workspace never inside the file system) and "The wrong removal this page is about needs the workspace to be on that file system,
which no state here built";
"microseconds of one removal" is replaced by the span from `hold_the_mounts_at` to `drop(held_mounts)` with no figure.
I checked the span against the source:
`src/lean_idle_trees/qualified_tree_removal.rs:106` to `:107` takes the hold,
`:109` to `:114` the locks,
`:115` the second activity read,
`:139` the scan,
`:158` the identity read,
`:171` to `:175` the claim,
`:184` `drop(held_mounts);`.
The second bullet of the alpha.32 read's L-3,
the README's sentence,
is unchanged:
`README.md:2712` to `:2722` still calls "the instant between that last look and the rename" what is left and says "one unmount reaches it" and "the only way past both halves is a lazy unmount inside that one instant".
The alpha.32 read said no state it could construct is a wrong removal because of that instant,
and I agree,
so the sentence says more than any state shows.
Issue 6891's "Done means" asked only for the page,
so the round did what it was asked.
It is a Low in words,
no wrong removal,
and I do not list it as a finding of this read.

## What holds up

- The mend of M-1 does what its sentences say (see the long section above),
  only keeps more,
  costs one `statx` per directory entered (README says so;
  no figure of its own,
  and I measured none),
  and its control builds the state with a real mount.
- The mend of 6892 only keeps more:
  the one new answer is `MaybeNotMounted`,
  reached only when the point's own line is `autofs` and it is named once.
  `Absence::Gone` for a point named twice is held by the second control.
- The diff outside those two mends and their controls is layout and item order (59 files equal by token,
  35 by moved items,
  18 by braces) and the version in `Cargo.toml` and `Cargo.lock`.
  I found no token of a condition,
  a constant,
  an argument or a path that changed outside the two mends.
- Test-only code stays test-only:
  `INSTALLED_ANSWER`,
  `THE_FILE_SYSTEM_HAS_LEFT` and the answer installed for a control are `#[cfg(test)]` (`is_a_file_system_mounted_there_now.rs:419` to `:553`);
  the new namespace helper is a `_tests`-side module of `src/test_scratch`.
- The trash sweep deletes only entries named in the claim's own shape,
  three runs of digits and a rest (`trash_sweep.rs:103` to `:120`),
  by the same walk,
  so its entries carry the mount check too.
- The process scan and the build locks are unchanged and read as the README says:
  `lean_guard.rs:111` to `:149` takes the locks and scans,
  `lean_lock_probe.rs:150` to `:199` takes each lock file with `flock` without waiting and reads `/proc/locks` for waiters,
  `lean_proc_scan.rs:110` to `:129` blocks on a use under the entry or a match by device and inode in another mount namespace;
  the uninspectable processes are counted and do not block,
  as `README.md:3864` to `:3880` says,
  with the measured reason.
- The unit planners only choose what to claim:
  `lean_age_plan.rs:188` to `:251` (a unit with no hash file is kept,
  `:230` to `:237`),
  `lean_sweep_plan.rs:58` to `:98` (units of another compiler older than the grace period),
  `lean_size_caps.rs` (L-1 here).
  A unit whose claim fails midway leaves the items already claimed in the trash for the next pass's sweep (`lean_removal_claiming.rs:103` to `:117`,
  no rollback);
  that is a partial unit,
  a rebuild.
- The service file's limits and `RuntimeMaxSec` are as `README.md` says (`lean_service_units.rs:97` to `:134`).

## What I opened that the earlier reads did not

By a search of the five kept reads (alpha.28 to alpha.32) for file names,
a weak test:
`src/lean_sizes.rs` (named by none;
it is where L-1 is),
`src/lean_container_references.rs`,
`src/lean_service_units.rs`,
`src/lean_unit_reader.rs` (named only in the alpha.32 read's "not read at all" list),
`src/lean_proc_scan.rs`,
`src/lean_guard.rs`,
`src/lean_lock_probe.rs` (read whole as code lines),
`src/lean_unit_removal.rs`,
`src/lean_removal_claiming.rs`,
`src/lean_removal_decision.rs`,
`src/lean_sweep_plan.rs`,
`src/lean_size_caps.rs`,
`src/lean_age_plan.rs`,
the code lines of `src/lean_run_records.rs`,
`src/lean_run_steps.rs` (`:100` to `:270`,
`:330` to `:429`),
`src/lean_idle_trees.rs`,
`src/lean_idle_trees/tree_qualification.rs`,
`src/lean_idle_trees/qualified_tree_removal.rs`,
`src/lean_build_trees.rs`,
`src/lean_run/toolchain_step.rs`,
`src/lean_podman_cleanup/judgement.rs`,
`src/journal_done_marker.rs:60` to `:150` (the one `remove_dir_all`),
`src/lean_progress.rs:520` to `:600` (the staging reaper),
and the kernel's `fs/stat.c`.

## What I did not read or run, and why

Not run,
and not built:
no `cargo`,
no tests,
no `podman`,
no `mvm`,
no mount,
no clock set,
no program of the crate,
no autofs daemon started or killed.
The red and green runs of the two new controls,
and the whole-suite figures of the merge (1453 passed,
29 skipped),
are the repository's records and not mine.
No kernel behaviour of a catatonic autofs mount was fetched or run by me;
what I rely on about it is the 6892 round's and the alpha.32 read's fetch of `fs/autofs/waitq.c`,
which I did not repeat,
and the mend does not depend on it being exact because it only keeps.

README:
I read the diff of the README whole and these ranges whole:
`:2308` to `:2760`,
`:2835` to `:2860`,
`:2930` to `:2980`,
`:3000` to `:3030`,
`:3085` to `:3330`,
`:3331` to `:3470`,
`:3471` to `:3570`,
`:3650` to `:3665`,
`:3820` to `:3945`.
I did not read the rest:
`:1` to `:2307` (the wrapper's own part),
`:2761` to `:2834`,
`:2861` to `:2929`,
`:2981` to `:2999`,
`:3031` to `:3084`,
`:3571` to `:3649`,
`:3666` to `:3819`,
`:3946` to `:4575`.
So I cannot say no other sentence of the README says more or less than the code.

Code opened only by search or by the diff,
not whole:
`src/lean_keyed_folder.rs`,
`src/lean_age_record.rs`,
`src/lean_clock*.rs`,
`src/lean_policy.rs` (constants only),
`src/lean_text.rs`,
`src/lean_identity.rs`,
`src/lean_rustup_toolchains.rs` and its `pins` folder (only the uninstall call site),
`src/lean_build_trees/*` other than the diff,
`src/lean_podman_real.rs` and `src/lean_podman_cleanup/*` other than `judgement.rs` (by `rg` for the lines I quote).
Test bodies beyond the ones named were not read;
the earlier reads' tests are the rounds' own.

Documents read:
the alpha.32 read whole,
issues 6891 (body) and 6892 (body and closing comment),
the 6891 round's page from its start to `:370` and its headings,
the 6856 page's diff,
the owner's decision record's sections "The cleanup timer's bar",
"What the cleanup timer's bar counts" and the clock and record acceptances,
the earlier-reads page's bar passages (`:1` to `:18`,
`:3480` to `:3520`,
`:3855` to `:3900`,
and from the alpha.30 heading `:4035` to its end) and the alpha.2x sections only by heading.
I did not re-read the alpha.28 to alpha.31 reads.

Two questions I could not settle:
whether a direct automount trigger whose own point answers `ENOENT` in catatonic mode reaches another arm of `absence_of_the_path`,
and whether a real file bind-mounted over a file is refused by `unlink` on kernel 7.3.6 (I did not mount).
