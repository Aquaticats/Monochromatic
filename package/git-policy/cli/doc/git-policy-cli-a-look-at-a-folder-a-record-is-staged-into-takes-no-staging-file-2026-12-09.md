# A look at a folder a record is staged into takes no staging file another command is writing

Unapproved and non-final.
Only the project's owner declares this work complete.
Written by the round
`git-policy-cli-no-look-at-a-folder-of-records-removes-or-claims-the-file-another-command-is-still-writing`
on 2026-12-09,
on the tree of commit `1b4f1d0299` merged with `main`.

## What this page holds

Many commands of this wrapper run at once in one repository,
and each writes small records into shared folders by staging the bytes in a file of the same folder
and then publishing that file over the record.
A look that lists such a folder and takes every name for a record can remove,
rename or claim the file another command is still writing,
and the record that command was writing is lost whole.

`main` mended one such look before this round,
for the leavings of a removal
(`foundation::private_storage`'s `is_a_staging_name`,
`doc/git-policy-cli-the-leavings-look-skips-a-staging-file-a-writer-fills-2026-12-08.md`).
This page holds what a trace of the crate's other staging writers and the looks that list their folders found,
which of those looks were mended,
the controls that hold each mend,
and what stays as it is.

## The two shapes of a staging name, and what each look asks

The crate makes two shapes,
and each maker owns the test of its own shape,
so a look asks a maker's test and types no pattern of its own.

The first shape is a leading dot,
then the record's own name,
then a dot,
then `tempfile`'s random text,
then `.partial`.
`foundation::private_storage::staging_beside` makes it,
through `write_private_file`,
`write_private_file_unsynced`,
`write_exclusive_synced`,
and both replacing writers of `foundation::private_storage_replacing_a_record`.
`foundation::private_storage::is_a_staging_name` is its test,
and it asks that the record's part and the random part are both not empty.

The second shape is the record's own name,
then `.tmp.`,
then the process number,
then a dot,
then the clock reading in nanoseconds.
`subvolume::subvolume_file_write_steps::write_beside_then_rename` makes it.
That file gained the maker `staging_sibling_beside`,
the name builder `rename_staging_name`,
and the test `is_a_rename_staging_name` beside them,
so this shape's maker and its reader are built from one function as the first shape's are.
The test asks for a record's part that is not empty,
then `.tmp.`,
then two fields that are whole numbers.
The limit that leaves is stated in its doc:
a published file of a person's whose own name ends in `.tmp.` and two numbers is read as a staging file and left.

A look asks the test of the shape whose writer fills the folder it lists:

- the around-removals-begun folder,
  the push notice folder and its orphan folder,
  and the relink notice folder are filled through `staging_beside`,
  so their looks ask `is_a_staging_name`;
- the destroy folder is filled through `write_beside_then_rename`,
  so its look asks `is_a_rename_staging_name`.

A later round that adds a writer of the other shape to one of these folders must widen that folder's look.

The looser test of `worktree_clone_origin_cleanup::origin_cleanup_reading`,
which asked for a leading dot and the record's suffix,
answered the same question with a wider answer:
that folder's only writer publishes through `staging_beside`.
It is folded into the maker's test,
and the published name and its line in `source_guard/items_nameable_from_outside_release.txt` go with it.

## The folders, their writers, and the looks that list them

A trace of the crate found 54 call sites of the two makers' writers in 40 release files,
writing into the folders below.
Each entry names the folder,
the writer that stages into it,
every look that lists it,
whether that look removes,
renames or claims a name it did not write,
and what the round did about it.

### `monochromatic-git-policy-cli/around-removals-begun`

The writer is `worktree::worktree_removal_around_begun::record_around_begun`,
through `replace_private_file_unsynced`.

The look is `prune_around_begun` in the same file,
which removes every name whose registration folder is absent.
It told no staging file from a record.
**Mended**:
it skips every name `is_a_staging_name` accepts,
before it reads or removes anything.

### `monochromatic-git-policy-cli/recorded-destroys`

The writers are `record_destroy_with_owner`,
`record_destroyed` and `record_leaving` of `worktree::worktree_removal_interrupted_destroy`,
all through `write_beside_then_rename`,
which is the second shape.

The look is `worktree::worktree_removal_finishes_an_interrupted_destroy::finish_interrupted_destroys`,
which reads every name of the folder as a destroy record
and answers one it cannot read with a line for the person and `forget_destroy`,
which removes it.
It told no staging file from a record,
and the test of the first shape would not have recognised this shape.
**Mended**:
it skips every name `is_a_rename_staging_name` accepts.

### `monochromatic-git-policy-cli/notices`, and `monochromatic-git-policy-cli/orphaned-notices`

Four writers stage into `notices`,
all through `replace_private_file_unsynced`:
`record_push_skip`,
`record_no_remote_at_the_address`,
and `record_push_failure` of `push::push_failure_notice`,
and `record_push_report` of `push::push_failure_notice_reports`.
The writer into `orphaned-notices` is `record_lost_push`,
through `write_private_file_unsynced`.

One look lists both folders:
`read_records_from` of `push::push_failure_notice`,
through `push_failures_for` and `orphaned_push_failures`.
It claims every name that is no claim by renaming it,
and it told no staging file from a record.
**Mended**:
it skips every name `is_a_staging_name` accepts,
before it reads or claims anything.

A second look lists `notices`:
`clear_push_failures_before` of `push::push_failure_notice_cleared_after_a_push`,
which removes a name older than a cut-off whose name begins with the branch prefix.
A staging file begins with a dot and never with that prefix,
so this look cannot take one.
Left as it is.

### `monochromatic-git-policy-cli/relink-notices`

The writer is `repair::package_repair_relink_notice::record_notice`,
through `replace_private_file_unsynced`.

The look is `take_notices` in the same file,
which reads and removes every name of the folder.
It told no staging file from a record.
**Mended**:
it skips every name `is_a_staging_name` accepts.

### The queue's state folders, and the leavings folder

These were mended before this round,
by the merge `37198d64e9`:
`landing::work_item_state_directories_and_claim_names::entries_oldest_first`,
which thirteen readers use,
and `leaving_records` and `forget_the_leaving`,
which live in `worktree::worktree_removal_leaving_that_outlives_its_record`.
Their writers stage through `staging_beside` as well,
and both ask the maker's test.
Nothing in this round's trace found a look over those folders that was missed.

Two other looks list state folders and were checked here:

- `worktree::worktree_removal_a_folder_a_failed_removal_left`
  lists the `failed` folder and takes names that begin with a removal's kind,
  which a staging name's leading dot never does;
- `worktree::worktree_remove_hand_over_queue_and_wake`
  and `landing::service_handoff_push_notices` read names through
  `landing::work_item_ids_and_names::object_of_a_record_name`,
  which a staging name does not parse as.

### The other folders a record is staged into, each left with its reason

- `kept_references::kept_reference_record`'s folder:
  the look removes only a name whose bytes parse as a record
  and whose reference the repository no longer holds after a grace,
  so a staging file is skipped twice before anything is removed.
- the claim-watch note store (`landing::service_claim_watch_reading_the_store`):
  the look reads only names with the watch extension,
  which a staging name does not carry.
- the owed-index-update records (`landing::the_record_of_an_owed_index_update`):
  the look reads names with the owed extension and removes the settled ones only.
- the held-commit records (`landing::held_commit_record`):
  its writer stages as `<sequence>.tmp`,
  which is neither of the two shapes,
  and the look reads names with the held extension only.
- the retry plan store of `push::push_retry_store` and `push::push_retry_store_loaded`:
  one look removes only what it read as this branch's plan,
  and the other reads names with the plan extension only.
- the subvolume journal's folder:
  its writer makes `<the journal's name>.tmp.<pid>.<nanos>`,
  which is a third shape of this file's own,
  and its sweep asks `is_leftover_name` for the journal's own name.
- `merge::merge_isolation_journal` and `merge::merge_isolation_kept_copies`:
  their looks read names that end with the record suffix,
  or that `is_a_record` accepts.
- `shadow::shadow_drawn_renewal_reading`:
  the look reads names that end with `.renewed`.
- `service::service_busy`:
  one look reads names with the open or done extension,
  the other reads confirmations only.
- `worktree_clone_origin_cleanup::origin_cleanup_reading`:
  the look reports a staging name and destroys nothing.
- the snapshot folders of `worktree::worktree_removal_rescue`:
  the look reads every name,
  but `worktree::worktree_removal_rescue_removal_state::removal_of`
  answers undecided while the taker the snapshot registered may be running,
  so the look reaches the records of a writer that is gone and no other.
- `landing::service_scratch_ref_marker_of_a_batch`,
  `landing::the_record_of_an_owed_index_update`
  and the rest of the queue's readers read by the record's own extension or kind prefix.
- the wrapper build store (`binary::binary_wrapper_store`):
  it removes names with its own partial prefix,
  which is a shape of its own.
- the lock's claim files of `lock::single_owner_claim_files`,
  and the clone-mount protocol's attempt folder
  (`worktree_clone_mount_protocol::unanswered_request_names`):
  each has a third shape of its own and its own test of it,
  and neither is one of the two makers this page is about.
- the worktree-copy journal's temporary files
  (`worktree_copying::worktree_copy_atomic_write`):
  its shape is `<name>.<owner token>.<unique>.tmp`.
  Its sweep asks `temporary_writer_token`,
  which is that shape's own inverse.
- the worktree convert journal's temporary files
  (`worktree::worktree_convert_journal_writes`):
  its shape is `cli-git-convert.tmp.<pid>.<nanos>`,
  its sweep asks `maker_of` and the maker's birth identity,
  and the leftover-stage record's writer of the second shape writes into a worktree's parent folder,
  which no look lists by name.

## The controls

Each mended look has one control that is red on `main`'s code and green on this tree.
It plants one record and one staging file made by that folder's writer,
the staging file stopped before its publication,
calls the look,
and asserts the staging file stands byte for byte and the writer's publication then lands.
No staging name is typed into a control:
each holds the file the maker's own function made.

- `worktree::worktree_removal_around_begun`:
  `the_prune_leaves_the_staging_file_of_a_record_where_it_stands`.
- `worktree::worktree_removal_interrupted_destroy`:
  `the_finish_leaves_the_staging_file_of_a_record_where_it_stands`.
- `push::push_failure_notice`:
  `the_notice_look_leaves_the_staging_file_of_a_record_where_it_stands`.
- `repair::package_repair_relink_notice`:
  `taking_the_notices_leaves_the_staging_file_of_a_record_where_it_stands`.

A record that is truly broken still gets what it got before,
which is what shows that a skip of a staging name hides no record:

- `a_published_file_that_is_no_record_is_still_dropped`,
  for the prune of the around-removals-begun folder,
  which reads no record at all and must still drop a published file whose registration is gone;
- `a_published_record_that_is_no_destroy_record_is_still_answered_and_still_forgotten`,
  for the finish,
  which says its one line about a record it cannot use and forgets it;
- `a_record_of_an_earlier_release_is_shown_as_it_was_written`,
  which already stood for the push notice look,
  whose raw-text branch still shows and claims a published file that is no record of this release;
- `a_notice_is_shown_once_and_taken_away`,
  which already stood for the relink notice look,
  which has no grammar and takes any text it can read.

## What stays as it is

A staging file whose writer died before it published stays in its folder for good.
Nothing sweeps one today,
and this round mends nothing for it:
the looks it mended now pass such a file over instead of removing it,
which is the price of never removing another command's file.

Measured on 2026-12-09T03:20:20-05:00 in this repository's own `.git`,
with `find .git -type f \( -name '.*.partial' -o -name '*.tmp.[0-9]*' \)`,
364 files of these two shapes stand:

- 0 in `monochromatic-git-policy-cli/around-removals-begun`,
  0 in `monochromatic-git-policy-cli/recorded-destroys`,
  0 in every `monochromatic-git-policy-cli/notices`,
  0 in `monochromatic-git-policy-cli/orphaned-notices`,
  0 in every `monochromatic-git-policy-cli/relink-notices`;
- 363 under `monochromatic-git-policy-cli-worktree-copy/v1`,
  each inside a `settlement.lock.<uuid>.pending` folder as `.owner.json.<uuid>.partial`;
- 1 under `cli-git-transactions/<uuid>.pending`,
  as `.owner.json.<uuid>.partial`.

The two families under `worktree-copy/v1` and `cli-git-transactions` are not callers of either maker this page traced,
and no look of the two their folders that this round read takes a name for a record.

## What was not verified

- No run has met any of the four losses this round mends.
  Each is read from the source,
  and each control makes the state a run would meet.
- The two shapes' tests are exercised through the makers in the controls;
  `is_a_rename_staging_name` has no control of its own beside them,
  and `is_a_staging_name` had none before this round either.
- The 54 call sites are traced by reading the source,
  and every folder one of them writes into is named above,
  with the looks that list it or the reason no look lists it by name.
  A folder this page does not name is one no caller of either maker writes into.
- The count of staging files above is a reading of this repository's `.git` at one moment,
  not a claim about any other repository.
