# The checkout migration and the bytes a deletion proves

Status:
**unapproved and non-final.**
Written by the round for issue 6420 on the branch
`fix/git-policy-cli-issue-6420-the-checkout-migration-loses-no-data-in-the-four-ways-its-issue-names`,
which was made from `main` at `0aca455570`;
the owner declares completion.
This page says what the four losses of that issue were in the code,
what the round changed,
what each control asserted and how it stood on both trees,
and what stays open.

## The four losses, in the code as `main` had it

`C` stands for `src/native/subvolume/`.

1.  **An entry of the old tree whose time went backwards and whose bytes are newer.**
    The carry of `--remove-old` is `Run::pass_late` (`C/subvolume_run.rs:320`),
    an update-only pass called by `carry_late_writes` (`C/subvolume_rollback_carry_back.rs:101`),
    which `remove_old_tree_seamed` runs (`C/subvolume_rollback_removal.rs:105`),
    and the old tree is deleted at `C/subvolume_rollback_removal.rs:155`.
    For a path both trees hold,
    `Pass::copy_file` decided on the modification time alone (`C/subvolume_sync_copy_one_entry.rs:186`),
    and neither file was read.
    So an entry put back into the old tree from a backup was taken for the checkout's own copy,
    was recorded nowhere,
    and went with the old tree at exit status 0.
    `--rollback` reached the same state from the other side:
    its carry-back is an update-only pass from the checkout into the original tree (`C/subvolume_rollback_swap.rs:115`).
2.  **A write that keeps the size and the time.**
    The second test of that decision was `file_is_equal` (`C/subvolume_sync_copy_one_entry.rs:190`),
    which compares size,
    modification time to the nanosecond and the mode bits
    (`C/subvolume_sync_pass_state_and_checks.rs:224`).
3.  **A write that lands in the listing window.**
    `Pass::visit` reads each child's metadata from the listing,
    and `handle_child` judges the entry by it (`C/subvolume_sync_source_child.rs:36`),
    so a write between the listing and the entry's own turn left the entry looking equal to its copy.
    Two names of one hard-linked file share an inode,
    so the same window lost the bytes under both.
4.  **A file turned into a named pipe after the listing.**
    `Pass::copy_file` opened the source with `File::open` (`C/subvolume_sync_copy_one_entry.rs:210`),
    and opening a pipe for reading waits for a writer that may never come,
    while the last delta holds `.git/index.lock`:
    `C/subvolume_migrate_steps.rs:160` takes it,
    and `:164` runs the pass.

Three faults stood beside those.
The first is `.git/index.lock` left behind when a step failed between the take at
`C/subvolume_migrate_steps.rs:160` and the release at `:324`,
and,
in the conversion,
between `worktree_convert_phases.rs:188` and its two releases at `:209` and `:214`.
The second is that a pass which only adds never listed the destination's extras
(`C/subvolume_sync_directory_visit.rs:185`),
so a rollback put back what the checkout had deleted and said nothing.
The third is that a loose ref file the checkout had packed shadowed the packed value after a rollback,
because Git reads a loose file first and the carry-back never deletes.

## The mend

`C/subvolume_tree_proof.rs` is new.
`proved_to_stand` compares one entry's bytes with the bytes at the same path in the tree that is kept:
a file block by block through `plain_file::open_plain_file`,
which refuses a pipe instead of waiting on it,
a symbolic link by the name it holds,
and a named pipe by its kind.
`is_bookkeeping_of_this_program` names the index and its lock,
this program's partial copy and its lock-holder records,
which the migration rewrites on purpose and which are nobody's bytes to keep.
`written_at_or_after` reads a file's change time,
which is the kernel's and which no program can set back.

`C/subvolume_what_a_deletion_keeps.rs` is new as well.
It walks the tree a deletion is about to remove,
moves every entry it cannot prove to stand in the kept tree into `<root>.kept-from-the-deletion` under the path it
held,
and says each one.
A file is read only when its change time is at or after the moment the journal records the migration beginning,
so a quiet checkout is proved without reading it.
An entry the folder cannot take is refused with its path named,
and nothing is deleted.

`C/subvolume_rollback_removal.rs` runs that proof after the carry and before `remove_tree`,
and `C/subvolume_rollback_swap.rs` runs it after the carry-back and before the exchange,
so `--rollback` refuses before anything is exchanged.
`C/subvolume_sync_copy_one_entry.rs` opens the source with `plain_file::open_without_blocking`,
which is `O_NONBLOCK | O_NOFOLLOW`,
and a name that is a link now is counted as one that changed rather than followed.
`C/subvolume_migrate.rs` runs the exchange and the finish as one body whose failure gives back every index lock that
holds this migration's token,
and `worktree/worktree_convert.rs` wraps its phases the same way and releases its own lock.
A kill the run's own hook simulates is not a failure:
a real kill leaves the locks,
and the run that resumes takes them again by their token.

`C/subvolume_sync_directory_visit.rs` counts the destination's extras in a pass that only adds
(`SyncStats::destination_only`),
and `C/subvolume_rollback_carry_back.rs` says them in the rollback.
That file also removes the loose ref files of the original tree whose name the checkout's `.git/packed-refs` holds,
and says each value that went.
`C/subvolume_journal.rs` gains `started_at`,
the moment the journal records the migration beginning.

## The controls

All seven are in `subvolume_no_data_is_lost_tests.rs` and run on the stand-in platform,
which copies on a plain directory and exchanges two names with the kernel's own rename,
so none of them needs a btrfs subvolume.
The issue expected a rented machine for all four,
and the round that read `main` was wrong about that.
Each control asserts a person's bytes:
whether they stand anywhere the command could have put them,
found by walking the fixture for the content itself,
so no assertion rests on a message,
a count or a bookkeeping file.
The ordinary case they are paired with is `a_quiet_tree_is_deleted_with_nothing_kept`,
which holds on both trees.

Red,
on `main`'s own code with only the controls added:
8 of 10 failed and 2 passed.
The second pass was the control's fault and not the code's.
It planted the pipe on `src/main.rs`,
which has two names,
and a file with two names is hard-linked to the pass's earlier copy of the same inode before the source is opened,
so the wait was never reached.
It now plants the pipe on `README.md`,
which has one name,
and takes the destination's copy away in the same seam step,
because a pass that finds the destination's entry equal to the listing never opens the source either.
With that,
the wait is what the tree without the guard does:
its run of that one control was still going at 180 seconds,
when the harness stopped it.
The other seven failed for their own reason,
each quoting the command's lines and the lost content.

Green,
on the branch:
384 controls of `subvolume::` ran,
383 passed,
and the one that failed is `subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind`,
which asks for a ZFS fixture root that a rented machine has none of and which the package's guide names as the one
control a rented machine cannot run.

## What this does not close, and why

A write into the tree that is deleted which lands after the proof has read that entry is still lost.
Closing it would need the deletion to hold something the writer must take,
and the tree may be on a filesystem with no such primitive.
The window is smaller than the one before:
it starts at the proof's read rather than at the migration's listing,
and it is stated here rather than closed.

A rollback proves the checkout's bytes against the original tree before the exchange,
so a write into the checkout between the proof and the exchange is not seen.
The exchange is the next step,
and it takes no lock the checkout's own writers respect.

The proof reads both trees' files whose change time is after the migration began.
On a checkout a tool has been writing into,
that is every file it wrote,
read once per deletion.

The command makes no judgement of the form "the checkout's copy is newer,
so the old tree's is stale".
It keeps what it cannot prove and names it.
