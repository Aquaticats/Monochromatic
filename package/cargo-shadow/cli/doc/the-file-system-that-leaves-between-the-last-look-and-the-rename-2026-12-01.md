# The file system that leaves between the last look and the rename

Status:
**unapproved and non-final**.
Written by the round that answers issue 6856,
the window issue 6842 left open.
The owner declares completion.
Every sentence of the issue's "Done means" holds on this branch,
and the round's last commit says so in its body.

## What this round answers

Issue 6856:
the cleanup pass asks the kernel,
at the moment its rule would answer on the mount table alone,
whether a file system is still mounted at a folder the table named
(merge `37170653dd`,
issue 6842).
The removal that follows that question is a protocol of several steps
(`src/lean_idle_trees/qualified_tree_removal.rs`):
the profile directories' locks,
the tree's activity read again,
a scan of every process,
the tree's identity read,
and the rename into the trash.
A file system unmounted inside that protocol was still read as mounted.
The state this page measured has a tree whose ledger names `<world>/data/ws`,
a workspace that was never inside the file system mounted at `<world>/data`,
so the pass read that workspace as gone before the unmount and after it,
and the tree that went was one this removal was right to remove.
What the page measured is that a file system can leave inside the protocol and the arm goes on answering `Gone`.
The wrong removal this page is about needs the workspace to be on that file system,
which no state here built.

The bar this counts against is the project's own
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The cleanup timer's bar"),
and its rule for a finding is that it goes to a fix round and a new alpha.

The base this round works on is commit `85ce34dfd5` of `main`.
The three merges this round read first are `37170653dd` (the question,
issue 6842),
the merge of issue 6843 (a workspace reached through a bind mount)
and the merge of issue 6857 (the three arms of the question held by controls).

This page is the round's report,
one section per step of the brief.

## Step 1: the state built for real, and the pass on the branch before the mend

The machine was `vv-6856-r1`,
an OVHcloud `b3-8-flex` rented for this round and destroyed by it:
an Ubuntu 26.04 LTS (`resolute`) image of two virtual processors,
7,746 MB of memory and 48 GB of disk,
running `7.0.0-28-generic`.
It carries the toolchain the repository's `toolchain.lock.json` names,
`rustc 1.102.0-nightly (2be539647 2026-11-29)`,
built by `keep/prepare-the-rented-machine.sh`
(`keep/rented-machine-the-preparation.log`,
`keep/rented-machine-the-readings.log`).
The crate was never compiled on the workstation.

The state,
built by `keep/the-state-between-the-question-and-the-rename.sh`
(a 128 MiB file,
`mkfs.ext4`,
`losetup`,
mounted at `<world>/data`,
a tree whose ledger names `<world>/data/ws`,
which is not inside that file system,
so the rule answers `Gone` while the kernel says a file system is mounted at `<world>/data`):

- the pass is `cargo-shadow lean run --only trees`,
  started inside the checkout it reads;
- the tree's profile directory holds `.cargo-build-lock` as a **FIFO**,
  and the removal opens every lock file before it takes the flock,
  so the pass stops **inside its own protocol**:
  after the rule answered and before the rename.
  This is the seam the crate's own tests already use for a lock that cannot be taken,
  read from the source (`src/lean_lock_probe.rs`,
  `lock_profile_directory`,
  `File::open(&path)` before `flock`);
- the kernel's own record of the process proves the position:
  `/proc/<pid>/wchan` reads `wait_for_partner`,
  `/proc/<pid>/syscall` shows system call 257 (`openat`),
  and `/proc/<pid>/stat` shows state `S`.
  No sleep decides the order and nothing is run repeatedly to meet the window:
  the pass waits on a pipe because the file it opens is a pipe,
  and the script polls one file for at most 30 s.

At that moment the script prints,
from `keep/step-1-the-state-before-the-mend-an-ordinary-unmount.log`:

- `the pass is held inside its own removal, after the rule's question and before the rename`;
- `the kernel says this process waits in: wait_for_partner`;
- `the file system the workspace is on is still mounted:` `<world>/data is a mountpoint`,
  one mount table line;
- then the unmount:
  `an ordinary unmount answered: 0`,
  `not a mountpoint: <world>/data`,
  `mount table lines naming <world>/data: 0`,
  `entries in the bare mount point: 0`,
  `the workspace answers No such file or directory`;
- then the pass is let go by opening the FIFO for writing once,
  and it answers 0 with
  `removed tree <base>/ab/00000000067932 (device 2049 inode 509094): its workspace <world>/data/ws is gone; idle for 864000 s, longer than 604800 s`,
  `idle trees: 1 of 1 trees judged; removed 1 ...; kept 0; skipped 0`,
  and `GONE: <base>/ab/00000000067932 was removed`.

The same state with a **lazy** unmount,
on the same build,
is `keep/step-1-the-state-before-the-mend-a-lazy-unmount.log`,
and it removes the tree too:
`GONE: ... was removed`.

Three earlier attempts are kept whole because each failed,
and each failure is named rather than hidden:
`keep/step-1-the-state-between-the-question-and-the-rename-on-the-branch-before-the-mend.log`
(`mkfs.ext4 --quiet`,
an option that tool does not have),
`keep/step-1-the-state-on-the-build-of-the-branch-before-the-mend.log`
(the pass started outside the checkout,
so it found none),
and `keep/step-1-the-state-on-the-branch-before-the-mend.log`
(the ledger named a workspace that was inside the mounted file system,
so the pass kept the tree and never reached the removal).

## Step 2: the ways, each with what it changes for good and what it leaves

Every claim below says what it rests on:
a real invocation on the rented machine,
the producer's source,
or a control of the crate.

### W-A: hand the removal the folders its reason rests on, and ask the kernel again as the last act

**How.**
The rule is the only place that knows which folders its reason stands on.
For a `Gone` answer those folders are exactly the mount points the rule passed over because the kernel said a file system is
mounted at them now,
so `MountTable::mount_points_an_absence_rests_on(path)`
(`src/lean_mounts.rs`) answers every folder at or above the path,
under the spelling the path has and the one its links lead to,
that this pass's mount table names.
`qualifies` returns them beside the reason,
`collect_one` hands them to the claim,
and `claim_into_trash_unless_a_file_system_left` asks the kernel about each of them after the identity is read and the trash is
ready,
which is the last moment before `renameat2`:
a folder whose file system is not mounted there now answers `Refusal::AFileSystemLeft`,
the entry stays where it is,
and the skip's line names the folder a person mounts.

**What it changes for good.**
A qualified removal carries owned paths,
`claim_into_trash` keeps its own signature for callers whose reason rests on no mount point,
and a refusal of its own is part of a skip.

**What it leaves.**
The instant between that last `statx` and the rename.
Measured on the rented machine:
after a lazy unmount the path answers `ENOENT`,
so any unmount that happens *before* the look is seen;
an unmount that happens *after* it is not.

**Cost.**
Step 5:
nothing this machine can measure.

### W-B: hold the mount from the question to the rename, so an ordinary unmount is refused

**How.**
One open descriptor on the file system keeps `umount(2)` from detaching it:
measured with `keep/what-holds-a-mount.c` on the rented machine,
in `keep/step-2-what-holds-a-mount-third-run-with-O_PATH.log`,
one case a mount of its own:

- nothing held:
  `umount(2): ok`;
- a descriptor on the mount point,
  and one on a folder inside it:
  `umount(2): refused, errno 16 (Device or resource busy)`;
- the same with `O_PATH`,
  which needs no permission on the folder:
  `refused, errno 16 (Device or resource busy)`;
- and a **lazy** unmount in every case:
  `umount(2) with MNT_DETACH: ok`,
  after which the path answers `ENOENT`
  and a descriptor on a folder inside still reads the file's first byte.

`umount(2)` says the same in its own words
(`MNT_DETACH`:
"Perform a lazy unmount:
make the mount point unavailable for new accesses,
immediately disconnect the filesystem ... and actually perform the unmount when the mountpoint ceases to be busy"),
and the kernel refuses an ordinary detach while the mount is in use
(`fs/namespace.c`,
`may_umount_tree` and `propagate_mount_busy`:
a mount with an open reference is busy).

**What it changes for good.**
The removal holds one `O_PATH` descriptor on each mount point its reason rests on.
The hold starts before the locks and ends after the claim's rename
(`hold_the_mounts_at`,
dropped beside the locks).

**What it leaves.**
A lazy unmount,
in every case above.
Held alone,
it also leaves the whole protocol before the hold and the whole protocol after it,
so it is not a way of its own:
it covers exactly the instant W-A leaves,
and nothing W-A covers.

**Cost.**
One `open` and one `close` per mount point per removal,
and a file system held busy for as long as one removal's protocol runs,
which is from the hold to the claim's rename
(`src/lean_idle_trees/qualified_tree_removal.rs`,
`hold_the_mounts_at` to `drop(held_mounts)`):
the profile directories' locks,
the tree's activity read again,
the scan of every process,
the tree's identity read,
and the rename.
Its length is the length of those steps and no figure of its own,
and a person's own unmount in that span is refused for as long as it lasts
(measured:
on the mend the script's ordinary unmount answered 32,
`umount: <world>/data: target is busy`).

### W-C, built: both halves

The last look of W-A and the hold of W-B together.
Measured on the rented machine,
`keep/step-3-the-mend-an-ordinary-unmount-is-refused.log` and
`keep/step-3-the-mend-a-lazy-unmount-is-caught-by-the-last-look.log`:

- the same state with an **ordinary** unmount while the pass is held inside its removal:
  `an ordinary unmount answered: 32`,
  `umount: <world>/data: target is busy`,
  the file system stays mounted,
  and the tree is removed,
  which is right:
  the workspace is absent from a file system that is there;
- the same state with a **lazy** unmount:
  `not a mountpoint: <world>/data`,
  `mount table lines naming <world>/data: 0`,
  `idle trees: 1 of 1 trees judged; removed 0 ...; skipped 1`,
  the line
  `skipped, <tree> was kept: the mount table this pass read named <world>/data as the mount point of a file system and none is mounted there now, so that file system left while the pass ran and what is missing below it may be on it: mount it and run again, and the next pass reads the mount table when it starts`,
  and `KEPT: <base>/ab/00000000067932 is there`.

### W-D: the rename's own flags, and what a rename across a stale mount point answers

**How.**
The claim is `renameat_with(CWD, item, CWD, target, RenameFlags::NOREPLACE)`
(`src/lean_removal/claim_into_trash.rs`).
The flags `renameat2` offers are `RENAME_NOREPLACE`,
`RENAME_EXCHANGE` and `RENAME_WHITEOUT`;
none of them reads a mount table,
and the entry renamed is `<base>/<shard>/<key>`,
which is on the build base's file system,
while the file system in question is the one the workspace is on,
somewhere else entirely.
`rename(2)` answers `EBUSY` for a rename whose old or new path **is** a mount point,
which is the one stale-mount answer a rename has,
and it is not this case:
the renamed entry is not a mount point,
and measured,
`<world>/data` after a lazy unmount answers `ENOENT` to any lookup by path,
so a stale mount point is not renamed at all.

**Disqualified.**
No flag of the rename can see a change to another file system's mounting,
so the ways above are the ways.
Whether a rename of the build base's own file system could be part of a way is not this issue:
that file system leaving makes the claim answer `ENOENT` or `EXDEV`,
which the claim already reports as a refusal or a skip.

### W-E: rename first, then look, then put it back

**How.**
The claim renames the tree into the trash first and asks the kernel afterwards;
a folder whose file system left answers a skip and the claim is renamed back with `RENAME_NOREPLACE`.

**Disqualified,
by reading.**
It moves the instant from before the rename to before the first unlink of the deletion walk,
which is the same length of window one call later,
and it buys that by making the removal's own count say "removed" and then be undone,
which is a new state for the counts a reader weighs the bar from.
Not built.

## Step 3: the way built, and what it leaves

W-C is built:
the reason hands over the mount points it rests on,
the removal holds one `O_PATH` descriptor on each of them from before its locks,
and it asks the kernel about each of them as the last act before the rename.

What it leaves,
in words a person can check:

- the instant between the last `statx` and `renameat2`,
  which no lookup covers,
  and which only a **lazy** unmount reaches
  (`umount -l`,
  `MNT_DETACH`),
  because an ordinary unmount is refused with `EBUSY` by the hold.
  The two are measured beside each other in step 2.
- a file system that left before the pass began,
  which is issue 6842's own state and is answered by the rule's other facts,
  never by this window.

A workspace truly gone under a file system that **stays mounted** is still removed,
and that is the control of step 3's second half:
`keep/step-3-the-control-the-same-absence-under-a-mounted-file-system-before.log`,
`keep/step-3-the-control-the-same-absence-under-a-mounted-file-system-after.log`
and `keep/step-3-the-control-with-the-mend.log`,
each with `idle trees: 1 of 1 trees judged; removed 1 ...; kept 0; skipped 0`,
`the file system at the end of the pass: <world>/data is a mountpoint`
and `GONE: <base>/ab/00000000067932 was removed`.
So the control passes before the mend and after it,
which is what shows the kept tree of the state above is kept for the right reason.

## Step 4: the control in the crate's own suite, without mounting anything

The suite cannot mount,
so the state is handed in the way the crate already hands in a mount table:
`install_the_answer_about_mounts_now` says a file system is mounted at the folders it names,
and a test-only switch makes that answer read `not-mounted` at the moment a qualified removal begins
(`arm_a_file_system_leaving_at_the_removal`,
`crate::failpoints::idle_tree_reads`).

Red before the mend,
in `keep/cargo-shadow-tests-red-the-removal-control-2026-12-01T22-58-00-05-00.log`:

- `lean_idle_trees_tests::a_tree_the_rule_qualified_while_the_file_system_was_mounted_is_kept_when_it_left_before_the_rename`
  fails with `got Removed { reason: "its workspace ... is gone; idle for 864000 s, longer than 259200 s", ... }`
  and the pass's own line `removed tree ...`,
  and `19 tests run: 18 passed, 1 failed`;
  the control beside it,
  `a_tree_whose_workspace_is_gone_under_a_file_system_mounted_now_is_still_removed`,
  passes.

Green after the mend:
`62 tests run: 62 passed` for `lean_mounts_tests` and `lean_idle_trees_tests::a_tree*`,
which includes the new
`lean_mounts_tests::a_gone_absence_rests_on_the_mount_point_the_table_names_above_it_and_on_no_other_folder`
and
`lean_mounts_tests::a_hold_over_the_folders_a_reason_rests_on_opens_a_folder_that_is_there_and_skips_one_that_is_not`.

## Step 5: the cost, as a ratio to the pass before it

The base is one machine,
one 256 MiB ext4 loop file system,
one base of 2,000 trees each a hard-link copy of one template,
each naming one workspace that is not inside that file system,
so every tree qualifies and every removal pays what the mend adds.
The arms alternate inside every round,
the base is rebuilt before each arm,
and the state directory is cleared so no arm reads a resumption.

`keep/step-5-the-cost-with-both-halves-measured.log` and the table it wrote
(`/home/ubuntu/timing-issue-6856/timing.tsv`,
quoted here in milliseconds of wall time):

- round 1:
  before 48,235,
  after 46,027,
  ratio 0.9542
- round 2:
  after 45,860,
  before 47,891,
  ratio 0.9576
- round 3:
  before 47,228,
  after 44,088,
  ratio 0.9335
- round 4:
  after 43,429,
  before 44,134,
  ratio 0.9840
- round 5:
  before 45,828,
  after 44,104,
  ratio 0.9624

**Paired ratio:
median 0.9576,
range 0.9335 to 0.9840.**
Both arms removed 2,000 of 2,000 trees in every run
(`idle trees: 2000 of 2000 trees judged; removed 2000 ...; kept 0; skipped 0`),
so the two arms did the same work.

The spread of one arm alone is as large as the difference between them:
before 44,134 to 48,235 ms (9.3 per cent of its median),
after 43,429 to 46,027 ms (5.6 per cent).
A ratio below 1 for a change that adds one `statx` of one folder per removal is not a saving;
the added calls are counted:
`strace -c -f -e trace=statx` over one pass of each arm reads 1,251,337 `statx` calls for the arm before the mend and
1,256,057 for the arm with it,
**4,720 more,
0.38 per cent of the pass's calls**,
which is the walk that finds the mount points plus the one question the claim asks of each.
The run made before the hold was added measured the same:
median 0.959,
range 0.953 to 0.968
(`keep/step-5-the-cost-measured.log`).

**The positive control of this harness.**
A third arm was built from the same tree with one stand-in added where the look is,
a read of the whole `/proc/self/mountinfo` at every removal instead of one `statx` of one folder
(the stand-in lives in that arm alone and is committed nowhere),
so that a "no difference" answer cannot be the harness's own blindness.
It was measured twice,
against the build before the hold and against the final build:

- `keep/step-5-the-positive-control-the-harness-can-see-a-cost.log`:
  the median ratio is **1.0401** and the range **1.0269 to 1.0807**;
- `keep/step-5-the-positive-control-against-the-final-build.log`:
  the median ratio is **1.0048** and the range **0.9082 to 1.0184**,
  whose fourth round read 50,060 ms for the arm with the mend where every other round of that run read between
  44,388 and 45,538 ms.

So this harness resolves a per-removal read of the whole mount table at four per cent in one run and at half a per cent in
another,
and one arm's own spread is of the same order.
What the mend's measurement says is therefore this and no more:
it adds 4,720 `statx` calls to a pass of 1,256,057 (0.38 per cent),
and its wall time did not rise above the spread one arm alone has.
The median ratio below 1 is neither a saving nor a cost;
it is a difference this measurement cannot attribute.

## Step 6: the words

- `README.md`,
  the mount rule:
  the paragraph that said the window was open now says what closed it,
  which folders a qualified removal carries and where they come from,
  what the last look costs,
  and what is left (the instant between the last look and the rename,
  reachable only by a lazy unmount,
  with the hold named).
- `doc/the-file-system-that-left-during-a-pass-2026-12-01.md`,
  section "The window that is left":
  the paragraph that said nothing short of a look at the rename closes the window now says the look is there,
  what it leaves,
  and that a hold closes the ordinary unmount too.
- `src/lean_mounts.rs`:
  the two questions the removal asks and the hold:
  `mount_points_an_absence_rests_on`,
  `the_mount_point_whose_file_system_left`,
  and `hold_the_mounts_at`.
- `src/lean_idle_trees.rs` and `src/lean_idle_trees/qualified_tree_removal.rs`:
  the module docs name the last look and the hold as part of the protocol.
- `src/lean_removal/claim_into_trash.rs`,
  `src/lean_removal/refusal_text.rs`:
  the claim that asks,
  and the refusal's sentence,
  which names the folder a person mounts and what to do about it.

## What is left, for the project's owner

The heading below is the question this round does not decide.

### An instant between the last look and the rename that only a lazy unmount reaches

**The state.**
A removal holds one descriptor on every mount point its reason rests on and asks the kernel about each of them as the last act
before its rename,
and between that answer and the rename there is one system call's worth of time.
A person who runs `umount -l` (or `umount --lazy`,
`MNT_DETACH`) on the workspace's file system inside that instant detaches it at once,
whatever is held,
and the rename is then made for a tree whose workspace is away.

**What it costs a person.**
The tree is a build cache and not the workspace:
the workspace's files are on the file system that was detached and are not touched by the removal,
and the next build makes the tree again.
What is lost is the cache,
plus the pass's own line saying the workspace is gone,
which reads as a fact about a file system that left.

**What accepting it would mean for the bar.**
The bar counts a removal that should not happen in any state.
This one state would remain,
its length is one system call rather than the four steps the page measured,
and no call inside the removal closes it:
a rename and an unmount cannot be made one act.
Ways that were weighed and not built are above:
a look taken after the rename with the claim put back (W-E),
which moves the instant rather than closing it and adds an undone removal to the counts.

## What was run

On the rented machine `vv-6856-r1`
(each command through `mise exec -- mvm --backend ovh`,
the machine built and destroyed by this round):

- `keep/prepare-the-rented-machine.sh` (the toolchain and the ext4 tools),
  `keep/rented-machine-the-preparation.log`;
- `keep/build-one-arm.sh` and `keep/build-one-arm-keeping-the-others.sh`:
  `cargo build --release` of `85ce34dfd5` in 55.55 s,
  of this branch before the hold in 53.80 s,
  of this branch with the hold in 53.19 s,
  and of the positive-control arm in 53.19 s
  (`keep/rented-machine-build-before.log`,
  `keep/rented-machine-build-after.log`,
  `keep/rented-machine-build-after-with-the-hold.log`,
  `keep/rented-machine-build-the-positive-control-arm.log`);
- `keep/the-state-between-the-question-and-the-rename.sh`:
  five runs,
  each kept whole under its own name in `keep/`;
- `keep/the-control-the-same-absence-under-a-file-system-that-stays-mounted.sh`:
  three runs;
- `keep/what-holds-a-mount.c` through `keep/run-what-holds-a-mount.sh`:
  three runs,
  the last with the `O_PATH` cases;
- `keep/measure-a-removing-pass.sh`:
  five rounds of 2,000 removals,
  three times (before the hold,
  with the hold,
  and the positive control).

The machine's label reached this page's commit `780d822ba5` while the machine still stood,
which is a fault of this round:
the Git wrapper pushes a commit as it is made,
so a page that names its own machine must be written after the destroy and not before.
The listing answered `no VM begins this round's prefix` before this paragraph was written
(`keep/the-listing-after-the-destroy.log`),
and the branch's scan found nothing of a refusing class after that
(`keep/the-branch-scan-second-run.log`).

On the workstation,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax` and `IOWeight=1`:

- `cargo check --all-targets`:
  `Finished` in 3.80 s,
  status 0 (after the mend),
  and `Finished` in 1.83 s,
  status 0 (after the hold);
- `cargo clippy --release --all-targets -- --deny warnings`:
  `Finished` in 7.04 s,
  status 0;
- `cargo nextest run --release --no-fail-fast lean_mounts_tests:: lean_idle_trees_tests::a_tree`:
  `62 tests run: 62 passed, 1405 skipped`;
- the whole suite,
  and the repository's linter:
  see "The checks at the end of the round" below.

## The checks at the end of the round

`origin/main` was merged once more at `780d822ba5` (the round that answers issue 6879,
its README and its page),
and on the merged tree:

- `mise run //package/cargo-shadow/cli:test`,
  the crate's own suite through `cargo nextest run --release`:
  **`1448 tests run: 1448 passed, 29 skipped`** in 59.489 s,
  status 0
  (`keep/the-whole-suite-after-the-merge-2026-12-02T01-30-00-05-00.log`);
  the run on the branch before that merge was `1438 tests run: 1438 passed, 29 skipped` in 60.665 s
  (`keep/the-whole-suite-2026-12-02T00-20-00-05-00.log`),
  and the ten tests the merge added are `main`'s.
  The names read from the output,
  for the controls this round added,
  are these four:

  ```text
  lean_idle_trees::lean_idle_trees_tests::a_tree_the_rule_qualified_while_the_file_system_was_mounted_is_kept_when_it_left_before_the_rename
  lean_idle_trees::lean_idle_trees_tests::a_tree_whose_workspace_is_gone_under_a_file_system_mounted_now_is_still_removed
  lean_mounts::lean_mounts_tests::a_gone_absence_rests_on_the_mount_point_the_table_names_above_it_and_on_no_other_folder
  lean_mounts::lean_mounts_tests::a_hold_over_the_folders_a_reason_rests_on_opens_a_folder_that_is_there_and_skips_one_that_is_not
  ```

- `cargo check --all-targets`:
  `Finished` in 3.25 s,
  status 0;
- `cargo clippy --release --all-targets -- --deny warnings`:
  `Finished` in 3.36 s,
  status 0;
- the repository's linter on the three Markdown files this round changed,
  `mise run lint:monochromatic-lint -- <paths>`
  (`keep/the-linter-after-the-merge-2026-12-02T01-40-00-05-00.log`):
  **no finding on either page this round wrote nor on the README passage it rewrote.**
  The 71 findings in that run are all `markdown/semantic-line-breaks-at-no-boundary`,
  a rule with no fix,
  on README lines this round did not write,
  and five of this round's own passages were joined by hand to reach zero on them.
  The first run of the linter,
  before the fixer and before those joins,
  is `keep/the-linter-on-the-markdown-2026-12-02T00-24-00-05-00.log`.
- `mise run //package/cargo-shadow/cli:format:rust -- --check` was not run:
  this crate's tree already differs from `cargo fmt` in more than a hundred places that are not this round's,
  so the check says nothing about these files.

## What was not verified, what this round chose, and what was not run

Not verified:

- that a real pass on a workstation of this account ever meets the state:
  the round built it rather than waiting for one;
- what a rename across a stale mount point answers,
  beyond what is written in step 2 from `rename(2)` and from the measured `ENOENT` of a lazy-unmounted path:
  no rename was made across a stale mount point,
  because the entry this claim renames is on the build base's file system and never at a mount point;
- the length of the window between the last `statx` and `renameat2` in microseconds:
  it is one system call and was not timed;
- a kernel before Linux 5.8,
  whose mask does not report the mount-root attribute:
  that arm was the subject of issue 6857 and is unchanged here.

Chosen by this round,
with the way not taken:

- the hold is `O_PATH` rather than a descriptor that reads the folder,
  so a mount point this account may not read is held too;
- a folder the hold cannot open answers no descriptor rather than a refusal,
  because the last look still decides and a keep for a permission state would keep trees for nothing;
- W-E (a look after the rename with the claim put back) was not built,
  for the reason in step 2.

Not run:

- no editor,
  no `mise run toolchain:install`,
  no `pnpm install`;
- no `cargo-shadow lean run` against this account's own build folders:
  every pass of this round ran in a folder of its own on the rented machine
  or in a crate scratch folder under the test's own `HOME`;
- no service or timer of the cleanup started,
  stopped or enabled;
- nothing mounted,
  unmounted or compiled on the workstation,
  no ZFS command,
  and no `sudo` on the workstation.
