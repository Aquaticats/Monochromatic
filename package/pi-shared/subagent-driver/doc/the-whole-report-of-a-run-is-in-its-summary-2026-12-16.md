# Issue 6337: the whole report of a run stays in its summary

Recorded 2026-12-16T04:10:00-05:00.
Unapproved and non-final:
this page states what the round of `the-whole-report-of-a-run-is-in-its-summary` changed and measured,
and no owner accepted it.

## What the issue said and what `main` held before the mend

Issue 6337 says `summary.json` keeps only the last assistant message,
so a run that wrote its report and then answered a later notice with a one-paragraph confirmation lost the report in its summary.
On 2026-11-21 the run `pi-git-policy-cli-lfs-hang-control-race` answered a "your gate ended" notice after its report,
and `lastAssistantText` held only the answer.
The issue names two narrowest fixes:
keep every assistant text after the last prompt the driver delivered (or the longest of them) in the summary,
or write each assistant message to a `messages/` folder beside `feed.jsonl`.

Two things on `main` had to be told apart from the issue's wording.

- `lastAssistantText` is not cut to 900 characters.
  `answers.noteAssistantAnswer` in `src/a-runs-assistant-answers.ts` keeps the whole message;
  the 900-character cut is `FEED_PREVIEW_CHARACTERS.assistantText`,
  which cuts only the `assistant` line of `feed.jsonl`.
  Measured on 2026-12-16 over the 347 summaries in `~/temp/agent/pi-runs`:
  2,683,486 bytes of summary held 1,961,970 bytes of `lastAssistantText`,
  73 per cent,
  the largest summary was 28,002 bytes,
  and the longest `lastAssistantText` was 25,358 characters.
  The README and the command's module doc had claimed the 900-character cut;
  both are corrected.
- The skill rule that asks a brief for the report as its very last message,
  repeated whole if anything follows,
  was added on 2026-11-21 (`9eb1d55378`),
  and `print-the-whole-final-message-of-a-run` was added later (`bd285f6c0a`).
  The command read the last assistant message out of the session file,
  so a run that answered a notice after its report still printed the one-paragraph answer,
  not the report.

## What is left of the fault, and what the mend does

What held on `main` before this change:
`summary.json`'s `lastAssistantText` kept only the last assistant message that held words,
and `print-the-whole-final-message-of-a-run` printed the last assistant message out of the session file.
A later short message therefore replaced the report in both.

The mend keeps the longest assistant text since the last prompt the driver delivered:

- `src/a-runs-assistant-answers.ts` tracks the last text,
  the longest text since the last prompt,
  whether the last answer was empty,
  and whether it ended in a call written as text.
  A `message_end` of role `user` starts the longest-text stretch again;
  a notice a Pi extension sends is role `custom` in the event stream and `custom_message` in the session file,
  so it starts no stretch.
- `summary.json` carries the new optional field `longestAssistantText`,
  written only when the longest text differs from `lastAssistantText`,
  so an ordinary run's summary is unchanged.
- `src/last-message-of-a-review.ts` answers both the last assistant text and the longest assistant text since the last
  `user` message in the session file.
  `print-the-whole-final-message-of-a-run` prints the longest one.
- `src/report-of-a-run.ts` (`summaryIn` and `reportLinesOf`) and
  `src/runs-that-ended-since.ts` (`endedRunIn`) read
  `longestAssistantText` when the summary holds one,
  else `lastAssistantText`.

No field a summary reader already read changed its meaning:
`lastAssistantText`,
`endReason`,
`turns`,
`piExit`,
`modelError`,
`sessionStats` and the rest keep what they held.

## Who reads `summary.json` in this repository

Each reader is named with the fields it reads;
the reader whose output shows a run's report got the new field.

- The driver writes the file in `src/write-summary.ts`.
- `src/newest-finished-run-of-a-name.ts` reads the file's presence.
- `src/finished-pi-runs.ts` reads `totalMilliseconds` and `endReason`,
  for `src/overdue-limits.ts`.
- `src/end-of-a-run.ts` reads `endReason`,
  for `src/finish-a-run.ts`.
- `src/report-of-a-run.ts` reads `endReason`,
  `turns`,
  `lastAssistantText` and now `longestAssistantText`,
  for `print-the-final-report-of-the-newest-run-of-each-agent` and `whole-final-message-of-a-run`.
- `src/runs-that-ended-since.ts` reads `endReason`,
  `piExit.code`,
  `lastAssistantText` and now `longestAssistantText`,
  for `list-runs-that-ended-since`.
- `src/whole-final-message-of-a-run.ts` reads `sessionStats.sessionFile` and `summaryIn`'s fields.
- `src/last-message-of-a-review.ts` reads the file's presence,
  `endReason` and `sessionStats.sessionFile`.
- `src/session-file-of-a-run.ts` reads `sessionStats.sessionFile`.
- `src/ending-of-a-rounds-newest-run.ts` reads `endReason` and `modelError`,
  for `wait-for-the-rounds-a-session-acts-on` and `the-rounds-a-provider-error-ended`.
- `src/a-runs-folder-read-for-a-resume.ts` reads the file's modification time,
  `endReason` and `modelError`.
- `src/whether-a-held-batch-may-start-this-pass.ts` reads the file's modification time and `modelError`.
- `src/the-rounds-a-provider-error-ended.ts` reads `endReason` and `modelError` through `summaryEndingIn`.
- `src/deciding-whether-a-round-started.ts` reads `endReason` and `turns`.
- `src/what-a-run-folder-without-a-turn-holds.ts` reads `endReason` and `turns`.
- `src/remove-finished-worktrees.ts` reads `endReason`.
- `src/turn-cap-of-finished-runs.ts` reads `endReason` and `turns`.
- `src/list-launchers-whose-unit-has-ended.ts` and `src/how-many-cut-rounds-may-start-again.ts` read presence and
  modification time.
- `src/list-unmerged-branches-of-finished-rounds.ts`,
  `src/first-answers-of-runs-started-since.ts`,
  `src/checks-before-a-start.ts` and `src/resume-one-ended-round-with-a-note-from-the-session.ts` read presence.
- `src/how-many-cut-rounds-to-resume-this-pass.ts` and `src/say-whether-a-held-batch-may-start-this-pass.ts` read
  through `summariesInWindow`.
- `src/resume-every-round-a-provider-error-ended.ts` reads through `the-rounds-a-provider-error-ended.ts`.

## Measurements the controls rest on

Measured on 2026-12-16 over `~/temp/agent/pi-runs`:
347 summaries,
346 of which named a session file.

- 10 runs hold an earlier assistant message longer than the last;
  all 10 are resumed sessions whose session file holds 2 or 3 user prompts,
  and the earlier long message is the report of the earlier run in the same session file.
- After the last `user` message in the session file,
  no run's longest assistant message differs from its last one in this runs folder:
  0 of 346.
  The incident's 2026-11-21 run folder is no longer in that folder,
  so the issue's state was not re-observed there;
  the scenario is reproduced by the controls named below,
  with a stand-in Pi.
- 41 runs hold a `custom_message` entry of type `ad-process:notification`,
  so the notice shape that followed the report exists in current runs.

## Controls

Every control was red before the mend,
and each guard was taken away and shown red again:

- `src/record-of-pi-run.unit.test.ts`:
  the summary holds `longestAssistantText` when a later notice answer replaced the report,
  and does not hold it when the last message is the longest or a later prompt started a new stretch.
- `src/drive-pi-subagent.unit.test.ts` with the stand-in scenario `report-then-a-short-answer-to-a-notice`:
  a whole run writes `lastAssistantText` as the short answer and `longestAssistantText` as the report.
- `src/whole-final-message-of-a-run.unit.test.ts`:
  the command prints the report of a run that answered a notice,
  and the report of a resumed run rather than an earlier run's longer report.
- `src/listing-processes-units-and-final-reports.unit.test.ts`:
  `summaryIn`,
  `reportLinesOf` and `print-the-final-report-of-the-newest-run-of-each-agent` read the longest message when the
  summary holds one.
- `src/reading-the-runs-of-a-machine.unit.test.ts`:
  `endedRunIn` heads the run with the longest message.
- `src/last-message-of-a-review.unit.test.ts`:
  `longestAssistantTextIn` reads the longest message after the last prompt,
  and answers nothing for a session with no assistant message.

The package's whole unit suite was green after the mend:
535 `[PASS]` lines,
no `[FAIL]` line,
exit 0.
`lint:types`,
`lint:oxlint` and `monochromatic-lint` exited 0.

## What was left out

- The `messages/` folder of every assistant message,
  the issue's wider alternative,
  was not built:
  `longestAssistantText` in the summary and the command's longest reading mend the loss with less state.
- `save-the-final-message-of-a-review-that-wrote-no-review-file` keeps its documented last-message reading.
- The issue's point about the skill asking for the report as its last message was met by `9eb1d55378`;
  the skill's sentence now also names `longestAssistantText`.
