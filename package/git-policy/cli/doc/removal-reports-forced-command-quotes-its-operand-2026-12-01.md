# The removal reports' forced command quotes its operand

Round started 2026-12-01T06:19:07-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final.
Only the owner declares work complete.
Nothing here was reviewed by anyone but this round.

What is open at the time of writing is named in "What is open" at the end.
Every step below is filled in as it is done,
so a run that ends early leaves this record true.

## The subject

`package/git-policy/cli/src/native/worktree/worktree_removal_goes_around_a_foreign_volume_reports.rs`
prints `git worktree remove --force {operand}` at four places,
with the operand the person typed formatted in bare.
A worktree whose name holds a space,
a quote or a line break then pastes as a different command than the sentence promises,
and the pasted command is a forced removal.

The mending rule is the repository's:
"Text crossing syntax boundaries obeys destination grammar:
 encode at final interpolation" (`AGENTS.md` rule `SYB`).

## Step 1: how `f8b4133855` quoted, and which guard lists the places

Not yet written.

## Step 2: the four places mended, and every other bare path or operand found

Not yet written.

## Step 3: the control, red first

Not yet written.

## Step 4: the check, clippy and tests on a rented machine

Not yet written.

## Step 5: `origin/main` merged, the linter, and the rendered Markdown

Not yet written.

## What is open

Everything: the mend, its control and every check are still to come.
