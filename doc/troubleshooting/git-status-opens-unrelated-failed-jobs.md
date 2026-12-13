# Git wrapper 0.6.1-alpha.87 opens unrelated failed jobs during status

Codex recorded this unapproved investigation at 2026-12-13T03:54:28+00:00.
The filenames in the source excerpts are relative to `package/git-policy/cli/src/`
and the named folders within it.

## Symptom

`git status --short --untracked-files=no` succeeds and reports the expected files.
Yet the system call trace shows `openat` calls for failed relink,
push and review jobs when Git is looking for unfinished worktree removals.
A review filename containing the body of a removal can also cause that removal to be retried.

## Root cause

The [failed removal measurement](../../package/git-policy/cli/doc/what-a-failed-removal-leaves-today-2026-12-08.md)
separates the notice printed for a leftover folder from the retry.
The notice already selected filenames.
In `5859b42599`,
the retry still asked for every failed item in age order and read the file before checking its kind.
See `extra_working_folders_for_one_project/removing_a_linked_worktree/`,
`worktree_remove_hand_over_queue_and_wake.rs:473` to `:494`.

```rust
// worktree_remove_hand_over_queue_and_wake.rs:473
for (id, _queued) in
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::entries_oldest_first(
        work.as_path(),
        FAILED,
    )
{
    let failed: PathBuf = state_directory(work.as_path(), FAILED).join(id.as_str());
    let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(failed.as_path()) else {
        continue;
    };
    let Ok(item) = WorkItem::decode(text.as_str()) else {
        continue;
    };
    if item.kind != WorkKind::SubvolumeDelete
        || item.branch_ref != WORKTREE_REMOVAL_REFERENCE
        || item.tries != 0
```

The shared queue code lives in `what_the_wrapper_and_the_commit_helper_say_to_each_other/`,
under `the_names_states_lease_and_verdicts_of_a_queued_work_item/`.
At `d705ebef05`,
`work_item_ids_and_names.rs:249` requires the delimiter after the kind.
Both the older name and a name containing a digest of the parent pass this check.

```rust
// work_item_ids_and_names.rs:249
pub(crate) fn names_a_subvolume_delete(name: &str) -> bool {
    return name
        .strip_prefix(WorkKind::SubvolumeDelete.name())
        .is_some_and(|tail| return tail.starts_with('-'));
}
```

The retry supplies this predicate at `worktree_remove_hand_over_queue_and_wake.rs:480`.
The directory reader applies it before fetching metadata or sorting.
It still lists the directory.
See `work_item_state_directories_and_claim_names.rs:194` to `:205`.

```rust
// work_item_state_directories_and_claim_names.rs:194
if !accept(name.as_ref()) || is_a_staging_name(name.as_ref()) {
    continue;
}
```

The remaining candidates still have to pass the body checks,
including these at `worktree_remove_hand_over_queue_and_wake.rs:492`.

```rust
// worktree_remove_hand_over_queue_and_wake.rs:492
if item.kind != WorkKind::SubvolumeDelete
    || item.branch_ref != WORKTREE_REMOVAL_REFERENCE
    || item.tries != 0
{
    continue;
}
```

## Verification

Run these controls from the checkout.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- \
  a_failed_review_name_cannot_requeue_a_removal \
  a_removal_name_needs_the_kind_delimiter_but_no_parent_digest
```

The review case failed at `5859b42599`.
The repair in `fd3c0f842c` kept the misfiled job out of the retry queue.
Accepting every nonempty filename again in the disposable worker at `d705ebef05` made the test fail again.
The real Btrfs handover run passed all 37 selected tests.

For the read count Codex used an isolated checkout on ZFS,
a private home and a generated set of 1,436 failed jobs occupying 5,526,227 bytes.
Only counts,
filename lengths and file sizes came from the working set.
Generated records used a disposable parent and reference.
They included 1,123 relink jobs,
125 pushes,
83 reviews,
43 subvolume deletions,
30 trash jobs,
22 prewarms and 10 maintenance jobs.
No live failed record was moved or rewritten.

- With no jobs the trace had no failed job opens.
- On the same populated fixture `.87` opened 1,479 records,
  with metadata reads for 1,436 names.
  The debug build at `4f6de32192` opened 86 records,
  all for subvolume deletion,
  and read metadata for 43 names.
  The notice and retry each read those 43 records.
- Over nine interleaved groups `.87` took a median 8.131 times the empty command
  (7.758 to 8.871).
  Repeated empty commands gave a median ratio of 1.039 (0.902 to 1.175).
  Repeated populated commands gave 1.004 (0.988 to 1.039).
  Both command streams matched the underlying Git command.
  The fixture checked every record's name and content digest after the calls.

### Published executable comparison at 2026-12-13T04:10:52+00:00

Codex checked [Git `0.6.1-alpha.88`][git88] against the published `.87` on the same generated workload.
This verification awaits owner review.

- The `.88` trace had 86 opens and metadata reads for 43 names,
  all for subvolume deletion.
  The `.87` trace had 1,479 opens and metadata reads for 1,436 names.
  Both checks used `git status --short --untracked-files=no`.
- Across nine interleaved groups the median elapsed time ratio for `.88` to `.87` was 0.169 (0.160 to 0.205).
  The controls repeating the same release gave 1.023 (0.978 to 1.061) for `.87`
  and 1.020 (0.878 to 1.329) for `.88`.
  The release comparison includes all the changes between the executables.
  Only the trace locates the reduction in failed job reads.

[git88]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.88

## Verified workarounds

The wrapper repair is the tested remedy.
There is no recommended manual queue edit.
The directory walk and the work on matching records remain.

## What does not work

Filtering only the leftover folder notice still left all 1,436 records on the retry path.
A matching job body alone gave a false positive under the review name.

## Upstream filing artifact

Nothing to file upstream.
The retry belongs to this repository's wrapper.
Owner review of the change remains open.
