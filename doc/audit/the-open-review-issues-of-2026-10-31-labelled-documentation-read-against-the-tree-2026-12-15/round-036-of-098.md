# Round 036 of 098 documentation issue verdicts

This file records the verdict,
evidence,
real-run status,
and loss class for the twenty `documentation` issues of round 036 of 098,
read against `origin/main` at `1f7097afb2f5ca59a361bfb95dc2de61d7bf0ab7` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
No repository file or GitHub issue was changed.

## Counts

Counts:
19 `holds`,
1 `no longer holds`,
and 0 `cannot tell`.

## Entries

### Issue 3391

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-effect-contract.md:184` reads "`src/signals.ts` returns booleans indicating review is needed.";
`:199` reads "`src/system-prompt.ts` currently asks a general judge to approve routine development,";
`:597` reads "`src/context.ts` currently uses session messages as judge context";
`:730` reads "`src/context.ts` currently reuses the latest matching `approve` or `user-approve` entry.";
and `:793` reads "Manual/headless behavior stays owned by `src/ask-user.ts` and the extension lifecycle."
`git ls-tree` on `origin/main` shows `package/pi-plugin/auto-mode/src` holds only `index.ts`,
and no in-place note marks the deleted files.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The present-tense claims name source paths that do not exist.

### Issue 3392

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-effect-contract.md:594` ends "Administrator/kernel compromise and broader physical-human proof were not selected.";
`:595` and `:596` are both blank;
and `:597` begins "`src/context.ts` currently uses session messages as judge context".
An `awk` scan of the file finds this the only consecutive blank-line pair.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A double blank line is layout only and misleads nobody.

### Issue 3393

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-governing-domain-closure.md:247` reads "The maintained `test:native:progress-events` fixture has one `tool_execution_update` callback."
`git grep` for `progress-events` over `origin/main`'s `mise.toml` files returns nothing,
and `package/pi-plugin/auto-mode/mise.toml` holds only extends tasks and a lock task;
no in-place note marks the retired fixture.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document names a maintained task that is not there to run or inspect.

### Issue 3394

Verdict:
`no longer holds`.
Evidence:
commit `ec7f506a62948841cd978a3fad580decc8a18b09` (`docs(planning): put a blank line before every heading that lacked one`)
added the missing blank line,
and `doc/planning/pi-auto-mode-governing-domain-closure.md:309` reads "The user accepted this ranking and authorized the decision-scoped implementation.",
`:310` is blank,
and `:311` reads "## Adopted live host single-call program profile".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The heading now follows a blank line as `AGENTS.md` rule `MD6` asks.

### Issue 3395

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-host-isolation.md:13-14` reads "The replacement consumer matrix passes,
and release `native-release-Yhc7sX` is installed on 2026-10-15.";
`doc/handover/pi-auto-mode-frontier-2026-10-18.md:1923-1924` records it "is superseded by `native-release-tmMxY3` for new processes on 2026-10-16.";
the planning doc holds no `tmMxY3` mention or in-place note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is told the wrong installed release for new processes.

### Issue 3396

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-1-14-current-contract.md:102` still reads "and the preparation-inclusive five-second budget.";
`doc/planning/pi-auto-mode-axioms.md:5-6` reads "On 2026-10-15 the user raised the preparation-inclusive assessment budget to 15 seconds."
and "This supersedes the five-second deadline recorded in the historical decisions and measurements.";
the Jev 1.14 contract has no in-place note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the document uses a superseded five-second deadline instead of fifteen seconds.

### Issue 3397

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-1-14-current-contract.md:27` still reads "`jev-latest` still points to `jev-1.13.0`.";
`:44` records the planned move but carries no in-place note that the alias now points to `jev-1.14.0` as the issue's live page evidence reports.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on the alias mapping gets the wrong resolved model version.

### Issue 3400

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-current-contract.md:15` still reads "The [current model reference][models] still lists `jev-1.13.0`,";
the document is the October 14,
2026 refresh at `:5-6`,
and carries no in-place note that the model reference now presents Jev 1.14 as newest
with `jev-latest` at `jev-1.14.0`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is given the wrong current model version.

### Issue 3401

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-current-contract.md:18` still reads "Its published rate limits are 100K tokens per second and 80 requests per second,";
the October 14,
2026 refresh at `:5-6` has no in-place note that the page now defers limits to the developer console.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on the stated fixed limits gets wrong vendor limit information.

### Issue 3402

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-current-contract.md:132-134` reads "The [adopted current cutoff](../decision/pi-auto-mode-semantic-admission.md) is `0.99`,
with unresolved meanings blocking execution.";
the linked `doc/decision/pi-auto-mode-semantic-admission.md:132` records the user "explicitly lowered the operating cutoff to `0.6` on the same date",
and `:163-165` calls the prior `0.99` choice a delegated heuristic that was incorrect to treat as settled.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is given the wrong operating cutoff.

### Issue 3403

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-fresh-qualification.md:304` still reads "The logger message is emitted by `package/logger/core/src/create-logger.ts:369` through `src/error-format.ts:56`.";
`package/logger/core/src/create-logger.ts:368-370` is a TSDoc block whose text names a marker record and says the noun agrees with the count,
and `package/logger/core/src/error-format.ts:56` is a blank line inside the TSDoc block at `:53-67`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the cited lines must search the files for the actual reporting code.

### Issue 3404

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-qualification.md:68` still reads "The current implementation retains uncertain rules and admits no exclusions.";
`doc/decision/pi-auto-mode-semantic-admission.md:76-77` says "Only tagged rules with relevance probability at least `0.60` remain selected;
lower scores are excluded from both action questions and shared context."
and `:81-82` describes the old cache that admitted no exclusions.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is told the current implementation admits no exclusions when the decision culls below `0.60`.

### Issue 3405

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-qualification.md:895` reads "The known false-reference cross-clause prose prohibition returned 0.58.";
`:722` reads "the five false-reference cells returned 0.02 to 0.54.";
`:724` reads "The 0.54 prohibition observation belongs to" and `:730` reads "The 0.54 observation is retained without relabeling,";
no pointer reconciles the 0.58 and 0.54 values,
and `doc/planning/pi-auto-mode-jev-fresh-qualification.md:48` holds only the Voyage sentence the issue's evidence quotes.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the records to reconcile the two values.

### Issue 3406

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-service-gates.md:167-172` distinguishes the historical two-client-call contract from a later batched contract that "permits at most three client attempts for a complete combined live judgment";
`:174-179` says "at most two client calls,
and at most one optional transport retry within those same limits.
The cap is not two attempts per source."
but never states whether the optional retry consumes one of the two calls.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must infer or search for how the retry counts against the cap.

### Issue 3407

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-fresh-qualification.md:48` still reads "not another Voyage head experiment or an automatic additional model batch."
with no link or explanation there;
Voyage probability-head studies exist at `doc/planning/pi-auto-mode-voyage-concrete-fit.md:1` and `:10`,
but the fresh-qualification sentence does not point to them or state the exclusion rationale.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the tree to learn what the Voyage head experiment was.

### Issue 3412

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/src/command.ts:13-14`,
`:21`,
`:24`,
`:27`,
and `:30` still join the command with `;`,
and `package/monorepo-task/core-exec/src/depends.ts:26`,
`:29`,
`:32`,
and `:35` do the same;
`command.ts:16` states "The `--` separator is required",
and `command.ts:104-107` throws "No command specified after --",
while `package/monorepo-task/core-exec/README.md:89-104` uses `--`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A copied documented invocation fails with "No command specified after --".

### Issue 3415

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/README.md:191` still links
`[#2666](https://github.com/nicolo-ribaudo/tc39-proposal-structs/issues/2666)`;
`package/monorepo-task/core-exec/src/tsc-filter.ts:68` reads "tsc's `--build` mode has a cache invalidation bug (#2666)" and `:136` repeats "tsc #2666";
the issue reports that repository does not resolve.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The citation path points to a repository that is not there.

### Issue 3416

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/package.json:13` still declares `"task-pnpm": "dist/final/node/pnpm-filter.mjs"`;
`package/monorepo-task/core-exec/README.md` contains no `task-pnpm` string,
no task-pnpm section and no task-pnpm flags entry,
while `package/monorepo-task/core-exec/src/pnpm-filter.ts:4-10` describes the cycle-warning filter.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must read the source header to learn the shipped pnpm wrapper's behavior.

### Issue 3421

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/src/depends-parse.ts:85` reads "Supports unix epoch (seconds or milliseconds),
ISO 8601 dates,";
`:121` still runs `const date = new Date(value,);` as the date fallback;
`package/monorepo-task/core-exec/README.md:138` says timestamps are "or ISO 8601)."
with no mention of legacy Date.parse grammar,
and the issue records `"March 1, 2024"` parsing successfully as verified.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
A documented unparseable input silently becomes a timestamp and can change staleness decisions.

### Issue 3422

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/src/append.ts:12` shows one backslash in `task-append "my new line1\nMy new line2" --to myfile.md`,
`:23-24` shows "`# Append multiline text`" followed by `task-append "my new line1\\nMy new line2" --to myfile.md` with two backslashes,
and `package/monorepo-task/core-exec/src/append.unit.test.ts:120` asserts the literal passthrough `'Initial content\nline 1\\nline 2\n'`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user copying the multiline example gets one line containing a literal backslash-n instead of two lines.
