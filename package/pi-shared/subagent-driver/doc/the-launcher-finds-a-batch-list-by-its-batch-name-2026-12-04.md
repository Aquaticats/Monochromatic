# The round that makes the launcher find a batch list by its batch name

The report of one round of this package.
It ends the day that was typed into the launcher's search for a batch list,
and it makes the first start of a round through the package's own commands.
The page is kept here because the logs it names are in the round's scratch folder under `~/temp/agent/`,
which is deleted a day after its last change.
What lives on when that folder goes is the code,
the tests,
the README's sentences and the commits this report names.

**UNAPPROVED AND NON-FINAL.**
The owner declares completion.

The worktree is `/home/user/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-the-launcher-finds-a-batch-list-whatever-day-it-was-written-on-shown-by-one-stand-in-round-started-from-a-file-of-briefs`,
and the branch carries the same name.
It was made from `main` at `2c049fcbce`,
and `origin/main` moved twice while the round ran,
so the branch tip carries two merges of it.
No closing line for any issue is written:
this round's task names no issue whose own check it passes.

## 1. Every place a batch list's name is built or read

The line numbers are the branch's own at the commit that carries the fix,
and each place that typed a day into a name names that day's own line on `main` too.

- `src/a-briefs-file-becomes-prompts-and-batches.ts:228` builds the name through `batchListNameOf`.
  On `main` line 227 joined `batch-of-${request.day}-${brief.name}.json`,
  from a `day` the caller reads off the clock.
- `src/write-a-prompt-and-its-batch-entry-from-a-frame.ts:374` builds it through `batchListNameOf`.
  On `main` line 373 joined `batch-of-${writtenOn}-${name}.json`,
  from `writtenOn`,
  which is `new Date().toISOString().slice(0, 10)`.
  A `--batch-file` the caller names wins over both.
- `src/resume-one-ended-round-with-a-note-from-the-session.ts:405` builds it through `batchListNameOf`.
  On `main` line 404 joined `batch-of-${writtenOn}-${batchName}${LIST_EXTENSION}`,
  with `batchName` from `resumeBatchNameOf`,
  which is `one-round-resumed-with-a-note-<slug>`.
  The same `--batch-file` override applies.
- `src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts:373` reads the list by the batch name,
  through `batchListsCarrying`.
  On `main` line 436 typed a day into the search and joined the runs folder with `batch-of-2026-11-29-${batch}.json`.
- `src/resume-one-ended-round-with-a-note-from-the-session.ts:221` reads every list of the runs folder by the shape of a name,
  which is `startsWith('batch-of-')` and `endsWith(LIST_EXTENSION)`.
- `src/batch-run-as-a-unit.ts:128` reads a list's name for the unit's name,
  which is `launch-<the list's name without its extension>`,
  and line 147 reads it for the batch's output file,
  which is `<the list's name>.out`.
  Both read the path the launcher hands on,
  never a day.
- A held file holds the batch name.
  `held-batches.ts:5` says the file is `<order>-<batch name>` and its content is the batch's name,
  and `holdBatch` (`held-batches.ts:299`) writes it.
- The pass that starts held batches reads that name and hands it to the launcher as `--batch=<the name>`,
  at `start-held-batches-at-the-writers-pace.ts:483`.
- The shape of a list's name,
  and the search for it,
  live in one module,
  `name-of-a-batch-list.ts`,
  so the three writers and the launcher cannot drift apart.
- A start goes from a held file to a unit in four steps.
  The held file's content is the batch's name,
  the launcher turns that name into a list's path,
  the list's rounds are read from that path,
  and the path becomes `start-a-batch-in-its-own-unit --batch-file=<path>`.
  That unit,
  `launch-<the list's name>`,
  runs `start-pi-runs-from-a-batch-list --batch-file=<path>`.

## 2. The four controls, red on `main` and green after

The red run is kept as `keep/2026-12-04T191206Z-red-on-main-launcher-tests.log` in the round's scratch folder,
written once,
and the green run as `keep/2026-12-04T191343Z-green-launcher-tests.log`.
Every program in them is a stand-in under the test's temporary folder:
`ps`,
`systemctl`,
`mise`,
`systemd-run`,
and a gate that answers `yes`.

- (a) `start-batches-in-turn-and-say-which-rounds-did-not-start` / `starts the batch whose list the file-of-briefs command wrote on a day of its own` read `expected 1 to equal +0` on `main`,
  and it passes after the fix.
- (b) two tests,
  one for each other writer:
  `starts the batch whose list the frame command wrote on a day of its own` and `starts the batch whose list the resume command wrote on a day of its own`.
  Both read `expected 1 to equal +0` on `main`,
  and both pass after the fix.
- (c) `refuses a batch name two lists carry, names both lists, and starts nothing` failed on its own assertion on `main`,
  which is `expect(ran.stderr).toContain('2 batch lists carry the batch name c-round')`,
  and it passes after the fix.
  It shows both lists' paths in the refusal,
  an empty standard output,
  an empty stand-in log and no run folder.
- (d) `gives the line it already printed for a batch name no list carries, and starts nothing` passes its two assertions of the sentence on `main` too,
  and it is red there on the path the line names,
  because a day no longer exists to name.
  The two assertions are `cannot be read (` and `so nothing could be started from it.`
- The whole way,
  `the-whole-way-from-a-file-of-briefs-to-a-start` / `holds the brief that waits on nothing, and starts it through the list the launcher found by its batch name`,
  failed on its own assertion on `main`,
  which is `expect(started.stdout).toContain('starting a-round (1 rounds; 1 running)')`,
  and it passes after the fix.

`main`'s launcher suite reported `AggregateError: 5 children failed`,
and both files exited 1.

## 3. What was chosen, and why

- The day stays in a list's name.
  It is the only record of when a list was written,
  the session's scratch tools already name lists that way,
  and every list already on this machine carries it.
  What changed is that the day is no longer part of the search.
- A list's batch name is what follows the day whole,
  and the day must have the shape `YYYY-MM-DD` (`name-of-a-batch-list.ts`).
  Matching the tail alone would find `a-round`'s list for the batch `round`.
- A batch name that no list carries keeps the launcher's own sentence,
  which is `... cannot be read (...), so nothing could be started from it.` The path in it becomes `batch-of-*-<the batch>.json`:
  the sentence a reader knows is unchanged,
  and what it names is what was looked for.
- A batch name that two lists carry is refused,
  with every matching list's path named,
  before anything starts.
  A round started from the wrong list is worse than one not started,
  and two days carrying one name is a question only a person can answer.
- Every batch name of a call is resolved before the first batch starts,
  so a call whose second name is refused starts nothing at all rather than a part of itself.
- The day a list is written on,
  and the search for it,
  are one module,
  `name-of-a-batch-list.ts`,
  so the three writers and the launcher cannot disagree about the shape again.

## 4. The whole way, once

`src/the-whole-way-from-a-file-of-briefs-to-a-start.unit.test.ts` runs the whole way as one test of this package.
It fits the harness,
and it waits for nothing beyond the two commands it runs and one pass of the starter,
which is about 400 ms.
It writes a file of two briefs,
runs `write-the-prompts-and-batches-of-a-file-of-briefs`,
then `start-held-batches-at-the-writers-pace` for one pass,
and reads the files and the lines.
The lines it prints are these,
with the day standing as `<day>`:

```text
a-round: prompt <runs>/a-round-prompt.md, batch list <runs>/batch-of-<day>-a-round.json, held at order 98 as 98-a-round
b-round: prompt <runs>/b-round-prompt.md, batch list <runs>/batch-of-<day>-b-round.json, written and not held: it waits for a-round
the next free order is 99
starting the held batch a-round (the pool cut 1 run(s))
starting a-round (1 rounds; 1 running)
a-round: 0 of 1 rounds not yet started, 0 failed to start; 1 rounds running
started the held batch a-round; its file 98-a-round moved to the folder of started batches
```

The held file `98-a-round` left the waiting folder for the started folder,
the stand-in `systemd-run` logged the list the launcher found,
and only that round has a run folder.

## 5. What the README says now

Five places say a list's name and how it is found:
the held batches' section,
the launcher's own section,
the resume command's,
the frame command's and the file-of-briefs command's.
Each says the day says only when the list was written,
and that the launcher finds the list by the batch name whole.

## 6. Checks

Each ran once,
in its own `systemd-run --user --scope --slice=agent-work.slice`,
and each log is kept under the name below in the round's scratch folder's `keep/`.

- `mise run //package/pi-shared/subagent-driver:lint` exited 0 with `Found 0 warnings and 0 errors.` See `2026-12-04T192043Z-lint.log`,
  which holds the type check and the oxlint pass.
- `mise run //package/pi-shared/subagent-driver:lint:types` exited 0 on its own.
  See `2026-12-04T191509Z-lint-types.log`.
- `mise run //package/pi-shared/subagent-driver:test:unit` exited 0 over the package's whole unit suite.
  Its log,
  `2026-12-04T193024Z-unit-suite.log`,
  holds 480 lines carrying `[PASS]`,
  no line carrying `[FAIL]`,
  and `Finished in 568.02s`,
  at the branch tip before that merge.
  The suite names read in it are `[start-batches-in-turn-and-say-which-rounds-did-not-start]`,
  `[a file of briefs, one pass of the starter and one start]`,
  `[batchListsCarrying]` and `[write-the-prompts-and-batches-of-a-file-of-briefs]`.
- `origin/main` moved twice while this round ran,
  and after each move it was merged and the checks were run again,
  so `lint` exited 0 twice more and the whole suite exited 0 twice more.
  The first re-run is `2026-12-04T194734Z-lint-after-the-merge.log` and `2026-12-04T195642Z-unit-suite-after-the-merge.log`,
  whose suite holds 480 `[PASS]` lines,
  no `[FAIL]` line and `Finished in 539.95s`.
  The second,
  on the tip that carries both merges,
  is `2026-12-04T195831Z-lint-after-the-second-merge.log` and `2026-12-04T200852Z-unit-suite-after-the-second-merge.log`,
  whose suite holds the same 480 `[PASS]` lines,
  no `[FAIL]` line and `Finished in 560.09s`.
- The two new test files and the new module's own test file were run alone first,
  red and green.
  See `2026-12-04T191206Z-red-on-main-launcher-tests.log`,
  exit 1,
  and `2026-12-04T191343Z-green-launcher-tests.log`,
  exit 0.

The lines this round adds and removes outside test files are these,
by `git diff --numstat` over the branch.
`name-of-a-batch-list.ts` is +214,
`start-batches-in-turn-and-say-which-rounds-did-not-start.ts` is +89 −8,
`a-briefs-file-becomes-prompts-and-batches.ts` is +5 −1,
`write-a-prompt-and-its-batch-entry-from-a-frame.ts` is +5 −1,
`resume-one-ended-round-with-a-note-from-the-session.ts` is +5 −1,
and `index-of-the-round-tools.ts` is +6 −0.
That is 324 added and 11 removed of source.
`README.md` holds +23 −4 beside them,
and this page is +227.
The test files and their fixture hold +1,230 beside all of that:
`the-launcher-finds-a-batch-list-by-its-batch-name.unit.test.ts` +464,
`stand-ins-of-a-launcher-and-a-pass-fixture.ts` +412,
`the-whole-way-from-a-file-of-briefs-to-a-start.unit.test.ts` +234 and `name-of-a-batch-list.unit.test.ts` +120,
each counted by `git diff --numstat origin/main`.

## 7. What is open

- The session's own scratch tools still name every list with one day by habit.
  The switch to the package's commands is the session's (`AGENTS.md`,
  rule `PX2`),
  and this round changes nothing of the session's queue.
- Nothing of this round's start was a real Pi run.

## 8. That nothing of the round is left

Every command ran in its own `systemd-run --user --scope --slice=agent-work.slice` and ended with it.
No unit,
container or guest was started,
none of another round's was touched,
and no command of this round carried `sudo`.
