# The leavings folder's temporary name is read as a record by a command that runs while another writes

Unapproved and non-final;
the owner declares completion.
Measured on 2026-12-08 by the round
`git-policy-cli-eight-controls-that-were-red-only-in-whole-runs-say-in-their-own-failure-what-explains-it`,
on the tree `7cc77112c0`,
on a rented `c3-16-flex` machine,
in one whole run of the library's target.
Every name below is one that run's own log holds,
and every path in it is one of the run's own fixture:
no path of a machine,
no address and no identifier of a machine is written here.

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
and that message is what shows the cause:

```text
the count of attempts is the one the budget allows (3), and the record of the leaving holds: owner=1:ended
tries=2
{"v":1,"tries":0,"repository":"<the fixture's own folder>/leaving-eight-at-once",...}
; the answers were: ... the third command to answer was command 3, whose answer was queued=false, said=["monochromatic-
git-policy-cli: the record of a worktree removal's renamed subvolume "<the fixture's own folder>/common/monochromatic-git-
policy-cli/leavings/.subvolume-delete-<masked>.<masked>.partial" cannot be used (the record is not JSON: EOF while parsing
a value at line 1 column 0), so whatever stands where it named it was left exactly as it is; `btrfs subvolume delete <that
directory>` removes it by hand."]; ... the fifth command to answer was command 0, whose answer was queued=true, said=[]
```

## The cause

The leaving's count and the item's own count disagree:
the short line says `tries=2`,
the item says `"tries":0`,
and the command that queued the delete is the one whose count did not move.

The third command to answer listed the leavings folder
while another command was writing a record,
found the writer's temporary name,
which is the record's own name with a temporary tail on it,
could not read it as a record,
and removed it,
because an unusable record is forgotten
(`forget_the_leaving`,
`worktree_removal_leavings_a_command_queues_again.rs`).

The writer was the command that had just queued the delete:
`queue_the_delete_again` calls `note_the_attempt`,
which rewrites the leaving through `replace_private_file_unsynced`,
and that replacement writes a temporary file and renames it over the record.
With the temporary file deleted under it the rename has nothing to move,
and `note_the_attempt` reports its own failure only at `debug`,
so the queueing stands and the count does not.

So the folder's temporary names are read as records by any command that lists the folder while another writes,
and the look deletes the writer's file.
Every command of a repository runs that look.

## What is left open

- The fix belongs to the program and not to the control:
  the look should pass over a name that is one of the writer's temporary names,
  and `forget_the_leaving` should remove only a name it read as a record.
  Which of those two is the smaller mend,
  and whether the temporary name should carry its record's name at all,
  is a design question this round does not decide.
- The race is rare:
  the control failed once in a whole run of 12,573 tests on that tree,
  and passed in the whole runs on `2fd828a0df` and on `06db751bf3` of the same day.
  No count of how often it happens was measured,
  and this round ran no loop of it.
- Nothing here says how often another command of a real repository meets a writer's temporary name:
  the state is the same,
  and only the count of commands alive at once changes it.
