Unapproved and non-final;
written by a Pi run on 2026-12-15,
and nobody has checked it.

# Whether the work on a person's snapshot branch reached main

This page compares the unmerged branch `fix/git-policy-cli-snapshot-of-a-person-is-never-proved-to-be-the-wrappers-own`
at its tip `8b7c98aa6e` with `main`,
read at `7a76ea9fc4` with `git show` (the worktree's `663c891489` has the same cited code;
main after it gained only the unrelated `branch-worktree-only` changes,
which shift the main `SPEC.md` and `README.md` line numbers used on this page).
It answers four questions for the package owner:
which rules the branch adds to `SPEC.md` are on `main` today,
which states it makes safe that `main` does not,
what `main` overtook,
and whether the stated limit the owner's answer of 2026-11-16 asks for is written.
The run read code and history only;
it built and ran nothing.

## Where the branch's files are on main

The branch's files live under `package/git-policy/cli/src/native/`.
Main moved and split that folder by `9cc7df8f05`
(`refactor(cli): the source folder 'worktree_copying' moves into the folders the placement data names`).
The matching main files are under
`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/`
and `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/`.
The branch's `src/native/worktree/worktree_snapshot.rs` matches main's
`src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_snapshot.rs`,
and the branch's `src/native/subvolume/fs_btrfs_ioctl.rs` matches main's
`src/linux_file_and_disk_calls/fast_copies_and_swaps_on_linux/fs_btrfs_ioctl_argument_structures.rs`.
In the citations on this page,
`.../` in a branch path stands for `package/git-policy/cli/src/native/`,
and in a main path it stands for `package/git-policy/cli/src/extra_working_folders_for_one_project/`,
except that a path beginning `src/` is relative to `package/git-policy/cli/`.

## Rules the branch adds to SPEC.md and where main stands on each

The branch's net change to `SPEC.md` adds rules under
"The record of the object a stage's creation made" (branch `SPEC.md:4151-4205`),
"A record cannot be read" (branch `SPEC.md:4669-4821`),
and the reaping proof list (branch `SPEC.md:4462-4490`).
Each rule is given with its status on `main`.

### The snapshot origin rule

The branch replaces the transaction number a record writes before a snapshot
with a creation instant from the coarse realtime clock:
`snapshotParent` and `createdAfter=<seconds>.<nanoseconds>` are recorded before the snapshot exists
(branch `SPEC.md:4163-4173`,
`SPEC.md:4469-4479`),
`SubvolumeInfo` gains `created` from the subvolume root's `otime`
(branch `src/native/subvolume/fs_btrfs_ioctl.rs:694-739`),
the proof compares `made.created < origin.created_after`
(branch `src/native/worktree_copying/worktree_copy_stage_snapshot_origin.rs:68-75`,
`91-120`,
`194-212`),
and no transaction number is written,
read or compared
(branch `SPEC.md:4180-4191`).
A record naming a transaction and no creation instant proves nothing,
so its folder is kept and named (branch `SPEC.md:4192-4196`;
branch `src/native/worktree_copying/worktree_copy_stage_made_object.rs:64-65`,
`219-252`).

Status on `main`:
**the safety goal is held in another form;
the rule itself is not held.**
Main still records and compares transaction numbers.
It uses the shared Btrfs filesystem UUID,
the source UUID and `afterJournalChange=<the last transaction excluded by the journal write>`
(main `SPEC.md:5273-5294`,
`8506-8508`;
main `.../copying_ignored_files_into_a_stage/worktree_copy_stage_snapshot_origin.rs:51-58`,
`74-87`,
`109-121`,
`174-203`;
main `.../worktree_copy_stage_made_object.rs:80-89`,
`199-275`).
Main reads `otime` into `SubvolumeInfoArgs` but drops it when it builds `SubvolumeInfo`
(main `src/linux_file_and_disk_calls/fast_copies_and_swaps_on_linux/fs_btrfs_ioctl_argument_structures.rs:159-160`;
main `.../btrfs_folder_copy_calls.rs:494-501`).
Main does keep a legacy `after=` record's folder because that field alone proves nothing
(main `SPEC.md:5293-5294`).
Main's own controls include `a_snapshot_made_before_the_record_is_not_proved`
(main `.../worktree_copy_stage_snapshot_origin_tests.rs:96-140`),
and `main` reached that proof by `ea34d0a8f0` and `18b3e87989`,
not by this branch's instant.

### The claim repair rule

The branch requires an unreadable stage claim's bytes to be copied into `unreadable/`,
leaving the claim at its own name,
and the claim then rewritten at that name in one rename,
so no instant exists in which the stage has no claim
(branch `SPEC.md:4686-4716`;
branch `src/native/worktree_copying/worktree_copy_unreadable_records.rs:185-245`;
branch `src/native/worktree_copying/worktree_copy_unreadable_record_aside.rs:136-185`).
The bytes are copied,
not linked,
because a journal file with a second name was refused
(branch `SPEC.md:4695-4700`;
branch `.../worktree_copy_unreadable_record_aside.rs:145-150`,
`156-184`).
A non-plain record or a write that fails falls back to a rename
(branch `SPEC.md:4708-4710`;
branch `.../worktree_copy_unreadable_record_aside.rs:165-183`).
The rule that the rewritten claim names no owner,
and that a claim whose folder nothing names
or whose rewrite fails is moved aside,
is held on `main`
(main `SPEC.md:8782-8786`;
main `.../worktree_copy_stage_claim.rs:521-522`;
main `.../copying_ignored_files_around_one_git_command/worktree_copy_unreadable_records.rs:273-280`).

Status on `main`:
**not held** for the no-absent-claim repair.
Main's `settle_unreadable_claims` calls `move_aside` first,
which renames the claim out of its name,
and only then calls `rewrite_claim`
(main `.../worktree_copy_unreadable_records.rs:213-283`,
`235`,
`243`;
main `.../worktree_copy_unreadable_record_aside.rs:83-139` has no keep-by-copy function).
Main has no `keep_aside` and no copy-then-rename path for a claim.
Main's `SPEC.md` says the record is renamed into `unreadable/`
(main `SPEC.md:8771-8779`).

### The claim identity rule

The branch adds `Role::ClaimFile`:
one plain file of this account with no group or other bits,
with any number of names,
because a backup tool that hard-links `.git` gives a running add's claim a second name
(branch `SPEC.md:4701-4707`;
branch `src/native/worktree_copying/worktree_copy_journal.rs:60-70`,
`100-132`;
branch `src/native/worktree_copying/worktree_copy_stage_claim_reaping.rs:403-420`,
`438-490`).
Main's `Role` has only `JournalDirectory`,
`JournalFile` and `PrivateStage`
(main `.../copying_ignored_files_into_a_stage/worktree_copy_private_path.rs:49-56`),
`Role::JournalFile` requires `metadata.nlink() == 1` (main `.../worktree_copy_private_path.rs:90-93`),
and `claim_file_reading` checks a claim as `Role::JournalFile`
(main `.../worktree_copy_stage_claim_record.rs:193-200`).

Status on `main`:
**not held**.

### The `.made` record sweep rule

The branch sweeps `<identifier>.made` only when the folder the record names is gone,
because while that folder stands the record is the only proof that the folder is the wrapper's
(branch `SPEC.md:4721-4725`;
branch `src/native/worktree_copying/worktree_copy_stage_claim_swept_files.rs:81-118`,
`100-112`;
branch `.../worktree_copy_stage_made_object.rs:269-273`).
Main's `remove_records_nothing_claims` removes every `.made` and `.maker` record
whose `.stage` claim is absent,
without looking at the container
(main `.../worktree_copy_stage_claim_swept_files.rs:81-115`,
`96-112`).

Status on `main`:
**not held**.

### The completion marker and object record as proofs of an add rule

The branch treats a stage as an add's when the destination record `.add`,
the object record `.made` or the completion marker `.done` stands,
so a stage whose `.add` was settled away is still judged by those records instead of as a copy's own
(branch `SPEC.md:4726-4733`;
branch `src/native/worktree_copying/worktree_copy_stage_claim_reaping.rs:758-771`;
branch `.../worktree_copy_stage_reaping_proof_and_words.rs:118-162`).
This covers a kill inside a release of an older program that removed `.add` and `.made`
before `.done`,
the state of issue 6296 (branch `SPEC.md:4730-4733`).
Main's `of_an_add` checks only the destination record
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:142-144`),
and when it is absent the stage goes to the copy arm
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:156-163`,
`186-219`).
Main's reaper has no `.done` or `.made` test in `of_an_add`.

Status on `main`:
**not held**.

### The release guard rule

The branch says a release of a claim removes nothing of the claim,
its records or its marker
while the stage folder stands and no pending journal names that folder,
with a pending journal as the exception
(branch `SPEC.md:4734-4741`;
branch `src/native/worktree_copying/worktree_copy_stage_claim.rs:196-207`,
`218-266`,
`399-413`,
`467-483`).

Status on `main`:
**held today.**
The issue 6296 round took this guard into main in `5fca52458e`
(`fix(git-policy-cli): a release keeps a claim and its records while their stage folder stands`),
merged by `0cbbc41348`.
Main's `SPEC.md` states the same rule at `main SPEC.md:8596-8610`,
and main's code has `the_stage_folder_is_left_to_this_claim`
(main `.../worktree_copy_stage_claim_held_by_a_command.rs:218-228`),
called from `release_unsynced` and `release` (main `...:284-298`,
`467-479`).
Main's merge message for `0cbbc41348` records that it took this guard shape and rule from this branch
and left the branch's `.done` and `.made` proofs and its intended-entries record.

### The deep proof rule for a dead copy's stage

The branch removes a dead claim's folder as a copy's own only when nothing in it can be a person's at any depth:
the top level holds only the wrapper's records,
every entry inside `payload/` is named by the copy's `intended` record or is a directory enclosing one,
a payload holding something with no `intended` record proves nothing and is kept,
an empty payload is removed,
the folder's mode is no proof either way,
only a folder this account made is examined,
and a link or file at the name is named untouched
(branch `SPEC.md:4746-4776`;
branch `src/native/worktree_copying/worktree_copy_stage_claim_reaping.rs:94-103`,
`139-145`,
`213-328`,
`817-852`;
branch `src/native/worktree_copying/worktree_copy_stage_intended_entries.rs:49`,
`94-131`,
`144-157`).
Main has a deep check for an add's stage that carries a `.made` record:
`unaccounted_entry` walks the folder and keeps an entry born after the record's instant
(main `.../worktree_copy_stage_entries_the_record_accounts_for.rs:161-203`;
main `.../worktree_copy_stage_reaping_proof_and_words.rs:159-162`).
Main has no `intended` record:
grep finds no `INTENDED_NAME` or `record_intended_entries` on `main`;
`SPEC.md:8654-8667` says nothing records the object of a copy's stage
and leaves that removal as a known limit.
For a dead plain-copy stage main's reaper takes `Provenance::Unrecorded`
(main `.../worktree_copy_stage_reaping_of_a_claim.rs:156-163,186`;
main `.../worktree_copy_stage_reaping_proof_and_words.rs:68-80,148-150`),
then checks only the maker and the path's private shape before `remove_stage`
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:186-219`).

Status on `main`:
**not held for a copy's stage;
held in another form for an add's stage with a `.made` record.**
The branch's rule for a stage whose folder this account cannot list,
whose mode is Git's rather than private,
or whose payload directory cannot be read is also not main's rule:
branch `SPEC.md:4772-4776`;
branch `.../worktree_copy_stage_claim_reaping.rs:213-263`,
`283-328`,
`817-852`.
Main's add-stage walk `unaccounted_entry` returns a reason when a directory cannot be read
(main `.../worktree_copy_stage_entries_the_record_accounts_for.rs:167-170`),
but main's copy-stage arm calls `assert_private_path(container, Role::PrivateStage)`,
returns its error when `of_an_add` is false,
and removes through `remove_stage`
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:203-219`).

### The bounded plain-file reader rule

The branch reads `intended`,
`<identifier>.kept` and `<identifier>.made` through the package's bounded plain-file reader,
refusing a named pipe,
a device or a link instead of waiting on it,
and bounding the record's size
(branch `SPEC.md:4777-4786`;
branch `.../worktree_copy_stage_made_object.rs:269-273`,
`288-290`;
branch `.../worktree_copy_stage_intended_entries.rs:114-120`,
`316-318`).
Main's `read_made` uses `std::fs::read_to_string`
(main `.../worktree_copy_stage_made_object.rs:289-290`),
which waits on a named pipe;
main has no `intended` or `.kept` names to read.

Status on `main`:
**not held**.

### The kept-stage record rule

The branch caches a kept stage's reason beside the claim in `<identifier>.kept`,
with the change and modification times of every directory the walk read,
to the kernel's nanosecond,
so a change at any depth makes it stale and the folder examined again;
the record can only save a keep and never a removal,
and it is removed by both releases,
by the reaping that settles a claim and by the sweep of unclaimed records
(branch `SPEC.md:4787-4806`;
branch `.../worktree_copy_stage_intended_entries.rs:175-390`,
especially `316-345`,
`361-375`;
branch `.../worktree_copy_stage_claim_reaping.rs:797-812`,
`833-845`,
`870-874`;
branch `.../worktree_copy_stage_claim_swept_files.rs:92-99`;
branch `.../worktree_copy_stage_claim.rs:206`,
`222`,
`412`).
Main has no `<identifier>.kept` record,
no `KEPT_SUFFIX` and no directory-time cache.

Status on `main`:
**not held.**
It is not a separate safety state on main;
it is the bound and invalidation companion of the branch's deep proof and failed-look rules.

### The clock-inversion rule

The branch says a clock that went back between the record and the creation
leaves the wrapper's own snapshot looking older than its record,
so the folder is kept,
never deleted,
and the reason is named once and then left quiet;
the words are `CLOCK_INVERSION_PHRASE` and the reader matches that constant
(branch `SPEC.md:4807-4816`;
branch `.../worktree_copy_stage_snapshot_origin.rs:143-174`,
`194-212`;
branch `.../worktree_copy_stage_claim_reaping.rs:797-813`).
Main compares transaction numbers,
not a coarse creation clock,
for this proof,
and has no `createdAfter`,
no `CLOCK_INVERSION_PHRASE` and no such reason phrase.

Status on `main`:
**not held;
the state does not arise in main's transaction proof.**

## States the branch makes safe that main leaves unsafe

The states are listed with the files that leave them open on `main`.
File-system answers assume the add takes the path named for each state;
on a ZFS checkout an eligible managed clone add bypasses the ignored-state copy,
while a declined managed add,
or an ordinary add that takes the ladder or copy path,
uses it;
the btrfs snapshot rung uses the snapshot origin proof and skips the ignored-state copy,
while other btrfs adds can still use the copy path;
a plain file system takes Git's checkout and the ignored-state copy.

### A person's snapshot before the wrapper's own, after the journal change (btrfs only)

On a btrfs checkout that takes the snapshot rung,
main records `afterJournalChange` from the journal subvolume's last change transaction
(main `SPEC.md:5273-5294`;
main `.../worktree_copy_stage_snapshot_origin.rs:74-87`,
`174-201`).
The binding record is published without a flush
(main `.../worktree_copy_stage_claim_held_by_a_command.rs:300-310`,
`386-415`),
and main reads the origin just before its own snapshot
(main `.../making_a_worktree_quickly/worktree_snapshot.rs:171-191`).
A snapshot a person takes after that journal change is already committed,
and before the wrapper asks for its own,
carries a later creation transaction than main's bound
and is proved to be the wrapper's own.
Main then deletes that subvolume as an interrupted add's stage
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:159-177`).
The branch reads the coarse clock immediately before creating its record and snapshot
(branch `src/native/worktree/worktree_snapshot.rs:351-356`;
branch `.../worktree_copy_stage_snapshot_origin.rs:114-120`) and keeps a snapshot older than that instant
(branch `.../worktree_copy_stage_snapshot_origin.rs:194-212`).
Filesystem:
on btrfs it can happen when the snapshot rung serves the add;
on ZFS and on a plain file system the btrfs snapshot origin code is not reached,
so it cannot happen there.
Lost:
the person's snapshot and anything that exists only in it
(uncommitted or ignored files from the source at that moment).

### A repair leaves the claim absent while another command sweeps (all three paths that use claims)

On main,
settling an unreadable claim renames it into `unreadable/` before writing the claim again
(main `.../worktree_copy_unreadable_records.rs:213-283`,
`235`,
`243`).
Between those steps another command's `remove_records_nothing_claims` reads the absent `.stage`
as no add standing behind the records and removes `.made` and `.maker`
(main `.../worktree_copy_stage_claim_swept_files.rs:96-112`).
If the destination record is gone,
as a kill inside an older release leaves it,
the next reaping reads the stage as a copy's own and removes it recursively once the maker is proved gone
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:142-144`,
`186-219`).
The branch copies the claim's bytes aside,
rewrites the claim at the same name by one rename,
and accepts a claim with any number of names
(branch `SPEC.md:4686-4716`;
branch `.../worktree_copy_unreadable_records.rs:185-245`;
branch `.../worktree_copy_unreadable_record_aside.rs:136-185`;
branch `.../worktree_copy_stage_claim_reaping.rs:438-490`).
Filesystem:
btrfs checkout when an add takes the snapshot or copy path;
a ZFS checkout when the add takes the copy path rather than the managed clone route;
a plain file system on every add that stages ignored files.
Lost:
the stage folder's contents on recursive removal,
including any file a person put there
after the interrupted add died,
and the only copy of it if it existed nowhere else.

### A live claim with a second name blocks every command (all three paths that use claims)

On main `claim_file_reading` checks a claim with `Role::JournalFile`,
which requires `nlink() == 1` (main `.../worktree_copy_stage_claim_record.rs:193-200`;
main `.../worktree_copy_private_path.rs:90-93`).
A backup or copy tool that hard-links `.git` gives a running add's claim a second name,
and every forwarded command that reads claims reports the claim as unsafe and exits 2
(main `.../worktree_copy_unreadable_records.rs:213-226`,
`295-301`;
main `.../worktree_copy_stage_claim_reaping.rs:121-133`).
The branch's `Role::ClaimFile` requires one plain file of this account with no group or other bits
and allows any number of names (branch `.../worktree_copy_journal.rs:60-70`,
`100-132`).
Filesystem:
any of the three where the ignored-state copy claim path runs
(all three kinds of checkout can take it;
only the managed ZFS clone route and the btrfs snapshot rung bypass the copy itself).
Lost:
no bytes directly;
every forwarded command in the repository's linked worktrees or bare repository fails until a person deletes a name.

### A `.made` record is swept while its folder stands (all three paths that use claims)

Main removes a `.made` record whenever its `.stage` claim is absent,
even when the container the record names still stands
(main `.../worktree_copy_stage_claim_swept_files.rs:96-112`).
The branch keeps the `.made` record while its container stands
(branch `.../worktree_copy_stage_claim_swept_files.rs:100-112`).
Filesystem:
any of the three where add or copy claims exist.
Lost:
the wrapper's proof that a standing stage folder is its own;
the folder can then be taken for a copy's own and removed recursively,
which loses a person's file put there (the state under
"A stage with a lost `.add` but a standing `.made` or `.done` is treated as a copy's own").

### A stage with a lost `.add` and a standing `.made` or `.done` is a copy's own

Main's `of_an_add` looks only at the destination record `.add`
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:142-144`).
An older release removed records before the completion marker,
and issue 6296 remains open for a kill inside that release or a power cut
(the merge record of `0cbbc41348` says issue 6296 stays open).
With `.add` gone and `.done` or `.made` standing,
main takes the stage as a copy's own,
requires a proved dead maker and a private path,
and removes it recursively
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:156-163`,
`186-219`).
The branch treats `.add`,
`.made` or `.done` as proof that the stage is an add's,
and when no `.made` record proves it,
keeps the folder and names it
(branch `.../worktree_copy_stage_claim_reaping.rs:758-771`,
`783-815`;
branch `.../worktree_copy_stage_reaping_proof_and_words.rs:118-162`).
Filesystem:
any of the three where an add's claim and stage exist.
Lost:
the stage folder,
a snapshot or Git-made directory holding what a person put there,
including the only copy of a file.

### A dead plain-copy stage holding a person's file is removed (all three paths that use copy claims)

On main a plain copy's stage has no `.made` record;
its reaper uses `Provenance::Unrecorded` and,
when the maker is proved gone,
checks only that the path is a private directory of this account and calls `remove_stage`
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:156-163`,
`186-219`;
main `.../worktree_copy_stage_reaping_proof_and_words.rs:148-150`).
A person's file at the top of the stage or inside `payload/` is deleted with it,
and the notice names no file of theirs.
Main's `SPEC.md:8654-8667` records the absence of any object record for a copy's stage as a known limit.
The branch writes `intended` before the first payload byte and keeps the folder
when any entry at any depth is not named by that record or is not a directory enclosing one
(branch `SPEC.md:4746-4776`;
branch `.../worktree_copy_stage_intended_entries.rs:49`,
`94-131`;
branch `.../worktree_copy_stage_claim_reaping.rs:213-328`,
`817-852`).
Filesystem:
a plain file system on every copied add;
a btrfs checkout whose add takes the copy path (the snapshot rung skips the copy);
a ZFS checkout whose add takes the copy path (the managed clone route skips the copy).
Lost:
the person's file or files in the stage,
including the only copy,
and the line names nothing of theirs.

### A stage folder with Git's mode or an unreadable look stops or removes silently

Main checks a copy stage with `assert_private_path(container, Role::PrivateStage)`,
which requires the folder's mode to carry no group or other bits,
and for a copy stage (`of_an_add` false) returns that error out of the reaping
(main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:203-215`,
`207`;
main `.../worktree_copy_private_path.rs:84-115`).
The directory Git leaves at the stage name after an interrupted exchange has Git's mode
(branch `SPEC.md:4764-4767`),
so main stops every command of the repository with exit 2.
When main does not refuse the path,
`remove_stage` makes directories owner-accessible and removes
(main `.../worktree_copy_journal_removal.rs:48-116`),
which removes an unlistable folder without asking.
The branch judges the folder by its owner,
canonical path and contents instead of its mode,
keeps on a failed look and names what could not be read,
and continues (branch `.../worktree_copy_stage_claim_reaping.rs:94-103`,
`213-263`,
`283-328`,
`817-852`;
branch `SPEC.md:4764-4776`).
Filesystem:
any of the three where a copy stage or its exchange leaves a folder.
Lost:
with main's refusal,
every forwarded command is blocked until a person acts
(no bytes are lost by the refusal itself);
when main removes an unlistable folder,
the contents are lost as in the deep-proof state.

### A named pipe or other non-plain record holds a command (all three paths that use `.made`)

Main reads `<identifier>.made` with `std::fs::read_to_string`
(main `.../worktree_copy_stage_made_object.rs:289-290`).
A named pipe,
device or link at that name waits forever,
and every command that reaps an add's stage
or recovers a claim calls it (main `.../worktree_copy_stage_reaping_proof_and_words.rs:139-151`;
main `.../worktree_copy_unreadable_records.rs:66-78`;
main `.../worktree_copy_stage_claim_reaping_of_a_claim.rs:159-163`).
The branch reads `intended`,
`.kept` and `.made` through `plain_file::read_plain_text`
and refuses a non-plain record instead of waiting on it
(branch `.../worktree_copy_stage_made_object.rs:269-273`,
`288-290`;
branch `.../worktree_copy_stage_intended_entries.rs:114-120`,
`316-318`;
branch `SPEC.md:4777-4786`).
Filesystem:
a `.made` record or an add claim exists on all three kinds of checkout
(the btrfs snapshot rung writes `.made`;
an ordinary ZFS or plain add has a `.add` claim,
so a pipe planted at the `.made` name beside it is read).
Lost:
no bytes directly;
every command that runs recovery hangs until it is killed,
so the repository is blocked.

## What main overtook in the branch

The release guard of `SPEC.md:4734-4741` is overtaken by `5fca52458e`,
merged by `0cbbc41348` (issue 6296).
Main's merge message names what it took and what it left:
it took the guard shape and the rule that an answer that did not come is no answer of absence,
and left the branch's `.done` and `.made` proofs and its `intended` record and kept cache.
Main's implementation lives in `worktree_copy_stage_claim_held_by_a_command.rs`
(main `...:197-228`,
`284-298`,
`467-479`).

Main also reworked the transaction bound the branch's base used before this branch replaced it:
`ea34d0a8f0` (`fix(git-policy-cli): bound Btrfs snapshot cleanup by the journal change transaction`),
`18b3e87989` (`fix(git-policy-cli): compare snapshot and journal transactions on one Btrfs filesystem`),
and `e7d95b05c2` (`docs(git-policy-cli): a nested subvolume source's origin is read, so the stage a kill left
is proved and removed`).
Main keeps the transaction proof and its own controls
(main `SPEC.md:5273-5334`;
main `.../worktree_copy_stage_snapshot_origin.rs:51-121`,
`174-203`);
it did not take the branch's creation-instant proof.
Main's maintenance of the files is also overtaken by the source move and split
(`9cc7df8f05` and the rounds that followed it) and by formatting commits such as `57bf0918fc`.
No other rule the branch adds to `SPEC.md` is on `main` as of `7a76ea9fc4`
(`git grep` finds no `createdAfter`,
`CLOCK_INVERSION_PHRASE`,
`intended_entries` record,
`KEPT_SUFFIX`,
`keep_aside`,
or `Role::ClaimFile` on `main`).

## The stated limit the decision asks for

The owner's answer of 2026-11-16
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:75-97`,
`221-225`) says the mechanism stands as built,
with "No wait on the add",
and that two rare losses are a stated limit on the package's page:
"A snapshot a person made in the same instant as the wrapper's record,
or with the clock set back,
is deleted as the wrapper's own".

Is that limit stated on the package's page?

On `main`:
**no.**
`package/git-policy/cli/README.md` does not state it.
Main's nearest paragraphs are the snapshot section
(main `README.md:1566-1591`),
which says what a snapshot holds but not who can have one deleted,
and the interrupted-snapshot paragraph
(main `README.md:8906-8911`),
which states a different limit:
the folder is kept when the source and journal are on different filesystems,
when the snapshot's filesystem ID disagrees,
or when an older record lacks that ID.
Main's `SPEC.md:5292-5293` keeps a legacy `after=` record;
main `SPEC.md:5332-5335` says a snapshot another party makes between the read and the wrapper's creation
carries a later transaction too and must be renamed onto the stage name before reaping.
Neither says the owner's sentence.

On the branch:
**no on the package's page,
and the branch's tip partly changed the sentence it asks for.**
The branch did not change `package/git-policy/cli/README.md`
(it is absent from the branch's 25 changed files).
Branch `README.md:1181-1225` says what a snapshot holds and gives no limit for a snapshot deleted as the wrapper's own.
Branch `SPEC.md:4201-4205` says what the proof shows,
never who made the snapshot,
and that a snapshot another party makes between the read and the wrapper's creation
carries a later creation instant too and must be renamed onto the stage name before reaping.
Branch `SPEC.md:4807-4816` says a clock that went back keeps the folder and never deletes it,
which is a later rule of this branch and makes the decision's clock-back half no longer describe the branch's tip.
The package's `README.md` on both sides lacks the limit the owner asked for.

## What is missing and what it would cost a person

Nothing in this page proposes a round.
The following is the gap as the files stand.

Main lacks:
the no-absent-claim repair and its non-linked bytes (main claim files `unreadable_records.rs:235`,
`243`),
the multi-name `ClaimFile` rule (main `worktree_copy_private_path.rs:91`),
the `.made` sweep guard (main `worktree_copy_stage_claim_swept_files.rs:96-112`),
the `.done` and `.made` proofs of an add (main `worktree_copy_stage_claim_reaping_of_a_claim.rs:142-144`),
the `intended` record and deep proof for a copy stage (main `worktree_copy_stage_claim_reaping_of_a_claim.rs:186-219`;
main `SPEC.md:8655-8668`),
the mode-independent,
own-account,
failed-look handling of a stage folder
(main `worktree_copy_stage_claim_reaping_of_a_claim.rs:203-215`),
the bounded plain-file reader at `.made`,
`intended` and `.kept`
(main `worktree_copy_stage_made_object.rs:289-290`),
and the kept-stage cache and clock-inversion keep (absent from main).
Main also lacks the creation-instant proof itself;
its transaction bound is a different answer,
and the stated limit for the loss of a person's snapshot in the window after the journal change is not written
on the package's page.

What a person pays while these states stay:
a person's btrfs snapshot can be deleted as an interrupted add's stage with files that exist nowhere else;
a person's file put into an interrupted copy's stage folder can be deleted with the folder,
including the only copy;
a hard-linked claim,
a Git-mode stage folder,
or a named pipe at a record can stop or hang
every command of the repository until the person finds and removes the offending name.
The branch's own `SPEC.md` still states that a snapshot another party takes between the read and the write
must be renamed onto the reserved stage name to be affected
(branch `SPEC.md:4201-4205`),
so even the branch's mechanism does not claim to protect that case.

## What this page rests on

Every statement about behaviour here is from reading the named files at branch `8b7c98aa6e`
and `main` at `7a76ea9fc4`,
or from the commit messages and decision text cited inline.
No program was built,
no test ran,
and no behaviour was measured in this run.
The page is unapproved and non-final;
the commits it names are history and were not changed.
