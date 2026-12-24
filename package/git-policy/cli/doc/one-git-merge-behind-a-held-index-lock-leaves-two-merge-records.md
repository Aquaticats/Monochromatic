# One `git merge` behind a held `index.lock` leaves two merge records

Unapproved and non-final.
Measured on this branch at commit `dd3194da243` on 2026-12-24 by the built executable's own tests,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs`,
run with
`pants --no-pantsd run //package/git-policy/cli:native.test.binary.host -- merge_saved_behind_index_lock_records`.
Every claim marked "real invocation" is printed by one of those tests;
every claim marked "producer source" is decided at the named file and line.

## The state one merge leaves

A fresh repository holds no merge record.
An empty file `.git/index.lock` stands in place of another program's lock
(`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:208`).
One wrapped `git merge --no-ff --no-edit feature` then exits `0`
(`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:210-213`)
and leaves two `.json` files in `.git/monochromatic-git-policy-cli-merges`
(`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:214-222`).
This is a real invocation of the built program.

The test prints the fields of both records
(`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:441-446`).
With the person's own uncommitted edit on a line the merge changes,
the two records hold:

```text
# printed by package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs
records before merge: 0
records after one git merge with index.lock held: 2
record <uuid>.json: sideRef=<a refs/cli-git/kept/ name> carried=<a refs/cli-git/carried/ name> oldOid=<old commit> newOid=<merge commit> typedRef=<none> conflictPathsHex=<none>
record <uuid>.json: sideRef=<none> carried=<the same refs/cli-git/carried/ name> oldOid=<the same old commit> newOid=<the same merge commit> typedRef=<none> conflictPathsHex=<none>
```

Both records name the same capture ref,
the same old commit and the same merge commit;
one names no side ref and the other names the saved merge's side ref
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:459-520`).
A merge with nothing to carry leaves two records too,
and both name no capture ref (real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:1338-1389`,
asserts at `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:1360-1376`).
The side ref names the merge commit and the branch still names the old commit
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:510-519`).

The contract is the one `SPEC.md` states:
a merge that meets a live foreign `index.lock` "saves its result on a side ref,
exits 0,
and finishes the checkout when the lock frees" (`package/git-policy/cli/SPEC.md:13209-13212`),
and "nothing of it is in the checkout" while saved (`package/git-policy/cli/SPEC.md:13287-13292`).

## Which code writes each record, and why two

The first record is written by `write_merge_intent` in `write_the_record_and_look_at_the_index`
(`package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_apply_record.rs:233`),
called before the merge is applied
(`package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_apply.rs:139`).
Its intent names no side ref
(`package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_apply_record.rs:199-209`,
`package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_apply_record.rs:205`).
The record is written before the look at `index.lock`
(`package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_apply_record.rs:233` and `:273`;
the look is `why_the_checkout_is_not_written_now` at `:126-163`),
so a kill before any checkout byte changes leaves a record recovery can read
(`package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_apply_record.rs:118-120` and `:169-171`).
This is producer source.

The held lock makes that look answer "not now" (`package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_apply_record.rs:126-163`),
and the apply hands the merge to `save_for_a_later_finish`
(`package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_apply.rs:154-166`).
That function clones the intent,
keeps the merge commit on a side ref
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_apply_save.rs:410-413`),
and writes a second record with `write_merge_intent`
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_apply_save.rs:414`).
Its own doc calls it "A second record,
created once like every other" that "names the side ref,
the merge,
and the same capture" (`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_apply_save.rs:312-317`),
and its log line says "beside its first record" (`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_apply_save.rs:431-437`).
This is producer source.

The second record does not see the first for two reasons.
It is a clone given a new random transaction identifier
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_apply_save.rs:379` and `:394`),
and a record's path is `<transaction id>.json` inside the merge folder
(`package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_journal.rs:185-189`).
`write_merge_intent` writes that one new path exclusively and reads no other record
(`package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_journal.rs:351-364`;
exclusive creation is `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/saving_private_files.rs:511-515`).
The first record is not rewritten or removed on the save path.
Records are listed only when a command starts and recovers dead owners
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_records.rs:143-160` and `:229-243`),
and recovery skips a record whose owner still runs
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_records.rs:281-286`),
which the first record's owner does while the merge command runs.
This is producer source.

## What every later command does with the two records

Every wrapped command runs recovery at its start,
read-only commands included
(`package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/first_step_of_a_command.rs:248-266`),
and a merge runs it again before its own round
(`package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_round.rs:174`
into `package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_before_the_merge.rs:86-95`).
Recovery lists the records sorted by file name
(`package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_journal.rs:498-518`,
sort at `package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_journal.rs:516`)
and settles each record whose owner is dead,
one after another
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_records.rs:280-336`).
The two records are independent to recovery,
so either file-name order is settled,
and the tests put the side-ref record first in one run and last in the next
(`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:297-324`).
This is producer source.

### The next `git status`

With the lock released,
the next wrapped `git status` settles both records once in either order:
the branch names the saved merge,
one merge commit stands,
no merge record remains,
the side ref and the capture ref are gone,
and both the person's line and the merge's line are in `lines.txt`
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:545-603`).

Whichever record is settled first:
a record with no side ref and nothing of the merge installed restores the captured work and is discarded
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery.rs:211-229`);
the record with the side ref installs the index entries and files,
moves the branch by compare-and-swap with `update-ref <target> <new> <old>`,
carries the captured work and removes itself as completed
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery.rs:293-346`;
install and branch write at
`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_complete.rs:59-120`).
This is producer source.

The second record then finds the branch already naming the merge
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery.rs:135-137`) and takes the already-landed ending,
which carries the capture again unless this record's own `.settled` marker is there
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_a_merge_the_branch_already_names.rs:147-149`)
and removes the record
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_a_merge_the_branch_already_names.rs:157-167`).
That is why the carry line about the person's edit is printed twice for one merge
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:571-579`;
the line is built at
`package/git-policy/cli/src/merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_carry_notice.rs:142`).

The completed ending prints a notice that is false for a saved merge:
it says "A command that started this merge ended before it moved the branch"
and "the merge's files were already in the checkout"
(`package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_recovery_notice.rs:223-228`).
In this state no command ended,
the saved command exited `0` on purpose,
and no file of the merge was in the checkout
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:593-600`).

### The next `git merge`

The same recovery runs before the typed merge's own round
(`package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_round.rs:174`).
The saved merge lands once,
and the typed merge then finds the side branch already an ancestor of the branch
and is handed to real Git,
which prints `Already up to date.`
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:616-671`;
the ancestor check is `package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_round.rs:264-265`).
One merge commit stands,
no merge record remains,
and the side and capture refs are gone
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:643-655`).

### A commit as the next command

A wrapped `git commit` as the next command settles both records at startup
before its own work,
so the new commit sits on the saved merge commit:
its parent is the saved merge,
one merge commit stands,
no merge record remains,
and both edits are kept
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:673-716`).
Recovery is at `package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/first_step_of_a_command.rs:248-266`;
the startup notices again include the false interrupted-merge line
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:702-707`).

### A commit another program makes in between

A plain `git commit` by another program advances the branch before the next wrapped command.
The next wrapped `git status` leaves the branch at that newer commit,
installs no merge,
removes both records,
keeps the merge commit on the side ref,
drops the capture ref,
and keeps the person's edit
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:731-791`).

The record with no side ref goes through `a_branch_that_moved_awaiting`
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery.rs:185-188`),
whose moved-branch settling sees that nothing of the merge is in the index or worktree and removes only the record
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_moved.rs:160-165`);
it restores the capture and drops the record
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_a_branch_that_moved.rs:178-201`).
The record with the side ref restores the capture and drops its record with `SideRef::Keep`,
so the side ref stays
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_a_branch_that_moved.rs:121-176`,
`SideRef::Keep` at `package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_a_branch_that_moved.rs:171`).
This is producer source.

Two notices are printed for the one merge.
The saved-merge notice is true:
the branch moved after the save and the merge commit stays on the side ref
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:763-771`;
text at `package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_recovery_notice.rs:234-241`).
The other notice is false:
it says "its files were put back and the checkout matches the branch" (`package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_recovery_notice.rs:229-232`),
but nothing of this merge was ever put in the checkout,
and the restored uncommitted edit leaves the checkout not matching the branch
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:763-771`,
where `person_line_kept=true`).

### A killed command in between

A command killed after one record was removed at the `merge-record-removed` phase leaves one record
and leaves the branch either at the saved merge (side-ref record first) or at the old commit (plain record first)
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:807-880`).
The kill phase is reached inside the record cleanup,
right after the record's removal
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_cleanup.rs:430-434`).

The next wrapped `git status` finishes the remaining record through the already-landed ending
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery.rs:135-137`;
`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_a_merge_the_branch_already_names.rs:72-167`):
one merge commit stands,
no record remains,
the side and capture refs are gone,
and both edits are kept
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:856-877`).
The fixture has no remote,
so no push record stands there
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:872-876`).

### `git push`

With a bare remote that `main` tracks and the built commit service running,
the next wrapped `git status` after the saved merge pushes the merge once:
the remote names the saved merge,
one merge commit stands,
no merge record remains,
and one push record stands
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:1211-1266`).
The same holds when the next command is `git push` itself:
the remote names the saved merge,
one merge commit stands,
no merge record remains,
and one push record stands
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:1280-1326`).

Each record's removal owes the push before removing the record
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_cleanup.rs:430-431`;
the merge's own path does the same at
`package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_apply.rs:376-378`).
A push record's id is the kind,
the commit and the branch digest
(`package/git-policy/cli/src/a_hidden_copy_of_git_data_for_preparing_commits/keeping_the_queue_of_work_a_landed_commit_leaves/work_item_record.rs:121-128`),
so both records enqueue the same id,
and the second enqueue finds it known in a state directory and writes nothing
(`package/git-policy/cli/src/a_hidden_copy_of_git_data_for_preparing_commits/keeping_the_queue_of_work_a_landed_commit_leaves/work_item_enqueue.rs:199-225`).
The hand-over hands the push over for both completed and already-landed outcomes
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_handing_over_finished_merges.rs:260-284`).
This is producer source.

## Can work be lost or a branch move backwards?

None of these test runs lost the person's edit or moved a branch backwards.
The branch is moved only by the compare-and-swap `update-ref <target> <new> <old>`
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_complete.rs:114-120`),
so a branch that already moved is not overwritten by the old commit;
when the branch is at another commit and nothing of the merge is installed,
the settling removes only the record and leaves the branch alone
(`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_moved.rs:160-165` and `:401-413`).
The direct commit between the save and the next command leaves the branch at the newer commit and creates no merge
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:772-788`).
The other later commands move the branch from the old commit to the saved merge once and leave one merge commit
(real invocation,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:580-592`,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:643-655`,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:866-871`,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:1254-1263`,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:1315-1324`).

The capture ref is kept while another record still needs it,
and dropped once no record does
(`package/git-policy/cli/src/merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_carry_ref.rs:229-271` and `:394-397`).
Restoring leaves a file alone when its bytes are none of the captured,
old or merged ones
(`package/git-policy/cli/src/merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_carry_apply_clear_and_restore.rs:315-329`),
and carrying checks the entry Git left before writing
(`package/git-policy/cli/src/merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_carry_apply.rs:199-218`;
`package/git-policy/cli/src/merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_carry_landed.rs:519` and `:553`).
Both edits are in `lines.txt` in every later-command test here.
This is producer source and real invocation.

Two things can still go wrong.

1.  A later command can wait for a held lock even though nothing of the merge is installed,
    and say at the same time that it goes on without waiting.
    With the lock still held and a saved merge that carries work,
    the next wrapped `git status` first prints the saved merge's line,
    "nothing of it is in the checkout yet,
    so this command goes on without waiting for it",
    and then waits for that same lock until the test kills it
    (real invocation,
    `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:897-966`;
    the saved line is `package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_recovery_notice.rs:186-196`,
    printed from `package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery.rs:306-312`).
    The wait comes from the record with no side ref:
    its restore runs with the finishing lock wait
    (`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_carry.rs:220-229`),
    which waits through
    `package/git-policy/cli/src/merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_carry_writes.rs:226-235`
    and the one-minute `MERGE_LOCK_CEILING`
    (`package/git-policy/cli/src/waiting_your_turn_to_change_git_files/looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go/index_holder_wait.rs:236-258` and `:271-276`;
    the ceiling is at
    `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs:437`,
    derived at
    `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs:207-209`).
    A saved merge with nothing to carry returns at once with the lock still held,
    drops the record with no side ref and keeps the saved record
    (real invocation,
    `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:985-1048`).
    The code's own comment says "A merge with nothing of itself in the checkout
    did not wait at all" (`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery.rs:290-292`).
    This is producer source and real invocation.

2.  The notices tell a person things that did not happen.
    The completed ending says a command ended and the merge's files were already in the checkout
    (`package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_recovery_notice.rs:223-228`),
    and the moved-branch ending says the merge's files were put back and the checkout matches the branch
    (`package/git-policy/cli/src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_recovery_notice.rs:229-232`),
    while the test shows no file was in the checkout and the restored edit leaves the checkout not matching the branch
    (real invocation,
    `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:593-600` and `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:763-771`).
    The carry line is also printed once per record for one merge
    (real invocation,
    `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs:571-579`).
    This is producer source and real invocation.

What was not measured:
two wrapped commands settling the same two records at the same moment,
a saved merge whose carried work conflicts with the merge's own lines,
and a pushed saved merge when another program holds `index.lock` during the next command.

## The smallest repair

When `save_for_a_later_finish` has written the record naming the side ref,
remove the first record and its sibling reading before returning,
so one merge leaves one record and the surviving record already names the side ref and the capture.
Write and sync the second record before removing the first,
so a kill between the two steps leaves the two-record state recovery already handles.
Then give the completed and moved-branch notices the state the settle read:
a merge saved behind a lock was not begun by a dead command and its files were not in the checkout,
and the checkout does not match the branch while the person's own bytes stand restored.
Do not make this repair in this task.
