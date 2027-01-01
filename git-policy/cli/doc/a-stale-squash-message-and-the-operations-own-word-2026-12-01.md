# A stale `SQUASH_MSG`, and the word of the operation that owns the prepared message

Unapproved and non-final:
the owner declares completion.
Written by the round for issue 6811 on 2026-12-01,
on a `c3-16-flex` machine it made for the crate's check,
clippy and tests.

## Why this record exists

Issue 6811 says a cherry-pick or a revert with conflicts gains the word-level pass's lines in its own
`MERGE_MSG` when an old `SQUASH_MSG` stands in the Git directory,
though README and `SPEC.md` promise that a pick's message keeps the picked commit's.
The read reasoned it from two source lines and ran nothing.
This page holds what a real Git 2.56.1 was measured to do,
because the mend turned on a fact the read did not have:
a pick told `--no-commit` leaves no state file of its own,
so no file can say which operation is waiting.

Every statement below is a real invocation in a throwaway repository whose `HOME` and `XDG_RUNTIME_DIR` are its own
and whose `DBUS_SESSION_BUS_ADDRESS` is unset,
under this round's scratch folder and deleted with it.
The round's own report names the kept logs of those runs.

## What a squash leaves, and what removes it

A clean `git merge --squash topic` writes `SQUASH_MSG` and no `MERGE_HEAD`;
the commit that concludes it removes `SQUASH_MSG`.
A `git merge --squash` that stops on a conflict writes `MERGE_MSG` beside `SQUASH_MSG` and still no merge head,
and `git merge --abort` refuses that state with exit `128` and removes nothing.

The state a person makes by dropping a squash is real and easy to reach:

- `git restore --staged --worktree .` leaves `SQUASH_MSG` standing with the index clean;
- `git read-tree --reset -u HEAD` does the same;
- a `pre-commit` hook that refuses leaves it standing with the index still staged;
- `git switch -f`,
  `git checkout -f`,
  `git stash`,
  a bare `git reset` and `git reset --hard` each remove it.

## What Git does with that file at a commit

Git reads `SQUASH_MSG` before `MERGE_MSG`,
at every commit that concludes an operation,
not only at a merge's.
Measured:
after a squash the person unstaged,
a `git cherry-pick` that stopped on a conflict,
the conflicted file staged as resolved,
and one line appended to `MERGE_MSG`,
the concluding `git commit --no-edit` wrote a message whose subject was the stale squash's
(`Squashed commit of the following:`) and which then held `MERGE_MSG` and the appended line.

So the file's text is Git's own reading and not the wrapper's to correct:
this round changed no byte of the person's Git directory,
and `README.md` and `SPEC.md` now say that the stale text stands before the message a pick carries.

## What state each stopped operation leaves

Measured with the same Git,
one throwaway repository per arm:

- a plain conflicted `git cherry-pick` leaves `MERGE_MSG` and `CHERRY_PICK_HEAD`,
  with an empty `sequencer/`;
- a `git cherry-pick --no-commit` that stops leaves `MERGE_MSG` and nothing else at all;
- a `git rebase --rebase-merges` whose merge step stops leaves `MERGE_MSG`,
  `MERGE_HEAD` and `rebase-merge`;
- a squashed merge leaves `SQUASH_MSG` and no `MERGE_HEAD`.

The third line is why the mend reads the command's word as well as the state:
a file-only question cannot tell a `--no-commit` pick from a squash,
and a merge head alone cannot tell a rebase's merge step from a merge.
The word settles the first,
and this round answered the second by keeping `MERGE_HEAD` for a merge or a pull alone,
which leaves the rebase's own merge step still gaining a merge's lines;
that state is named in the round's report as open.

## What the mend is

`a_merge_is_waiting` in `src/native/merge/merge_second_pass_message.rs` takes the command's word and answers
for `merge` and `pull` alone;
for those it answers yes on `MERGE_HEAD`,
no on a rebase's state,
and otherwise whether `SQUASH_MSG` stands.
The controls are `merge_second_pass_message_tests.rs`'s row table and its two end-to-end controls,
and `merge_second_pass_worktree_a_named_repository_tests.rs`'s pick beside a squash a real run left.

## What this page does not say

- Nothing of the `--rebase-merges` state is mended,
  and no control covers what a rebase's message would hold there after a pass that settled parts.
- No whole-library run and no container gate was made for this round;
  it ran `merge::merge_second_pass` and `source_guard` on the machine,
  346 controls,
  all passing.
