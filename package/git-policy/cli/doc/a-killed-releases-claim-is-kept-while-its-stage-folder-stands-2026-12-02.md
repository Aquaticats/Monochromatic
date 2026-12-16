# A claim's release keeps it while its stage folder stands

Unapproved and non-final:
the coordinator declares completion.
This is the record of one fix round on issue 6296,
which was seen against the released `0.6.1-alpha.16`.

## What the code did

A stage's claim is settled by `StageClaim::release` and by `StageClaim::release_unsynced`
(`src/native/worktree_copying/worktree_copy_stage_claim_held_by_a_command.rs`).
Both removed,
in this order,
the record of the object the stage's creation made (`<id>.made`),
the record of the process that made the stage (`<id>.maker`),
the destination record (`<id>.add`),
the completion marker (`<id>.done`) and then the claim (`<id>.stage`).

A stage folder can stand at that moment:
`settle_displaced` (`src/native/worktree/worktree_snapshot_place.rs`)
moves every entry of the directory Git made into the new worktree,
leaves one it cannot move with a note,
and then cannot remove the directory.
The add settles its claim after that (`worktree_copy_creation_settlement.rs`),
through `settle_unsynced` when a subvolume was swapped into place.

So a kill between two of those removals left a dead claim with no `.made` record and no `.add` record,
beside a folder that stood.
The next command's reaping decides a stage's kind by the `.add` record alone
(`worktree_copy_stage_claim_reaping_of_a_claim.rs`,
`of_an_add`),
took the copy's-stage arm,
and removed the folder after `assert_private_path` alone,
which asks the path's kind,
mode,
owner and canonical path and never what the folder holds.
A file a person had put in that folder went with it,
the command ended 0,
and the one line it printed spoke of a copy.

## What the code does now

Both releases ask one predicate first:

- `the_stage_folder_is_left_to_this_claim` answers "the folder may stand" when the claim's container still
  stands and no pending journal in the claim's own journal root names it,
  and then the release removes nothing;
- the journal root is read from the claim's own path and checked against `journal_root`,
  and a journal root that cannot be read counts as naming the folder,
  so an answer that did not come is never an answer of absence;
- the folder is asked before the journals,
  because "gone" is the ordinary answer at the end of an add.

A pending journal is the exception because from the moment a copy exists its journal settles the folder,
which is what the copy's own rung relies on when it releases the claim beside a stage it is still filling
(`worktree_copy_synchronize.rs`).
Once the folder is gone,
or a journal names it,
the five removals run in the order they always ran in.

No notice is added:
the release is silent,
and a folder it leaves is named by the next command's reaping,
which still has the `.made` and `.add` records it reads.

## What holds it

Four controls in `worktree_copying/worktree_copy_stage_reaping_of_a_filled_stage_tests.rs`,
committed at `fe61e7f3eb` before the change:

- `a_release_of_a_claim_whose_stage_folder_stands_keeps_its_records_and_the_persons_file`,
  which plants a claim,
  its `.add` record,
  a `.made` record,
  a private folder and a person's file born after that record,
  calls `release_unsynced`,
  and asserts the claim and both records stand and that the next command keeps the folder and names the file;
- `a_durable_release_of_a_claim_whose_stage_folder_stands_keeps_its_records_and_the_persons_file`,
  the same through `release`;
- `a_release_of_a_claim_whose_stage_folder_is_gone_removes_its_records`,
  the ordinary add,
  whose rung moved the folder away;
- `a_release_of_a_claim_a_journal_names_removes_its_records_while_the_folder_stands`,
  the copy's own rung's hand-over.

At `fe61e7f3eb` the first two failed at their first assertion,
`the claim stands while its folder does`,
and the other two passed.
With the change all four pass,
and so do the 951 tests of `worktree_copy`,
`worktree::worktree_ladder` and `source_guard`.

Both halves of the guard were shown failing without their code:
with the two calls taken out the first two controls fail again,
and with the journal question answered "yes" always the fourth fails.

## What is left

A copy's stage whose records are gone is still removed after `assert_private_path` alone.
Two states keep reaching that arm:

- a state a release already in the field left on disk,
  which an upgrade does not rewrite;
- one a power cut leaves when it takes an unflushed record,
  which `SPEC.md` accepts and hands to "the recovery's copy-stage rules".

The fix that closes it soundly is the unmerged branch the issue names
(`fix/git-policy-cli-snapshot-of-a-person-is-never-proved-to-be-the-wrappers-own`):
a record of what a copy intended to write,
kept beside its payload,
so a folder is removed only when nothing in it can be a person's.
This round did not take it:
it is a new durable record with its writer,
its reader,
a cache and its own controls,
and it rewrites the passage of `SPEC.md` that decides those rules.
Issue 6296 is not closed by this round for that reason.

## What the issue's sentences say now

- The state it names is no longer one this release's release can leave:
  a kill at any instruction of a release leaves the folder's proofs.
- The state itself is still constructible,
  and a command that meets one an earlier release left still removes it.
- What is established by the issue's run,
  the released binary's behaviour on that state,
  stays history.

## What was not verified

- The whole sequence from a real `git worktree add` and a kill inside its release:
  the issue says it was never run,
  and this round's controls call the release itself.
- The release's cost on an add's path here:
  the branch measured its own version of the check at 56 us at the median,
  and this version asks the folder first,
  so an ordinary add reads no journal at all.
