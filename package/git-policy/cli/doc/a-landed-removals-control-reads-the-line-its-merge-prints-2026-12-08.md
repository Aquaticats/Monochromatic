# A landed removal's control reads the line its merge prints

UNAPPROVED AND NON-FINAL.
This page records what a whole run of 2026-12-08 met,
the change that reads it,
and what the change does not show.
The owner declares completion.

## What failed, and what the merge had printed

The control `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`
failed whole run 2 of 2026-12-08 of the executable's target,
and that run kept its whole output.
The control lives in `src/native/binary/binary_worktree_removal_held_commit_tests.rs`.
The sentence it failed with said:

```text
the hand-over the merge made did not finish within 60s: no record of a removal was ever written; the worktree .../linked
is still there, its registration still stands, and the queue says no record of a removal was ever written
(pending=[] claimed=[] recovering=[] done=[] failed=[]); what this repository recorded about keeping it is []
```

The merge's own words were these,
kept in the same control's failure:

```text
monochromatic-git-policy-cli: left the worktree .../linked in place, though its branch refs/heads/feature is now on main:
process 1438965 (sshd) belongs to this account, and hides its working folder, so the kernel refuses this account every
answer that would say where it stands ... so it may be working in it. ... End that program and run the command again ...
```

So the merge had decided that the worktree stays,
deliberately,
and in its own words:
a process this account cannot see into might be working in it.
In a whole run the table of processes is shared,
and `sshd` was another control's child,
started after this control's worktree was made.
The rule in `src/native/worktree/worktree_process_inside.rs` keeps the worktree for such a process,
and a kept worktree hands no removal over,
so the queue's five folders were empty because nothing was ever going to fill them.

The control's trace then said what it had looked for and not found:

```text
[handed-over-removal] what the sweep said it did: (no line about a worktree)
```

That search read three phrases:
`handed the removal of the worktree`,
`removed the worktree`,
and `kept the worktree`.
The last of those is a phrase the converter of a sweep into lines never prints.
That converter is `landed_sweep_lines` in `src/native/worktree/worktree_landed_sweep_notice.rs`.
The three families it writes about a worktree are these three:
`handed the removal of the worktree`,
`removed the worktree`,
and `left the worktree`.
Only the last one covers a removal that refused,
a worktree the wrapper cannot prove it made,
and one the sweep kept.

## Why this control is right to pass in that state

`git worktree remove` is Git's own read of every tracked file,
so a merge records that removal for the commit service and returns.
A landed worktree a process may be working in is not handed over at all,
and keeping it is the product's decision:
an ignored file written there keeps it,
a program really working there keeps it,
a commit a reference lock holds keeps it,
and a process the kernel hides from this account keeps it too,
with the reason in the line the merge prints.
No whole run can promise that no other control's child stands in a shared process table,
so the control's subject is the removal the merge hands over,
and no fixture can make a whole run's other processes go away.

## The change

Three things now read the line the merge printed:

- the family the trace and the control read is `left the worktree`,
  and it is read only from a line carrying this program's prefix,
  because a control's own stand-in sentence may hold those words without being a sweep's line;
- a wait that begins at that line fails at its first reading,
  with the merge's sentence and the reason on it,
  instead of spending its bound on a queue nothing will fill;
- the trace's last line names what the sweep said it did,
  and the failure sentence carries that line,
  where it printed `(no line about a worktree)` for a merge that had said a great deal.

The control accepts the merge's decision that a process this account cannot see into may be working in the worktree,
and any other reason a sweep keeps a landed worktree is still its failure.
Its kept reference is asserted in both arms,
with the branch,
and the commit after `git gc --prune=now`,
the worktree's own end with its registration is asserted in the handed-over one,
and the failure's sentence keeps the queue's five folders and the repository's kept-worktree notices.

## The control of this state

The control `worktree_removal_held_commit::a_merge_that_kept_the_landed_worktree_is_named_by_the_line_it_printed`
stages the state with the producer the merge's own line is built by,
which is `landed_sweep_lines` over a sweep that kept one worktree.
It requires the wait to fail with `the merge decided the worktree stays`,
it requires the merge's line in the failure,
it requires the trace line naming what the sweep said,
it keeps the queue and the notices in the sentence,
and it leaves the kept worktree standing.
It was red by its own first assertion against the wait `main` had,
which answered `no record of a removal was ever written` and never named the merge's decision,
and it is green with this change.

## What this page does not show

- That every whole run meets the phrase the wait used to search for:
  the state needs a process that hides its working folder and starts while a worktree is being removed,
  which the whole run of 2026-12-08 met and the two whole runs of this round on a rented machine did not.
- Which reason a sweep keeps a landed worktree with is reachable in every state of the product:
  an ignored file has a control of its own,
  a process working there has one,
  a lock has one,
  and a removal Git refused has one,
  and this page reads only the one a whole run met.
- A merge whose own branch cannot be read:
  such a merge answers `no landed worktree was looked at after this merge` from
  `src/native/worktree/worktree_landed_after_a_merge.rs`,
  no whole run has met that state,
  and it therefore has one sentence here and no control.
