# A landed removal's control reads the line its merge prints

UNAPPROVED AND NON-FINAL.
This page records what a whole run of 2026-12-08 met,
the change that reads it,
and what the change does not show.
The owner declares completion.

The `src/native/...` paths this page quotes are the ones that stood when it measured them:
every file of `package/git-policy/cli/src/native/<folder>/...` stands at
`package/git-policy/cli/src/<folder>/...` since `9741d0e94d` (2026-12-08T06:06:18-05:00),
whose merge took the level out of the crate's sources.

## What failed, and what the merge had printed

The control `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`
failed whole run 2 of 2026-12-08 of the executable's target,
and that run kept its whole output.
The control then lived in `src/native/binary/binary_worktree_removal_held_commit_tests.rs`
and lives in `src/binary/binary_worktree_removal_held_commit_tests.rs` now.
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
The rule in `src/native/worktree/worktree_process_inside.rs` keeps a landed worktree for a process of this account
whose working folder the kernel hides and whose start is not older than the worktree's own,
and a kept worktree hands no removal over,
so the queue's five folders were empty because nothing was ever going to fill them.

**The log names that process and never whose it is.**
It records a process id and the kernel's name for the program,
and the words this account cannot read its folder;
it does not say what started it.
The control's own process was 1438496 and its services were 1439038 and 1439051,
so the process started inside the control's own 0.66 s.
Two candidates are named here and neither is measured:
another control of the same run,
since the four `binary_ssh_terminal_tests.rs` controls start a real `sshd` and finished 245 completions earlier;
or the rented-machine driver,
whose log follower asks the machine for a page every two seconds.
That interval is `FOLLOW_INTERVAL_MS` in `bin/native-rented-machine-log-follow.ts`,
and such an ask would put a fresh login of this account in every whole run on a rented machine.
That each such ask is a new login is not verified.
The control now records the process when it meets this state:
`ps --pid <pid> --format ppid=,lstart=,args=` is read straight after the merge
and printed with the trace.
The staged control below asserts that record is the child's own command line.

**That was the line of that day.**
Since 2026-12-09 the line names every such process.
A worktree kept for processes of this account whose folders the kernel hides
is named in a line that carries each of them,
with its number and the kernel's name for its program,
and the sentences they share are said once.
What the kernel refused is one of them,
and what the age of the worktree decides is the other
(the controls `a_kept_line_names_every_process_that_keeps_the_worktree` and
`a_reason_names_both_processes_that_hide_their_folders` hold that line and that reason whole,
for two processes and for five).
A person has to end all of them before the worktree may go,
and a line that named one made them run the removal command once for each.
The control stages that state itself.
It starts two children that hide their working folders,
requires the merge's line to name both of them by number,
and reads each of those numbers back through `ps` as that child's own process.
It asserts nothing about which process comes first,
and nothing about a process it did not start.
A second control starts a third hidden process before the two,
as a login session of the reds did,
and requires the line to name all three.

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

## Why the control passes in that state: this round's choice, for the owner

`git worktree remove` is Git's own read of every tracked file,
so a merge records that removal for the commit service and returns.
A landed worktree a process may be working in is not handed over at all,
and keeping it is the product's decision:
an ignored file written there keeps it,
a program really working there keeps it,
a commit a reference lock holds keeps it,
and a process the kernel hides from this account keeps it too,
with the reason in the line the merge prints.

**That the control accepts that decision is this round's choice and not a settled requirement.**
A whole run shares one table of processes,
so a control that demanded a removal would be red whenever any process of this account hid its folder while it ran,
for a state nobody in that run caused.
The other way is to fail on that state and to have the owner decide what a hidden process should do to a landed
worktree;
this page puts the choice in front of the owner with that cost.
Whether `sshd` belongs on the short list of programs a removal goes past is the owner's decision as well,
which `SPEC.md` and issue 6321 record,
and this round adds nothing to that list.

## The change

Three things now read the line the merge printed:

- the family the trace and the control read is `left the worktree`,
  and it is read only from a line carrying this program's prefix,
  because a control's own stand-in sentence may hold those words without being a sweep's line;
- a wait that begins at that line fails at its first reading,
  with the merge's sentence and the reason on it,
  instead of spending its bound on a queue nothing will fill.
  Its sentence says the merge decided and that the bound was never spent,
  and it prints the look it took,
  so a reader of a whole run sees the queue beside the decision;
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

## The controls of this state

Four controls hold it.
Each was red by name from an assertion and green by name:

- `a_merge_that_kept_the_worktree_for_a_hidden_process_is_named_by_its_line` stages the real state:
  two children of the test thread each start this same test binary with a variable set,
  which makes each non-dumpable after its start (`PR_SET_DUMPABLE`),
  and both stand alive after the fixture's worktree exists and while the merge runs.
  The control then requires the merge's line,
  the accept arm passing,
  the merge's line naming each of its children by number,
  the `ps` record of each of those numbers naming that child's own command line with its parent,
  the worktree and its registration standing,
  and the kept reference and the commit after maintenance.
- `a_merge_that_kept_the_worktree_names_a_hidden_process_that_started_before_its_children` stages the state
  the reds met,
  made on purpose:
  a third hidden process is started before the two children,
  so the kernel's listing hands the sweep that one first,
  and the control requires the line to name it beside both children.
- `a_merge_that_kept_the_worktree_for_a_lock_is_not_accepted` stages a second keep reason the accept arm refuses:
  the worktree is locked,
  so the sweep names the lock and keeps it,
  and the control requires that the merge printed that reason and that the arm did not take it.
- `a_merge_that_kept_the_landed_worktree_is_named_by_the_line_it_printed` stages the line itself,
  through `landed_sweep_lines` over a sweep that kept one worktree,
  and requires the wait to fail with `the merge decided the worktree stays`,
  to carry that line,
  to carry the trace line naming what the sweep said,
  to keep the queue and the notices in the sentence,
  and to leave the kept worktree standing.
- `a_merge_that_looked_at_no_worktree_is_named_by_the_sweep_line` stages the other family the trace reads:
  a sweep that prints `no landed worktree was looked at after this merge` for its own failure,
  and the control requires the trace to name that line.

## What this page does not show

- That every whole run meets the phrase the wait used to search for:
  the state needs a process of this account whose working folder cannot be read,
  and which started after the worktree was made,
  which the whole run of 2026-12-08 met,
  and which no whole run of this round on a rented machine has met:
  nine whole runs of the executable's target are kept,
  five from the round's first run and four from its resume.
- Whose process 1438965 was.
- Whether a rented machine's driver opens a login for each page its follower asks for.
- Which reason a sweep keeps a landed worktree with is reachable in every state of the product:
  an ignored file has a control of its own,
  a process working there has one,
  a lock has one,
  and a removal Git refused has one,
  and this page reads the lock and the hidden process.
- A merge whose own branch cannot be read:
  `head_of` in `src/native/worktree/worktree_landed_after_a_merge.rs` answers nothing for such a branch,
  and `after_a_merge` then returns as if the merge moved nothing and **prints nothing at all**,
  so that state is silent.
  The sentence `no landed worktree was looked at after this merge` belongs to a sweep that failed,
  which is `landed_sweep_lines` for `sweep.failed` and never to the silent state.
  No whole run has met the silent one;
  this round once wrote the product change that would name it and cut it again,
  so the silence stands and is recorded here as an open question.
