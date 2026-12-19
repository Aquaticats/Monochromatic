# What this folder holds: the evidence of the routing of the open issues of 2026-12-02

Unapproved and non-final:
the owner declares completion.
This index was written by the docs run of 2026-12-04T00:39:31-05:00,
on branch `docs/git-policy-cli-the-kept-survey-tables-gate-reads-and-reports-of-2026-12-02-and-2026-12-03-move-from-scratch-into-the-repositorys-records`,
whose work is moving the session's kept files from scratch into the repository's records.

It belongs to the page `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done.md`,
whose section "The files" lists the batch that page committed on 2026-12-02.
This index lists that batch and the batch beside it,
so a reader who counts the folder against the page is not misled:
the page's list is the record of 2026-12-02 and was not changed.
One file here is the routing of 2026-12-04 and not of that page's day:
`briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04.txt`,
the report of the briefs round that took the open issues no round had taken since that routing,
with a verdict for each piece of work it left,
copied here by the docs run of 2026-12-07.

## The 2026-12-02 batch

The page's own list names it:
the routing tables in their slices,
the ledger of issues left open with their verdicts,
the audit of the closings against the date of each commit they cite,
the six held closings read by hand,
the mechanical checks,
the bodies of the held issues,
and the survey of issue 6373.

## The batch added on 2026-12-04

These stood in the coordinating session's scratch folder,
`kept-survey-tables-2026-12-02`,
which the machine's daily cleaner empties a day after a file's last change
(`AGENTS.md`,
rule `SXD`).
A docs run copied them here on 2026-12-04.
They are other agents' readings and the session's working files,
not requirements,
and each keeps the text its round wrote.

The surveys the routing opened,
with the report each wrote:

- `survey-of-issue-6383-table.md`:
  what the two unmerged discarding-guard branches do that `main` does not.
- `survey-of-issue-6425-table.md` and `survey-of-issue-6425-report.md`:
  the held driver branches of issue 6425 and the `main` defects that still stand.
- `survey-of-issue-6426-table.md` and `survey-of-issue-6426-report.md`:
  what `main` does for each finding of issue 6426.
- `survey-of-issue-6428-table.md` and `survey-of-issue-6428-report.md`:
  what `main` does for each finding of issue 6428.
- `survey-of-issue-6440-table.txt` and `survey-of-issue-6440-report.txt`:
  the held cargo-shadow branch of issue 6440 against `main`.
- `issue-6381-mpm-shadow-table.md` and `issue-6381-mpm-shadow-report.md`:
  which of the decided removal rules `main` applies,
  rule by rule,
  for issue 6381.

The questions the owner was owed,
and the second passes over them:

- `questions-drafted-from-the-routing-of-2026-12-02.md`:
  the questions the owner was owed for the issues the routing found waiting on a decision,
  eighteen issues in one draft.
- `questions-drafted-from-issues-6381-6296-and-6428-2026-12-02.md`
  and `questions-drafted-from-issues-6381-6296-and-6428-report-2026-12-02.md`.
- `questions-drafted-from-issues-6440-6383-and-6427-2026-12-02.md`
  and `questions-drafted-from-issues-6440-6383-and-6427-report-2026-12-02.md`.
- `gate-read-of-the-drafted-owner-questions-from-issues-6381-6296-and-6428-2026-12-02.txt`,
  `gate-read-of-the-drafted-owner-questions-from-issues-6440-6383-and-6427-2026-12-02.txt`
  and `gate-read-of-three-drafted-owner-questions-2026-12-02.txt`:
  second passes by a Claude Sonnet reader,
  not independent reviews.

The reports of the rounds that turned the verdicts into briefs:

- `briefs-written-for-the-routed-issues-third-1-of-3-report-2026-12-02.txt`,
  `briefs-written-for-the-routed-issues-third-2-of-3-report-2026-12-02.txt`
  and `briefs-written-for-the-routed-issues-third-3-of-3-report-2026-12-03.txt`.
- `briefs-written-for-the-states-issue-6383-left-unbuilt-and-the-window-issue-6380-left-report-2026-12-02.txt`.

## What was replaced for publication, and why

The repository is public,
so a file that is copied here is brought to the project's rule for what a push may hold
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"Committing",
and the decision record `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"A destroyed machine's label may stay in evidence").
No finding was changed.
In this batch,
and only in it:

- Seven paths under the home folder and outside the repository were replaced.
  Six named a file of this folder,
  and each was replaced by the file's path here:
  the two outputs of the survey of 6425,
  of 6426,
  of 6428 and of 6381.
  One named a record folder of another session's dry run,
  and it was replaced by plain words.
- Seven paths named a run's prompt folder under the account's scratch tree,
  and each was replaced by plain words for what it was.
- Three sentences said where the moved files themselves stood and that the scratch folder expires.
  Each was changed to say that the files stand here.
- One quotation of `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`
  keeps `${HOME}/temp/agent` as it was written,
  because it is the project's own rule text and names no folder of this account.

The batch holds no host name,
no machine id and no boot id,
no address,
no provider's identifier,
no project or account,
no key,
and no label of a rented machine.
That was checked in two ways:
the shapes the repository's own scan reads for addresses,
identifiers,
projects and accounts,
keys,
and the machine's own host name and machine id were searched for in the batch and found nowhere;
and the batch was read for a label of a rented machine.
`mise run //package/mvm/cli:scan:branch` was not run:
it asks a provider's backend for the machines that are alive when no listing is handed to it,
and this run may call no provider's API.
So the one class a listing alone can answer,
a label of a machine that is alive,
rests here on a reading and not on that command.

## What a reader should know is not here

- The briefs themselves,
  the JSON files the rounds wrote,
  are not here:
  each became the prompt of a round,
  and what those rounds did is in their merges.
- The rendered HTML of two files,
  a linter's one-line status,
  and a quotation check's log are not here:
  they are renderings and raw logs whose facts the files beside them state.
- Three pointers named the scratch folder:
  they stood in `doc/handover/cli-git-rust-implementation.md` before the handover split of 2026-12-14,
  and now stand in `doc/audit/cli-git-work-log-2026-11-27.md` at its lines 9533,
  9710 and 10251.
  Each has a home here:
  the survey of issue 6383 is `survey-of-issue-6383-table.md`;
  the surveys and reports of 6386 and its neighbours are in this folder and in
  `doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds-evidence/`;
  and the two first writers' reports are the two whose names begin `first-writers-report-on-the-`,
  in `package/claude-code-plugin/guardrail/doc/` and `package/claude-cpu-cap/daemon/doc/`.
  The run of 2026-12-19 mended the three pointers with notes saying the scratch folder is gone
  and naming the repository copies.
- Ten files of the folder whose last change was 2026-12-04 are not here,
  nine of them named for that day:
  two brief-writing rounds' reports with their briefs and name lists,
  one brief file of the states task the session rewrote that day,
  and three queueing logs.
  Every one of them is a briefs file or a queueing log,
  the two kinds this folder does not keep,
  and the session was still writing them while this run read the folder.
