# What this folder holds: the evidence of the plan that rebuilds the commit service in rounds

Unapproved and non-final:
the owner declares completion.
This index was written by the docs run of 2026-12-04T00:39:31-05:00.

It belongs to the page
`doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md`,
which lays out,
as rounds,
the rebuild of the twelve states of issue 6386 on `main`.
That page is an unapproved proposal;
these are the files its rounds rest on,
and they are other agents' readings and the session's working files,
not requirements.

## What is here

- `survey-of-issue-6386-table.md` and `survey-of-issue-6386-report.md`:
  what the unmerged commit-service branch does that `main` does not,
  twenty-four states with the branch's tests and `main`'s code for each.
  The page's "Which survey rows still hold at this base" restates every row.
- `plan-of-the-commit-service-rebuild-issue-6386-report.md`:
  the report of the round that wrote the plan,
  saying what it read and what it could not.
- `gate-read-of-the-plan-for-the-commit-service-rebuild-issue-6386-2026-12-02.txt`:
  the second pass over that plan by a Claude Sonnet reader,
  the same vendor as the coordinating session and so not an independent review.
  The page's own corrections answer its findings.
- `which-rounds-of-the-commit-service-rebuild-can-run-side-by-side-table-2026-12-03.md`
  and `which-rounds-of-the-commit-service-rebuild-can-run-side-by-side-report-2026-12-03.md`:
  the waits between the rounds that had not started,
  and the reading each wait rests on.
- `briefs-written-for-the-rounds-of-the-commit-service-rebuild-issue-6386-report-2026-12-03.md`:
  the report of the round that turned the plan into fifteen briefs.
  The briefs themselves are not here:
  each became the prompt of a round,
  and what those rounds did is in their merges.

## What was replaced for publication, and why

One path under the home folder and outside the repository,
naming another round's prompt file,
was replaced by plain words for what it was.
No finding was changed.

The folder holds no host name,
no machine id and no boot id,
no address,
no provider's identifier,
no project or account,
no key,
and no label of a rented machine.
`mise run //package/mvm/cli:scan:branch` was not run:
it asks a provider's backend for the machines that are alive when no listing is handed to it,
and this run may call no provider's API.
So the one class a listing alone can answer rests here on a reading and not on that command.
