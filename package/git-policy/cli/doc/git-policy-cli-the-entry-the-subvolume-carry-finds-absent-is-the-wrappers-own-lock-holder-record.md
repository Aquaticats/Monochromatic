# The entry the subvolume carry finds absent is the wrapper's own lock-holder record

Status:
unapproved and non-final.
Written by the round for issue 6827,
on the branch `fix/git-policy-cli-issue-6827-...`;
the owner declares completion.
The round did what this page says it did,
checked it as this page says it checked it,
and the section "Open" says what is not settled.

Issue 6827:
`subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree`
of the `native_binary` target failed in two whole runs of that target on rented machines on 2026-12-01,
and passed in three,
with the refusal saying one entry of the old tree was absent from the destination.
This page is that round's report,
one section per step of its brief,
and the measurement its two controls rest on.

## What makes an entry absent and predating the catch-up

The refusal belongs to the removal,
and not to the migrating run.
`subvolume_rollback_removal.rs` runs `carry_late_writes` before it deletes the old tree,
and that calls `Run::pass_late`,
whose line is `late writes (files written to the old tree after the catch-up)`,
with `update_only` and `created_since: Some(since)`
(`subvolume_run.rs`).
`since` is the second the migration recorded for its `catchup` step,
which is `Journal::seconds_of("catchup")`:
the mark's milliseconds divided by a thousand,
and both are whole seconds since the epoch.

An entry is absent from the destination when the checkout has nothing at that path,
and it predates the catch-up when the old tree's entry is modified in an earlier whole second:

```rust monochromatic-lint-skip-rustdoc
let existing: Option<Metadata> = std::fs::symlink_metadata(&destination).ok();
let older_than_since: bool = match self.options.created_since {
    Some(since) => metadata.mtime() < since,
    None => false,
};
if existing.is_none() && self.options.update_only && older_than_since {
    self.stats.left_out.push(relative);
    return Ok(());
}
```

That is `Pass::handle_child` of `subvolume_sync_source_child.rs`.

The two conditions protect a person's work.
An entry the checkout lacks that predates the catch-up was either deleted in the checkout on purpose,
or put back into the old tree from a backup,
since an unpacked backup carries old timestamps.
No check tells the two apart.
So the command counts the entry,
writes its relative path to `.cli-git-migrate-<name>.left-out.txt` beside the checkout,
names it,
and deletes nothing until `--discard-left-out` says the loss is meant.
The comparison is in whole seconds on both sides,
which is the first half of why the original control alternated:
two trees whose entries differ only by the second they fall in refuse in one run,
and carry the entry over in the next.

## The entry, and the run that named it

The entry is one file of this program's own lock-holder records,
and the refusal names it in full:

```text
.git/cli-git-lock-holders/<pid>.<digest>
```

Copied from the binary control's failing run in this round,
on the rented machine,
before the mend,
whose whole output the round kept in its own file:

```text
late writes (files written to the old tree after the catch-up): 1 entr(ies) absent from the destination were left out because they predate the catch-up
git monochromatic-git-policy-cli migrate-to-subvolume: refused: <fixture>/repo.before-subvolume did not reach <fixture>/repo: 1 entr(ies) absent from <fixture>/repo and older than the catch-up (.git/cli-git-lock-holders/31423.295b97938a23d69dec92d54de39ef0fc) (the whole list is in <fixture>/.cli-git-migrate-repo.left-out.txt)
```

The `<fixture>` stands for the run's own fixture folder,
which is a path of the machine's account and not of this repository.
A probe of the original control's own steps on the same machine refused the same way,
naming `.git/cli-git-lock-holders/27412.5d5e5131d585e787bee8a897a5372f62`.

## The writer and the moment

The writer is the migrating command's own process,
at its start,
and before it creates the stage subvolume.

Every command of this program first calls `abandoned_locks::meet_the_locks_of_the_working_directory`.
That calls `lock_holder_records::record_this_process`,
which writes `<common git dir>/cli-git-lock-holders/<own pid>.<digest of its birth identity>`:
one file per process,
created with `openat(… O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC)`.
The record is removed by the next start of any command in that repository,
whose `RecordedHolders::sweep` deletes every record whose holders have all ended
(`lock_holder_records.rs`,
`lock_holder_record_reads.rs`).

A trace of every file event of the probe's runs,
filtered to the folder,
shows the three moments.
Each line starts with the process number that made the call.

```text
27412 mkdir("<fixture>/repo/.git/cli-git-lock-holders", 0777) = -1 EEXIST (File exists)
27412 openat(AT_FDCWD, "<fixture>/repo/.git/cli-git-lock-holders/27412.5d5e5131d585e787bee8a897a5372f62", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0666) = 3
27412 unlink("<fixture>/repo/.git/cli-git-lock-holders/27404.f93c98ccc314b7fa222e3a3387e8e423") = 0
```

The first two lines are the migration writing its own record at its start.
The third is the same start sweeping the record of the dry run before it,
whose process had ended.
The records' own text is not quoted:
each line names its writer's birth identity,
and with it the boot and the machine,
which no file of this branch may hold.

The migration's own record then travels with the tree,
because the last copy carries the whole `.git` folder:

```text
probe: records in the old tree after the migration: <fixture>/repo.before-subvolume/.git/cli-git-lock-holders
probe:   27412.5d5e5131d585e787bee8a897a5372f62 mtime_second=1796137060 bytes=151
probe: records in the checkout after the migration: <fixture>/repo/.git/cli-git-lock-holders
probe:   27412.5d5e5131d585e787bee8a897a5372f62 mtime_second=1796137060 bytes=151
```

One wrapped command in the checkout removes the checkout's copy,
and nothing touches the old tree's:

```text
27431 openat(AT_FDCWD, "<fixture>/repo/.git/cli-git-lock-holders/27431.1c1d887c29af903c4f7c73bde1794eeb", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0666) = 3
27431 unlink("<fixture>/repo/.git/cli-git-lock-holders/27412.5d5e5131d585e787bee8a897a5372f62") = 0
```

The migration's journal of that run holds the second the carry compares against:

```text
"started": "2026-12-01T14:57:40.978Z",
"catchup": { "state": "done", "at": "2026-12-01T14:57:41.249Z", "epoch_ms": 1796137061249 },
```

So the record was written in second 1796137060,
and the catch-up was recorded at 1796137061.
The record predates the catch-up,
the checkout no longer holds it,
and the carry left it out.
That migration took 271 ms from its start to its catch-up.

## Whether a person's migration meets the same moment

Yes,
with no other program running and no fixture in the way.
`--remove-old` begins like every other command of this program:
it writes its own record,
and it sweeps the ended ones,
so it removes the checkout's copy of the migration's record itself,
before its carry compares the two trees.
A person who runs the migration and then the removal therefore meets the refusal whenever the migration
crossed a second boundary between its start and its catch-up.
The measured 271 ms makes that likely,
and `2 of 5` whole runs made it visible.

## The cause: the command's, not the fixture's

The entry is written by the migrating command itself,
not by the fixture and not by another program working in the checkout,
and the copy the checkout loses is removed by the program's own sweep.
So the refusal tells a person to accept the loss of the command's own bookkeeping,
and the remedy it names,
which is `--discard-left-out` or deleting the old tree by hand,
is about a file the person never had.
The cause is the command's.
The refusal itself is right for a person's file,
and it stays exactly as it was:
what changes is that the folder of the program's own records no longer counts as one.

## The mend, and its controls red before it

`Run::pass_late` now leaves `<root>/.git/cli-git-lock-holders` alone whole,
as every pass already leaves `index.lock` alone,
and the spelling comes from the writer itself:

```rust monochromatic-lint-skip-rustdoc
fn own_record_folder() -> PathBuf {
    return crate::lock_holder_records::folder_of(Path::new(".git"));
}
```

A source entry under that folder is neither copied nor counted,
so a record the checkout lost cannot hold the deletion back.
The copy passes still carry the folder,
which is what keeps an index lock a kill left in the new tree explainable by the record of its writer.
The `--discard-left-out` refusal and the `.cli-git-migrate-<name>.left-out.txt` list are unchanged for every
other entry.

Two controls reach the moment on purpose,
and both were red before the mend and green after it.

- `subvolume::the_removal_is_not_held_back_by_the_lock_holder_record_of_the_migration`
  runs the real migration through the built executable,
  asserts that the record the migration wrote is in both trees,
  removes the checkout's copy with a real wrapped command,
  puts the record's second five seconds before the clock,
  which is what crossing a second boundary does to it,
  and requires `--remove-old` to end at status 0 and to delete the old tree.
  Before the mend it failed with the refusal above,
  naming `.git/cli-git-lock-holders/31423.295b97938a23d69dec92d54de39ef0fc`.
- `subvolume::subvolume_rollback::tests::the_lock_holder_record_of_the_migration_holds_no_deletion_back`
  does the same on the stand-in platform in 0.07 s.
  It plants the record with the writer's own text,
  which is `lock_holder_records::record_text` of a `self` line,
  and its second in 2001.
  Before the mend it failed with the same refusal,
  naming `.git/cli-git-lock-holders/29814.0123456789abcdef0123456789abcdef`.

## The count afterwards

Six whole runs of the target the control lives in,
`mise run //package/git-policy/cli:native:rented:test:binary -- <the round's machine> --no-fail-fast`,
on rented machines of the one size the decision fixes,
one machine at a time,
and the control of issue 6827 passed in every one of them,
as did the new binary control beside it.
Each run is named here with the tree it ran on.

- on the branch alone:
  1,449 tests run,
  1,435 passed,
  14 failed,
  6 skipped,
  and the run took 299.454 s;
- on the branch alone:
  1,449 tests run,
  1,434 passed,
  15 failed,
  6 skipped,
  and the run took 354.353 s;
- on the branch alone:
  1,449 tests run,
  1,435 passed,
  14 failed,
  6 skipped,
  and the run took 297.198 s;
- after `origin/main` at `593d1bb132d0a8badb93d56e04502afdc5f897dc` was merged in:
  1,451 tests run,
  1,442 passed,
  9 failed,
  6 skipped,
  and the run took 304.859 s;
- after `origin/main` at `ee7ba827e11235f4e646e8137082465d93a115d6` was merged in:
  1,451 tests run,
  1,442 passed,
  9 failed,
  6 skipped,
  and the run took 303.273 s;
- after `origin/main` at `fcec072cb92f4ca5baa05a157e5364fabbe592d9` was merged in:
  1,451 tests run,
  1,442 passed,
  9 failed,
  6 skipped,
  and the run took 305.074 s.

Every failure in the last three runs is one this guide already names for such a machine:
the eight controls that ask for a ZFS fixture root,
and `commit_when_the_service_stops::a_commit_that_waits_longer_than_the_silence_still_lands`,
which alternates under a suite this size and nothing of this branch reaches.
It failed there with `the landing it waited for is longer than the silence bound: 815.995342ms`.
The first three runs also failed the five controls the guide lists as the code's own faults
(`worktree_add_source_proof`'s three,
`worktree_checkout_workers`,
and `worktree_clone`),
and two of them failed
`worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`;
neither name failed in the last three runs,
because `main`'s own rounds had mended them by then.

One whole run of the library's own target was made on each side of the first merge,
`native:rented:test -- <the round's machine> --no-fail-fast`.
Before it,
11,899 tests ran in 228.166 s:
11,897 passed,
55 were skipped,
and the two that failed are the two this guide says a rented machine cannot do the work of
(`subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind` and
`worktree_clone_forced_removal::taskless_namespace_walk::tests::a_tasks_namespace_answers_its_id_and_a_table_with_no_task_answers_none`).
After that merge it ran 11,915 tests in 229.399 s:
11,913 passed,
55 were skipped,
and the same two failed.
The library control of the mend was run alone on the tree of the last merge and passed
(`subvolume::subvolume_rollback::tests::the_lock_holder_record_of_the_migration_holds_no_deletion_back`),
and that tree's check and clippy were green.

## Open

The `commit_when_the_service_stops` failure is a different module's and this round did not investigate it.
A second wrapper state folder under `.git` could meet the same shape,
and no round has measured whether one does:
the carry now leaves the lock-holder records alone,
and nothing yet says what a transaction record or a push-failure notice should do there.
The owner declares completion.
