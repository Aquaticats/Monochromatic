Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-01 as the reader wrote it,
with the line breaks this repository's Markdown linter asks for and no other change;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

FINDINGS:
1 High,
2 Medium,
5 Low A second pass by Claude Sonnet,
which did not write the code;
unapproved and non-final.

# Second-pass release read of `monochromatic-cargo-shadow` 0.1.5-alpha.31, against 0.1.5-alpha.30

Finished at 2026-12-01T22:37:02-05:00 (`date --iso-8601=seconds`).
Only the owner declares completion.
This is a second pass by a Claude model on a merge that another Claude Sonnet agent read first,
and the first read of this release by a vendor other than the writers'.
It is not an independent review.

Tags read:
`monochromatic-cargo-shadow-v0.1.5-alpha.30` (`2fd6822187`) and `monochromatic-cargo-shadow-v0.1.5-alpha.31` (`103cf56d95`).
Every path below is relative to `package/cargo-shadow/cli` at the newer tag.
Every line number is a line of the file as the newer tag holds it (read from an export of the tag,
never from a diff).
The crate has no `SPEC.md` at either tag (`git ls-tree` finds none),
so the README is the only statement of behaviour I could check.

How I know each thing:
"Reasoned" means I read the source and traced it,
and ran nothing of the crate.
"Ran" means a command of mine,
in my own scratch folder,
showed it.
I built nothing and ran none of the crate's tests,
for the reasons in the last section.

## The answer to the bar's question

The bar is a read that names no wrong removal in any state,
fault states included.

This release does not meet it,
by one finding:
H-1.
The mend of issue 6843 (a workspace reached through a bind mount) keeps the tree only while the record of mount points can be read.
When the record cannot be read,
the same state still answers `Gone`,
and the README says the opposite.
The state needs three things together (a bind of a folder whose file system is away,
a record that cannot be read,
a tree idle seven days),
so it is rare,
but the bar counts fault states and the unreadable record is a fault state this release itself made more reachable (a link at the record's name,
a text with no final line feed).

Everything else I found keeps more than it removes or is a wording fault,
except M-2,
which is the state of alpha.30's H-1 on a kernel older than 5.8 and which no sentence of the README says.

The changed areas the brief named mostly hold up;
the section "What holds up" says which and why.

## Findings

### High

#### H-1: a workspace below a bind mount point answers `Gone` when the record of mount points cannot be read

Where:
- `src/lean_mounts/absence.rs:409` to `:447`.
  The nearest existing folder is named by the mount table (`:409`,
  `:410`),
  the kernel says a file system is mounted there (`:421`),
  `named_where_a_mount_leads` finds nothing (`:431` to `:437`),
  and `:446` returns `Absence::Gone`.
- The arm that would keep this absence for an unreadable record is `:492` to `:497`.
  It sits after the arm above,
  which always returns,
  so it is never reached when the nearest existing folder is a mount point of the table.
- `src/lean_mounts/the_walk_over_the_folders_above_a_path.rs:198` to `:238` (`named_where_a_mount_leads`) asks the three readings about the folders where the bind leads,
  and `src/lean_mounts/a_reading_prepared_for_the_match.rs:140` makes a reading that could not be read an empty set of names,
  so the record contributes nothing and the register may contribute nothing either.
- `src/lean_mounts/remembered_mount_points.rs:408` to `:503` (`read_apart`) is what makes the record unread:
  a link at its name (`read_unlinked_regular_file` refuses it,
  `src/lean_text.rs`),
  a text that does not end with a line feed,
  and any open or read error.
- The consumers:
  `src/lean_idle_trees/tree_qualification.rs` (an `absence_of` answer of `Gone` qualifies the tree at seven idle days) and `src/lean_idle_trees/workspace_guards.rs:93` (`confirmed_gone`).
- The sentences this makes false:
  `README.md:2628` ("A record this pass cannot read keeps every absence it would have qualified open"),
  `README.md:2719` ("a pass whose record or table cannot be read keeps everything"),
  and issue 6844's Done means ("the record of mount points keeps every absence it would have qualified").

Input,
in the shape the crate's own controls use (`src/lean_mounts_tests.rs`,
function `a_bind_table`,
about `:1166`):
the mount table text is the two lines `36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw`
and `106 46 8:1 /data/x/y /mnt/b rw,relatime - ext4 /dev/sda1 rw`,
`/mnt/b` is a folder that exists and `/mnt/b/ws` is not there,
the register names nothing,
and `lean-mount-points` in the state directory is a link (or is a text without its final line feed,
or a file the account may not read).
A ledger names `/mnt/b/ws` and its tree has been idle eight days.
This is the state of issue 6843 (the bind was made while the dataset at `/data` was away) with the one change that the record is unreadable.

What happens:
`absence_of("/mnt/b/ws")` walks as follows.
`missing` is true.
The nearest existing folder is `/mnt/b`.
No folder between the path and it is named.
The table was read.
`/mnt/b` is named by the table,
`statx` says it is a mount root,
so the arm at `:421` is taken.
`named_where_a_mount_leads` finds the bind's source `/data/x/y`,
asks `/data/x/y`,
`/data/x`,
`/data` and `/` of the table (`/` is mounted now and is passed over,
`/data` is not in the table),
of the register and of the record (empty,
because unread),
and answers nothing.
The arm returns `Gone`.
The tree is removed with the line "its workspace is gone".
The pass does print the reading note for the record at its start (`src/lean_mounts.rs:469` to `:495`),
and still removes.

What should happen:
`MaybeNotMounted` with `TheRecordCouldNotBeRead`,
the answer the same pass gives for every other folder when the record is unread (`:492`).
The base question gives it already:
`file_system_not_mounted_at` ends with the record check (`:645` to `:650`),
so only this arm is wrong.

Why no control holds it:
every control of issue 6843 hands in a readable record (`src/lean_mounts_tests.rs` bind controls,
`src/lean_idle_trees_tests.rs:1954` to `:2041`),
and the controls that hand in an unreadable record (`src/lean_mounts_tests.rs:230`,
`:606`) use `MountTable::from_parts` with no bind line.
`rg` for `NotRead` over `src/lean_mounts_tests.rs`,
`src/lean_idle_trees_tests.rs` and `src/lean_mounts/where_a_bind_mount_leads_tests.rs` finds no test that combines a bind table with an unreadable record.

Not new in kind:
alpha.30 answered `Gone` for this state whatever the record said (H-2 of that read).
What is new is the claim that it is mended,
and the new unreadable states (a link,
no final line feed) that reach it.

Grade:
High,
a wrong removal in a fault state,
which the bar counts.
Likelihood is low (three conditions together).
Reasoned from source;
not run.

### Medium

#### M-1: descriptor 9 taken by the caller, on a host whose manager refuses `RuntimeMaxSec=`, fails every bounded call and runs the command no time

Where:
- `src/scope_start_mark.rs:205` (the number is 9) and `:344` to `:386` (`a_channel` answers no channel when the descriptor it gets is not 9).
- `src/bounded_run_fallback.rs:144` to `:260`.
  When the launcher's refusal words come back and the verdict is not `DidNotRun`,
  `:219` to `:238` prints one line and returns the launcher's own failed output,
  and `remember_the_deadline_refusal` at `:239` is never reached,
  so every later bounded call of the process repeats the refused start.
- `src/control_group.rs:476` puts the marker in front of the command only when a descriptor was given,
  so no byte is written and the verdict is `Unknown`.
- The sentences it falsifies:
  `README.md:1603` ("a start whose mark cannot be given that number is a start with no mark at all,
  which is `Unknown` and runs the command once"),
  and the doc comments at `src/scope_start_mark.rs:185` and `:195` ("the command still runs,
  once").
- The control for the no-channel start,
  `src/scope_start_mark_tests.rs:829` to `:935`,
  asserts at `:930` to `:934` that no line about a start not run again was said "where nothing was refused".
  It never meets a refused deadline,
  so the state below is held by no control.

Input:
a caller that leaves descriptor 9 open when it starts the shadow,
which is an ordinary shell idiom (`( flock 9; cargo build ) 9>/path/to/lock`),
on a host whose manager refuses `RuntimeMaxSec=` on a scope.
The README dates the scope deadline to systemd 244.
The release measured AlmaLinux 8.10 with systemd 239.
The original report attributed two Ubuntu 26.04 failures to its systemd 259 user manager.
Correction by Codex at 2026-12-13T07:15:07+00:00,
pending review.
The [matched check][matched-manager] showed two Ubuntu 26.04 managers accepting the setting.
The old messages alone cannot identify the emitter.
The input here remains hypothetical on that Ubuntu image.

[matched-manager]: what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md

What happens:
`F_DUPFD` answers 10 where 9 is held (I ran it:
first 9,
second 10).
`a_channel` answers no channel,
the start is refused by the launcher before any command runs,
the verdict is `Unknown`,
the run prints "the words of a refused scope deadline came back from a start that is not shown to have failed" and gives the launcher's failure as the answer.
For the install step this is the visible effect issue 6849 describes:
the step "did not complete",
`--locked` is added,
and the person's cargo stops with its own lock error where it would have changed `Cargo.lock`.
The command of the bounded call ran zero times,
not once.

What should happen:
either the sentences say the command may not run when the host refuses the deadline and descriptor 9 is taken,
or the number is chosen from the descriptors the process holds (a free one at or below 9) instead of failing when 9 is busy.

Before this release the same arm was reached only by a descriptor limit under 201 or a pipe that could not be made,
so a caller's open descriptor never reached it.
The low number is what turned it into an ordinary state.

Grade:
Medium.
A person sees the line and the failure,
and can work around it (do not hand the shadow descriptor 9,
or use a manager from 244 on).
The person's own cargo still starts.
Reasoned from source;
the `F_DUPFD` fact ran.

#### M-2: on a kernel before 5.8 the mend of H-1 of alpha.30 does nothing, and no sentence of the README says so

Where:
- `src/lean_mounts/is_a_file_system_mounted_there_now.rs:237` to `:242`:
  when the kernel's attribute mask lacks `STATX_ATTR_MOUNT_ROOT`,
  the answer is `Mounted`,
  which is what alpha.30 answered for every folder the table named.
- The round's own page says so and says no control holds it:
  `doc/the-file-system-that-left-during-a-pass-2026-12-01.md:597` to `:601`.
- `README.md:2557` to `:2606` states the mend flatly ("Every pass asks the kernel about a folder at the moment it would otherwise answer on the table alone") and names no kernel.
- `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md:51` to `:57` says `STATX_ATTR_MOUNT_ROOT` is "Linux 6.11 and later" and that a negative answer "cannot tell an unmounted dataset from a folder".
  `statx(2)` on this machine says "since Linux 5.8" (I ran `man 2 statx`),
  the code and the round page say 5.8,
  and the crate now acts on the negative answer.

Input:
a kernel before 5.8 (the AlmaLinux 8.10 host the round measured the marker on runs kernel 4.18.0-553,
`README.md:1584` to `:1586`;
whether that kernel reports the bit was not asked),
the state of alpha.30's H-1 (the table lists `/data/w`,
the file system is unmounted two hours into the pass,
a tree whose ledger names `/data/w/proj` has been idle eight days).
`statx` answers,
the mask lacks the bit,
`Mounted` is returned,
the arm answers `Gone`,
the tree is removed.

Grade:
Medium.
On such a kernel the consequence is the wrong removal of alpha.30's H-1,
silently.
I grade it Medium for this release because the owner's kernel here reports the attribute (7.3.6),
the round page states the limit openly,
and the defect is the README's silence and the page's wrong version,
plus the missing control for the fallback arm.
Reasoned from source;
the `statx(2)` version ran.
My recollection that the kernel sets the mask bit for every `statx` whatever the request mask is not re-read from kernel source.

### Low

#### L-1: the staging-file reaper takes `/proc/<number>` in its own PID namespace for the writer's liveness

Where:
`src/lean_progress.rs:522` to `:588` (`remove_the_staging_files_of_processes_that_are_gone`),
`:675` to `:684` (`a_process_with_this_number_is_running`),
`README.md:3374` to `:3390`.
The control,
`src/lean_progress_tests.rs:650` to `:750`,
uses a number above `pid_max` for a dead writer and its own number for a live one.
No control uses a writer from another PID namespace or a process with no procfs.

Input:
two copies of the tool share one state directory from different PID namespaces (a container or a sandbox with the home folder shared),
or a process runs where `/proc` is not mounted.
One copy is between its create of the staging name and its rename (a few milliseconds) when the other reaches `save_staged`.
The other copy looks up the first's number in its own `/proc`,
finds none,
and removes the first's file.

What happens:
the first copy's rename fails,
it prints that the record could not be kept,
and the old record stays.
Nothing else is lost,
no tree is removed,
and the loss is one write with a line.
I ran the namespace fact:
a live host process had `/proc/<pid>` in the host and none inside `unshare --user --pid --fork --mount-proc`.

What should:
the Done means of issue 6845 says "without removing anything a running pass of another copy is writing".
That holds in one PID namespace only,
and the README sentence (`:3377` to `:3379`) does not say so.

Grade:
Low.
Fact ran;
the cross-namespace use of one state directory I did not find evidence for,
only the possibility.

#### L-2: a read error that will not pass is called one that will

Where:
`src/lean_clock_record_reading.rs:267` to `:308`.
Every error number except five (`EACCES`,
`EPERM`,
`EISDIR`,
`ELOOP`,
`ENOTDIR`) is `MayPass`,
and the line for `MayPass` (`:361` to `:363`) says "the read failed and the record did not,
so the next pass reads that file again" and asks nothing of a person.

Input:
a Unix socket at `lean-clock` (the open answers `ENXIO`),
a stale network file handle (`ESTALE`),
or an input error that repeats on one bad sector (`EIO`).
Every pass withholds every age and prints that line,
and no pass ever reads the file.
The pass is safe (it removes nothing),
but the cleanup stops for good and the line tells a person to do nothing.

What should:
the fallback for an error not on the passing list is the cannot-pass line,
or the line says that if it repeats the file is to be looked at.

Grade:
Low.
This is what is left of L-4 of alpha.30 after its mend:
the two kinds are told apart,
with the passing kind as the default.
Reasoned from source.

#### L-3: sentences that say more than the code or the measurement does

Each is a place a person or a later reader meets a statement the code does not make true.

- `src/lean_mounts.rs:483` to `:486`:
  the reading note for the mount record says that when the record cannot be read "a folder that holds what was written into an unmounted mount point reads as a folder a workspace was deleted from".
  The code keeps those folders (`src/lean_mounts/absence.rs:492` to `:497`).
  The only state where an unreadable record gives `Gone` is H-1 above,
  and the note does not describe that either.
  The sentence is unchanged from alpha.30.
- `src/lean_mounts/remembered_mount_points.rs:41` to `:44`:
  the record is read "as a regular file this user alone wrote".
  `read_unlinked_regular_file` (`src/lean_text.rs`,
  `open_regular`) refuses a link and a non-regular file and checks neither owner nor mode.
  The same is true of the three records beside it,
  so the sentence overstates all four.
- `src/lean_policy.rs:52` to `:64` and `doc/how-a-pass-tells-its-own-clock.md:81` to `:89`:
  "at least six thousand times that drift".
  The tolerance is 60 s and the measured drift is under 0.01 s in 600 s (I recomputed it from `doc/the-drift-of-the-two-clocks-2026-12-01.tsv`:
  wall 600.044 s,
  boot clock 600.05 s),
  so the ratio compares a bound on a span between two passes with a drift over 600 s.
  The tolerance holds for passes minutes apart;
  for passes days apart the sentence is not shown.
- `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md:51` to `:57` (M-2):
  wrong kernel version,
  and a framing the crate no longer follows.

Grade:
Low.

#### L-4: the guard that every variant of `RunError` is constructed counts a mention in a pattern or a test file as a constructor

Where:
`src/run_error_construction_tests.rs:339` to `:365` (`places_that_construct`;
its doc says "the crate's shipped code") and `src/test_scratch/source_tree_files.rs`,
which lists every file under `src`,
`*_tests.rs` included.
`lines_that_construct` counts any line whose code text contains `RunError::<variant>`,
so a `match` arm such as `error @ RunError::TimedOut {` in `src/git_base.rs:216` counts.
A variant that is only matched,
or only built in a test,
passes.
Today every variant has a shipped constructor (I checked each with `rg` outside the tests:
`Io`,
`TimedOut`,
`NotQuiescent`,
`IncompleteOutput`,
`IncompleteInput`,
`RouteRefused`),
and the old `TheDeadlineWasRefused` was written in no other file,
so the guard would have caught it.
It proves less than its name says.

Grade:
Low.

#### L-5: where a bind mount leads is worked out by comparing every mount line with every other, twice per pass, and the cost was measured only on a table with no bind

Where:
`src/lean_mounts/where_a_bind_mount_leads.rs:316` to `:394` (two nested loops over the lines;
pairs on one device do a prefix test,
a join and a `Vec::contains`),
called from `src/lean_mounts.rs:339` to `:354` (`real`) and again,
with the answer thrown away,
from `src/lean_mounts.rs:714` (`remember_what_is_mounted`).
The round page measures a dry pass over 4,001 trees "because no bind mount stood above any of those trees" (`doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md:165` to `:169`);
that measures the lookups and not the build of the table.

On this machine the table has 41 lines and at most two share a device,
so nothing is slow here (I counted,
I did not time anything).
On a host with thousands of mounts of one file system (many bind mounts of one root file system) the work grows with the square of that count,
each time the table is read.
Nothing was timed for such a table,
and I did not time one.

Grade:
Low,
a cost not measured at the size where it grows.

## What the alpha.30 read found, and whether a merge mended it

H-1 of alpha.30 (a file system unmounted during a pass reads as mounted),
issue 6842:
mended for kernels from 5.8.
`src/lean_mounts/is_a_file_system_mounted_there_now.rs:192` to `:257` asks the kernel about one folder (`statx`,
`AT_NO_AUTOMOUNT`,
`STATX_ATTR_MOUNT_ROOT`),
`src/lean_mounts/absence.rs:421` to `:461` and `src/lean_mounts/the_walk_over_the_folders_above_a_path.rs:252` to `:325` use it in both places the table's reading used to decide,
and the pins and the base question read the same walk (`src/lean_rustup_toolchains/pins/pin_sources.rs:322`).
Each tree is judged and removed in turn (`src/lean_idle_trees.rs:328` to `:470`),
so the window between the last look and the removal is one tree's protocol,
which README `:2601` to `:2605` states.
Not mended before 5.8 (M-2).

H-2 of alpha.30 (a path reached through a bind mount),
issue 6843:
mended while the record is readable,
not mended when it is not (H-1 here).
The fourth field of the table line and the other mounts of the same device place the source folder (`src/lean_mounts/where_a_bind_mount_leads.rs:316` to `:394`),
and `named_where_a_mount_leads` asks the register and the record about the folders at or above it.
Checked by trace:
a bind made while the dataset was away (source on the root file system) is kept when the record names the dataset;
a bind of a folder of a file system mounted now is still `Gone` (correct,
the bind keeps that file system alive);
a bind of a bind needs no second level,
because the fourth field is always relative to the file system's own root;
a bind whose file system has no other mount in the table leads nowhere and answers `Gone` (correct for the same reason).

M-1 of alpha.30 (a record cut short inside its last line still parses),
issue 6844:
mended.
Clock record:
`src/lean_clock.rs` `parse_record` refuses a text without a final line feed.
Access record:
`src/lean_age_record.rs:112` to `:116` the same.
Mount record:
the last line is a mark (`src/lean_mounts/remembered_mount_points.rs:119`,
`:319` to `:327`),
and a text without a final line feed is refused (`CutShort`).
Every older writer I checked ends its text with a line feed (`record_text` of the clock record,
the mount record and the access record at alpha.30),
so no whole older record is refused for this.
The state that stays open is the one the owner accepted:
an older release's mount record cut exactly between two lines carries no mark and is read as whole
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the section at line 5912 of that file at the tag,
written 2026-12-01T16:05:08-05:00;
the owner chose "Stated limit (Recommended)").
That state stands in this release as a stated limit of the bar,
not as a finding.

L-1 of alpha.30 (a failed staged write leaves its staging file),
issue 6845:
mended.
`src/lean_progress.rs:420` to `:442` removes the staging file when the rename fails and `:723` to `:741` when the write or the sync fails (control `a_write_that_failed_leaves_no_staging_file_behind`),
and the reaper at `:522` to `:588` removes the files of killed passes (with L-1 above for the namespace case).

L-2 of alpha.30 (the mount record follows a link;
a line feed in a mount point splits it),
issue 6845:
mended.
The record is read with `open_regular(path, false)` (`O_NOFOLLOW`,
regular file only),
and `remember` writes nothing over a record it could not read (`src/lean_mounts/remembered_mount_points.rs:544` to `:549`).
A folder with a line feed or a final carriage return is left out and named in one line (`:691` to `:727`,
`:589` to `:603`).
I note that the "not valid UTF-8" arm of `why_not_one_line` cannot be reached from the mount table,
because the table is read with `read_to_string` and unescaped lossily (`src/lean_mounts.rs:519`,
`src/lean_mounts/declared_and_mounted.rs`);
it is a dead arm and harmless.

L-3 of alpha.30 (`RunError::TheDeadlineWasRefused` never constructed),
issue 6845:
mended,
by removal.
`rg` finds the name only in documents and in the guard's own doc.
The guard is L-4 above.

L-4 of alpha.30 (the unreadable-record line says no later pass reads the file,
for every error):
mended in part.
The two kinds are told apart (`src/lean_clock_record_reading.rs`),
with the passing kind as the default (L-2 above).

Question 1 of alpha.30 (does `ENODEV` on a control-group file mean the group holds no task),
issue 6847:
answered in the README (`README.md:1255` to `:1310`) from kernel source lines at v7.3.5 and from measurements on rented machines.
I did not open the kernel source and did not re-measure.
The reasoning is consistent with what I know of `cgroup_destroy_locked` (removal refuses while the group is populated) and of kernfs answering `ENODEV` through a descriptor of a removed node.
The one `ENODEV` that can come while a task lives (`pids.peak` after a controller is disabled in an ancestor) is handled by opening that file afresh and reading it only after `populated 0` (README text,
measured by the round).

Question 2 of alpha.30 (does every systemd keep descriptor 200 open into the marker):
answered by measurement on systemd 239,
255 and 259 with the line through a real `systemd-run --user --scope`.
The measurement used bash as the shell on all four hosts.
Dash was run on one host (Ubuntu 26.04) directly with a pipe,
not through a real scope (`doc/the-scope-starts-mark-and-the-descriptor-a-posix-shell-can-name-2026-12-01.md:196` to `:353`,
and the README at `:1558` to `:1600`).
So dash under a real scope at descriptor 9 is deduced from two separate measurements,
not run as one.
Managers other than 239,
255 and 259 were not measured;
a manager that closes inherited descriptors would make the marker's `printf x 1>&9 || exit 1` end every bounded call with status 1 and no refusal words,
so no retry.
That risk is the alpha.30 question and it is no smaller now.

Issue 6849 (dash refuses `1>&200`):
the code is mended (the number is 9,
`src/scope_start_mark.rs:205`).
The issue is still open on GitHub (`gh issue view 6849`),
on purpose:
the merge `d3b3e0d611` says "NO Closes line:
the report puts the design choice to the owner".
The owner's choice among the repairs the issue lists is therefore still pending,
and M-1 above is a cost of the one the round took.

Carry-overs from the alpha.29 read that the alpha.30 read marked "left" and that this diff touches:
L-4 (the clock tolerance measurement does not reconcile):
mended in words and data (`src/lean_policy.rs:52` to `:64`,
the new `.tsv`),
with the ratio wording in L-3 here.
L-5 (README says an unreadable register keeps everything):
mended in words (`README.md:2719` to `:2722`).
L-8 (tests that reach `pass_now` write the real `lean-clock`):
mended by issue 6854 (below).
L-9 (a killed pass leaves a clock staging file for ever):
mended by the reaper.
L-10 (two README sentences say more than the code):
mended in words (`README.md:762` to `:772`,
and the clause on a record older than a boot).
L-11 (the mount record is read,
extended and written with no lock):
left,
not stated.
Two passes that each see a different new mount point,
one after the other's read,
leave the later writer's file and the first's line lost.
`README.md:2719` still says no pass drops a line.
I did not re-trace the other two carry-overs the alpha.30 read marked left (L-1 reboot read by a smaller uptime only,
L-2 the sweep budget line);
this diff does not touch them.

## What holds up

- The kernel question (issue 6842) is the right shape.
  One `statx` of one path,
  which `statx(2)` documents as the attribute for "the file is the root of a mount",
  answers "no" only on a positive answer,
  and treats an error other than `ENOENT`,
  an older kernel and a refusal as "the reading stands".
  A dead FUSE mount (`ENOTCONN` on the mount point) is not read as unmounted,
  and by my reasoning a path under it answers an error that is not `NotFound`,
  so `missing` (`src/lean_identity.rs:92`,
  `NotFound` only) is false before the question is asked.
  That reasoning about FUSE is not run.
- The bind matcher (issue 6843) is correct for a readable record in every state I constructed:
  bind of a dataset's subfolder,
  bind of a bind,
  one file system mounted at two folders,
  a file system with no other mount,
  a mount point whose name holds a space.
  It asks only folders above where the bind leads and follows one bind,
  which is enough because the table's fourth field is already relative to the file system's own root.
- The mark of a whole record (issue 6844) is read in the safe direction for every state except the one the owner accepted.
  A cut-short mount record withholds with a line that names the repair.
  The record this release writes is read by alpha.30's parser,
  which a control holds frozen
  (`the_parser_of_0_1_5_alpha_30_reads_every_folder_this_writer_wrote_and_ignores_the_mark`),
  and by alpha.29's by the same reader shape (the mark is a comment line);
  I did not see a frozen alpha.29 parser.
- The staged write (issue 6845) removes its own file on every failure path I traced,
  and the reaper removes only names of the four records,
  a number and a count,
  and never `lean-progress.new`.
- The guard of issue 6854 is compiled for tests only.
  `src/lib.rs:445` to `:446` declares `mod test_scratch` under `#[cfg(test)]`,
  and the single use in shipped code is `src/lean_progress.rs:145` to `:148`,
  itself `#[cfg(test)]`.
  `state_directory()` is the one resolver of the state directory for the lean passes (`rg` finds four callers,
  all lean code:
  `src/lean_clock.rs:507`,
  `src/lean_run/mechanism_dispatch.rs:178`,
  `src/lean_run.rs:229`,
  `src/lean_mounts.rs:586`).
  Every lean run of the integration tests goes through `tests/lean.rs:176` to `:186`,
  which sets `HOME` and `XDG_STATE_HOME`.
  The shim tests never resolve the state directory (no caller outside lean).
  The answer installed for a test's mount question (`INSTALLED_ANSWER`) is `#[cfg(test)]` and the shipped arm is `ask_the_kernel` alone.
  Nothing of it reaches a release build.
- The marker line works as claimed where I could run it.
  I ran `printf x 1>&9 || exit 1; exec 9>&-; exec "$@"` under bash and under zsh invoked as `sh`,
  with descriptor 9 pointing at a file:
  each wrote one byte and the command saw descriptors 0 to 3 only (no 9).
  With no descriptor given,
  the launcher omits the marker (`src/control_group.rs:476`),
  so no byte is ever written onto a descriptor that belongs to someone else.
  I did not run dash:
  it is not installed here,
  and the crate's dash control prints that it did not run on such a host.
- The stop line of issue 6767 and the extra clause in `src/arrival.rs` only add a sentence,
  built from the same `File::open` the lookup makes.
- Removing `RunError::TheDeadlineWasRefused` leaves no reference.
- The clock record's tolerance data reconciles with the number in the code.

## What I did not read or run, and why

Not built,
not tested:
the crate's `mise run //package/cargo-shadow/cli:test` takes no argument (its description says so),
so a filtered run would have been the whole suite,
and the main checkout is at `HEAD`,
where `src/lean_mounts/is_a_file_system_mounted_there_now.rs` and its tests differ from the tag (issue 6857).
I would have had to build raw `cargo` in a copy.
The rounds' own record is a whole-suite run of 1392 passed and 28 skipped on the workstation (`doc/the-file-system-that-left-during-a-pass-2026-12-01.md:544`);
I did not repeat it and the green run proves nothing about H-1,
M-1 or M-2 above,
which no control holds.

What I ran,
all in `~/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.31-2026-12-01/probe/` or read-only:
the marker line under bash and under zsh as `sh`;
`F_DUPFD_CLOEXEC` from 9 with 9 held (answers 10);
a live process looked up by number in a new PID namespace (`unshare --user --pid --fork --mount-proc`,
a few seconds,
nothing left running);
`man 2 statx`;
a count of the lines of `/proc/self/mountinfo` and of the mounts sharing a device (counts only,
nothing printed);
the arithmetic of the drift table.
I started no unit,
no scope of the service manager,
no guest and no rented machine.

Read whole at the newer tag:
`src/lean_mounts.rs`,
`src/lean_mounts/absence.rs`,
`the_walk_over_the_folders_above_a_path.rs`,
`where_a_bind_mount_leads.rs`,
`is_a_file_system_mounted_there_now.rs`,
`remembered_mount_points.rs`,
`src/lean_progress.rs`,
`src/lean_clock_record_reading.rs`,
`src/scope_start_mark.rs`,
`src/test_scratch/stated_state_directory.rs`.

Read as code only (comment lines stripped),
whole otherwise:
`src/lean_text.rs`,
`src/lean_age_record.rs`,
`src/lean_mounts/a_reading_prepared_for_the_match.rs`,
`declared_and_mounted.rs`,
`src/bounded_run_fallback.rs`,
`src/bounded_run_deadline_refusal.rs`,
`src/run_error_construction_tests.rs`,
`src/test_scratch/source_tree_files.rs`.

Read in part:
`src/control_group.rs:395` to `:530`,
`src/bounded_run_start.rs:370` to `:531`,
`src/lean_idle_trees.rs:280` to `:470` (code lines),
`src/cargo_run.rs:215` to `:290` (code lines),
`tests/lean.rs:165` to `:190`.

Read by diff only:
`src/lean_clock.rs`,
`src/shadow_identity/arrival_stops.rs`,
`src/arrival.rs`,
`src/lean_policy.rs`,
`src/lib.rs`,
`src/shadow_identity.rs`,
`src/bounded_run/bound_and_error.rs`,
`tests/lean.rs`,
`tests/never_start_another_shadow.rs`,
`Cargo.toml`,
`Cargo.lock`.
`src/lean_mounts_tests.rs` was read by its added lines with comments removed.
The README was read by its whole diff (537 lines) and,
outside the diff,
at `:1596` to `:1616`,
`:2536` to `:2634`,
`:2714` to `:2722`.

Documents read:
`doc/second-pass-read-of-0.1.5-alpha.30-of-2026-12-01.md` (whole),
`doc/the-file-system-that-left-during-a-pass-2026-12-01.md:270` to `:650`,
`doc/the-scope-starts-mark-and-the-descriptor-a-posix-shell-can-name-2026-12-01.md:196` to `:353`,
`doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md:30` to `:180`,
`doc/the-drift-of-the-two-clocks-2026-12-01.tsv`,
the decision record section at line 5895 to 6014 of the owner-answers file,
and the seven issues' bodies and Done means.

Not read:
the test files other than the controls named above (their names were listed with `rg`,
bodies read only where a finding rests on one);
`src/lean_idle_trees_tests.rs` and `src/lean_build_trees_tests.rs` beyond the lines cited;
`tests/never_start_another_shadow/a_copy_that_cannot_read_its_own_file.rs`;
the pages of the rounds on issues 6843,
6844,
6845,
6854 and 6849 beyond what is cited,
and the page on the kernel's clock flag (1193 lines);
the kernel source behind the `ENODEV` claims (v7.3.5),
which I could not open and did not re-measure;
`src/lean_clock.rs` outside its diff,
so the clock rule itself (steps,
reboot,
tolerance) was not re-traced;
the other words-against-code items of the alpha.30 read (its items 3 and 9 to 12),
which this diff may or may not touch.
