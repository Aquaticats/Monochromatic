# The leavings look skips a staging file a writer fills, and a control shows it without eight commands

Unapproved and non-final;
the owner declares completion.
This page is the second half of
`git-policy-cli-the-leavings-folders-temporary-name-is-read-as-a-record-by-a-command-that-runs-while-another-writes.md`,
which keeps apart what a whole run's log showed from what was read from source.
What that page measured stands unchanged.
This one adds a control that shows the reading deterministically,
without eight commands and without a clock,
and the mend that control now holds.
Written 2026-12-08T21:03:07-05:00 by the round
`git-policy-cli-a-look-at-the-leavings-folder-takes-no-file-another-command-is-still-writing-for-a-record`.

## The control

`worktree::worktree_removal_leaving_that_outlives_its_record::tests::the_look_leaves_the_staging_file_of_a_record_where_it_stands`
sits in `package/git-policy/cli/src/worktree/worktree_removal_leaving_that_outlives_its_record_tests.rs`,
and its fixture is these two files:

- one leaving record,
  written by `record_a_leaving`,
  whose `owner` is the control's own command,
  which is running,
  so the look leaves that record alone;
- beside it,
  one staging file of that very record,
  made by `staging_beside`,
  the writer's own function,
  and held empty exactly as the writer holds it between making it and writing the record's bytes.

No name of that shape is typed into the control,
and no second command runs.
The control asserts four things and then finishes the writer's work:

1. `leaving_records` names one record,
   and that record is the one the fixture wrote;
2. after the look,
   the staging file stands where it stood,
   byte for byte;
3. the look answered nothing and queued nothing;
4. the writer writes the record's bytes for the count `MAX_TRIES`,
   publishes them over the record with the writer's own `staged.persist`,
   and the record reads that count back.

## Which of the five source lines that page reads from source this control exercises

The five are that page's section "What the source says".
Each is cited there as it stood on that page's tree,
and each stood at the same place on `main` of this round,
`397367e673`.

- `leaving_records` (`src/worktree/worktree_removal_leaving_that_outlives_its_record.rs:306`)
  is what assertion 1 exercises.
  It took every name of the folder for a record's id,
  and the red prints the two names it listed.
- `queue_one_leaving` and its unreadable branch,
  at `src/worktree/worktree_removal_leavings_a_command_queues_again.rs:237`,
  whose branch stands at lines 260 to 269,
  is exercised by the same look:
  with the staging file listed as a record,
  `read_the_leaving` of a staging file with no bytes fails,
  and that branch is what answers.
  The first red log of this round shows its effect:
  the staging file was gone when the look returned.
- `forget_the_leaving` is what removed it,
  at `src/worktree/worktree_removal_leaving_that_outlives_its_record.rs:270`,
  and assertion 2 is the line that names the removal when it happens.
- `write_the_leaving` (`:169`) through `replace_private_file_unsynced`,
  at `src/foundation/private_storage_replacing_a_record.rs:98-113`,
  whose publication is line 112,
  is exercised by the fixture and by assertion 4:
  the staging file is made by `staging_beside`,
  at `src/foundation/private_storage.rs:157`,
  with the suffix at line 176,
  and published by the writer's own `persist`,
  and the count the writer wrote is read back from the record.
- `note_the_attempt` (`:481`) is the one of the five this control does not exercise.
  Its channel is a change this round makes without a control:
  a failed write of a record is now said at the warning channel instead of the debug channel.

## What it printed red, and on which tree

On `d15555d2f2`,
where the control lists the folder before its look,
the control failed at its first assertion,
and its own message says:

```text
assertion `left == right` failed: the folder holds one record and a staging file of it, so the look lists one
  left: 2
 right: 1
```

The two names its message printed were these:
the record's own `subvolume-delete-000000000000000000000000000000000000002a-4105268a51c5afb5`,
and the staging name `.subvolume-delete-000000000000000000000000000000000000002a-4105268a51c5afb5.fKr0rW.partial`,
which is one name the writer `staging_beside` makes.

The same control on `9b0849a457`,
before its listing came first in the test,
was red one step later,
after the look had run:

```text
the staging file is still there: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

That absence is the look removing the file the staging name spells,
which is the reading that page's section "What is left open" says the next red would show in a run.
Both reds are failed assertions,
never a build that did not compile.
The summary line of the whole run is
`Summary [   0.049s] 10 tests run: 9 passed, 1 failed, 12629 skipped` on `9b0849a457`
and `Summary [   0.044s] 10 tests run: 9 passed, 1 failed, 12629 skipped` on `d15555d2f2`,
with that one failure named as the control above.

## The mend this control holds, in five lines

1. `src/foundation/private_storage.rs` states the parts of a staging name once
   (`STAGING_LEADING_DOT`,
   `STAGING_RANDOM_SEPARATOR`,
   `STAGING_SUFFIX` and `staging_prefix`),
   and `staging_beside` makes its name from them.
2. Beside them,
   `is_a_staging_name` answers whether a name is the staging name of some record,
   from those same parts,
   so the maker and the reader cannot drift apart.
3. `leaving_records` skips every name `is_a_staging_name` accepts.
4. `forget_the_leaving` removes nothing whose name is a staging name.
5. `note_the_attempt` says a failed write of a record at the warning channel,
   with the record's path and the error.

The random text between the separator and the suffix belongs to `tempfile`,
so `is_a_staging_name` asks that it is not empty,
rather than typing its width or its alphabet.
The limit that leaves,
a name made with no random text at all,
is written beside the function,
and `staging_beside` is the only maker of a staging name in this crate.

## The control that keeps a broken record answered and forgotten

`worktree::worktree_removal_leaving_that_outlives_its_record::tests::a_published_record_that_is_no_json_is_still_answered_and_still_forgotten`
publishes,
through `replace_private_file`,
a record whose bytes are no leaving.
It asserts that the look answers it once with the sentence it answers today,
and forgets it.
With the mend's `forget_the_leaving` call in that branch taken out for one run,
that control failed by name:
`a record that cannot be read is still forgotten`.
So the mend hides no broken record.

## What this page does not say

- It changes no sentence of what that page measured.
  How often a look meets another command's staging file is still unmeasured.
- It says nothing about the same shape in the other folders of this crate.
  Those are named,
  with their file and line,
  in the round's report,
  and each is left for a session of its own.

The four other looks the report above left for another session were traced and mended on 2026-12-09,
and `git-policy-cli-a-look-at-a-folder-a-record-is-staged-into-takes-no-staging-file-2026-12-09.md`
holds their folders,
the second shape of a staging name,
and their controls.
