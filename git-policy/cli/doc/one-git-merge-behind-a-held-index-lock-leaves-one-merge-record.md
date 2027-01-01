# One `git merge` behind a held `index.lock` leaves one merge record

Unapproved and non-final.
What holds is checked by the built executable's own tests,
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_saved_behind_index_lock_records_tests.rs`,
run with
`pants --no-pantsd run //package/git-policy/cli:native.test.binary.host -- merge_saved_behind_index_lock_records`.
The contract is `package/git-policy/cli/SPEC.md`'s:
a merge that meets a live foreign `index.lock` saves its result on a side ref,
exits `0`,
and a later command finishes the checkout.

## What holds

- The merge writes a record before it looks at `index.lock`,
  then the saved record,
  which names the side ref,
  and then removes the first
  (`merge_isolation_apply_save.rs`).
  One merge leaves one record,
  and a kill at any instruction leaves at least one that a later command finishes.
- Recovery that meets both records of one merge removes the one with no side ref
  and settles the saved one
  (`merge_isolation_recovery_records_saved_twice.rs`).
- With the lock still held,
  the next command says where the merge is saved and goes on without waiting.
  A branch that moved after the save is reported at once too:
  putting back asks for no lock where every path already holds the person's file and index entry
  (`merge_isolation_carry_apply_clear_and_restore_what_is_already_in_place.rs`).
- The line of a finished saved merge says what was installed and whether the person's edits are on top of it.
  The line about carried edits is printed once.
  An edit of the merge's own line is kept beside the merge's side between conflict markers.
- A command that settles the records of dead merges holds the worktree's install mark,
  so of two commands started at once one finishes the merge
  and the other goes on without it
  (`merge_isolation_recovery_records.rs`).

## Not covered

- A command that does not get the install mark says nothing and goes on,
  as beside an installing merge:
  a `git commit` in that instant commits on the branch as it stands.
  No test runs that case.
  It goes on the same way while the holder waits on a held `index.lock` with part of a merge installed,
  where a command on its own would be stopped.
- A `git merge` that meets the mark of a settling command waits for it with the words of a merge installing its result.
- A person who undoes,
  after the save,
  the edit the merge captured,
  so that the path holds the branch's content again,
  can have it written back when the branch also moved and the merge is abandoned:
  putting back treats the branch's content as what a clear left.
  This is read from `merge_isolation_carry_apply_clear_and_restore.rs` and was not run.

## What an earlier release did

A save left the first record standing,
so one merge had two records.
Each was settled on its own:
the line about carried edits was printed twice,
a command waited up to `MERGE_LOCK_CEILING` for a held lock to put back what had never left,
after saying it went on without waiting,
and the notices said that a command had ended with the merge's files already in the checkout,
or that files had been put back and the checkout matched the branch,
where nothing of the merge had been written.
No work was lost and no branch moved backwards in the runs that measured it
(2026-12-24,
this page's history).
Two commands started at once could also each settle the same record.
