# The leavings folder's temporary name is read as a record by a command that runs while another writes

Unapproved and non-final;
the owner declares completion.
The measurement is one whole run of the library's target on the tree `7cc77112c0`,
on a rented `c3-16-flex` machine,
by the round
`git-policy-cli-eight-controls-that-were-red-only-in-whole-runs-say-in-their-own-failure-what-explains-it`.
Every name below is one that run's own log holds,
and every path in it is one of the run's own fixture:
no path of a machine,
no address and no identifier of a machine is written here.
What the log does not show is marked **read from source**,
with the file and the line it was read at.

## What was measured

`worktree::worktree_removal_leavings_a_command_queues_again::tests::eight_commands_at_once_with_one_attempt_left_queue_the_delete_once`
started eight commands of one repository at once,
with one attempt left of the three a leaving record may cost,
and the record ended one short:
`tries=2` where the control wanted 3,
with exactly one command saying it queued the delete.
That is the red the survey of 2026-12-08 could not explain
(its report's section "What I could not explain",
the item on this control).

The control's failure now prints the record's whole text
and every command's answer in the order the commands answered,
and that message is what shows the cause.

## What the log shows, as measured

Three things,
and the log shows nothing more of the chain:

- the leaving record's short line says `tries=2`,
while the work item the same record carries says `"tries":0`:
the count the control reads and the count of the item that was queued are two different numbers;
- the third command to answer,
which queued nothing,
said that a record at a path ending `.../leavings/.subvolume-delete-...-01967e546a845163.TvqC7o.partial`
`cannot be used (the record is not JSON: EOF while parsing a value at line 1 column 0)`;
- the fifth command to answer (command 0) is the one whose answer was `queued=true`,
and its queueing is the one the count did not move for.

The log does **not** show the staging file being removed,
the record's write failing,
or any line of the `debug` channel.
Those three are the next section.

## What the source says, read from source and not measured

Each line is a place in this crate's source,
read at the tree this page was measured on,
and no run printed it:

- `leaving_records`
(`src/worktree/worktree_removal_leaving_that_outlives_its_record.rs:306`)
lists every name the leavings folder holds and takes each name as a record's id,
so a staging file another command is writing there is listed as a record of its own.
- `queue_one_leaving`
(`src/worktree/worktree_removal_leavings_a_command_queues_again.rs:258-267`)
answers a record it cannot read with the sentence the third command printed,
and then calls `forget_the_leaving`.
- `forget_the_leaving` (`src/worktree/worktree_removal_leaving_that_outlives_its_record.rs:270`)
removes the file whose name the id spells,
which for that answer is the staging file's own name.
- A record is written through `write_the_leaving` (`src/worktree/worktree_removal_leaving_that_outlives_its_record.rs:169-190`),
which calls `replace_private_file_unsynced`
(`src/foundation/private_storage_replacing_a_record.rs:98-113`),
which stages the bytes into `.<name>.<random>.partial`
(`src/foundation/private_storage.rs:176`)
and then publishes that staged file over the record with `staged.persist(path)` on line 112.
- `note_the_attempt`
(`src/worktree/worktree_removal_leaving_that_outlives_its_record.rs:481`)
keeps a `write_the_leaving` that failed at the `debug` channel,
so a failed publication leaves the queueing standing and says nothing a run keeps.

Read together,
those five say what the measurement above is a picture of:
a look that lists the folder while another command stages a record takes the staging file for a record,
cannot read it,
forgets it (which removes that file),
and the writing command's publication then finds nothing to publish and says so only at `debug`.
That reading rests on the source and on no run of this round,
and the next red is what will show it in a run:
its own message already carries the record's two counts and every command's answer,
and a `debug` line kept beside it would carry the failed write.

## What is left open

- The fix belongs to the program and not to the control:
the look should pass over a name that is a staging file,
and `forget_the_leaving` should remove only a name it read as a record.
Which of those two is the smaller mend,
and whether a staging file should stay beside the record it publishes,
is a design question this round does not decide.
- The race is rare:
the control failed once in a whole run of 12,573 tests on that tree,
and passed in the whole runs on `2fd828a0df` and on `06db751bf3` of the same day.
No count of how often it happens was measured,
and this round ran no loop of it.
- Nothing here says how often another command of a real repository meets a staging file:
the state is the same,
and only the count of commands alive at once changes it.

The deterministic control that shows this reading,
and the mend it holds,
are on `git-policy-cli-the-leavings-look-skips-a-staging-file-a-writer-fills-2026-12-08.md`.
