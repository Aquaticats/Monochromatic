# The round that turns a file of briefs into prompts, batches and held files

The report of one round of this package,
brief 5 of the seven briefs a session queued for issue 6893,
kept here because the logs it names are in the round's scratch folder under `~/temp/agent/`,
which is deleted a day after its last change.
What lives on when that folder goes is the code,
its tests,
the README's section and the commits this report names.

**UNAPPROVED AND NON-FINAL.**
The owner declares completion.
Brief 5 of the seven briefs a session queued for issue 6893.

Worktree `/home/user/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-a-briefs-file-becomes-prompts-batches-and-held-files`,
branch `feat/pi-shared-subagent-driver-a-briefs-file-becomes-prompts-batches-and-held-files`.
The work rests on `main` at `9d4668d8057a092f69a000006a174f83654ef509`,
the commit the worktree was made from,
and `origin/main` at `213af73ce335ddc2e6a42730ec0249bfe6a0d04c` arrived in the merge `2d0aa972b3` before the last checks ran.
No closing line for issue 6893 is written.

## 1. The state confirmed on `main`, and what the package already did of this path

Read in the worktree,
made from `main` at `9d4668d805`.

- `package/pi-shared/subagent-driver/src/write-a-prompt-and-its-batch-entry-from-a-frame.ts`
  was one piece of the path:
  - lines 258 to 274 wrote the prompt under `.<prompt file>` and renamed it into place;
  - line 298 built the batch entry of one entry,
    with the virtual writer's provider and model (`VIRTUAL_WRITER`,
    line 25) unless `--provider` named others,
    and with only the limits the caller named;
  - lines 376 to 382 named the batch list `batch-of-<day>-<name>.json`,
    and lines 384 to 406 wrote it under a dotted name and renamed it.
- A round's entry was built in three places on `main`,
  none of them shared:
  - `write-a-prompt-and-its-batch-entry-from-a-frame.ts:298`,
    for a prompt out of a frame;
  - `a-resume-of-one-ended-round.ts:86` (`resumeEntryOf`),
    for a resume,
    which spreads a finished round's entry and changes
    `prompt` and `sessionOf`;
  - `write-a-fix-brief-for-each-review.ts:511`,
    for a review's fix,
    which pushes `name`,
    `branch`,
    `base`,
    `prompt` and `wall`.
- The queue of held batches was the package's own:
  `held-batches.ts:133` (`heldBatchesOf`) and `held-batches.ts:299` (`holdBatch`),
  the second writing `<order>-<batch>` under a dotted name and renaming it into place.
- No module of `package/pi-shared/subagent-driver/src` read a file of briefs.
  `git grep -n -e waits_for -e branch_type -e sized_as -e driver-host -e wrapper-rented 9d4668d805 --
  package/pi-shared/subagent-driver/src package/pi-shared/subagent-driver/doc package/pi-shared/subagent-driver/README.md`
  printed nothing and exited 1,
  which says the search ran and no line of that commit matched;
  the whole run is `keep/no-module-reads-a-file-of-briefs-2026-12-04.log` in the round's scratch folder.
  What the package read were prompt files and review files,
  never a list of briefs.

## 2. Whether the entry's building moved, and why

It moved.
`src/entry-of-a-rounds-batch-list.ts` now holds `entryOfARound`,
which is the building the frame command had at line 298:
the name,
the branch,
the prompt,
the virtual writer's provider and model when the caller names none,
and only the limits the caller names.
`write-a-prompt-and-its-batch-entry-from-a-frame.ts` calls it,
and the new command calls it,
so a round's entry has one shape in the package and this round added no fourth builder.
The frame command's building went from 58 lines to a call of 30 lines' worth of arguments (`+39 -44` in that file).

The two other builders keep their own building,
and this round touched neither:
`resumeEntryOf` spreads a finished round's entry rather than building one,
and a review's fix is written before its brief is read.

## 3. Each check, the rule it stands for, and the line a brief that fails it gets

The whole file is checked before anything is written,
so a file whose fourth brief is wrong writes no prompt for its first.
Every line begins with the file of briefs and names the brief by its place and,
when it carries one,
its name:
`brief 2 (b-round)`.
A brief that fails a check is left out of what is written and nothing is queued for it.

The lines below are the command's own,
copied from `src/lines-a-refused-brief-gets.ts`,
`src/checks-of-a-file-of-briefs.ts` and the command,
and each was printed by an invocation or asserted by a test.

- The file holds JSON:
  `briefs.json holds no JSON, so no brief of it could be read (<the JSON error>).`
- The file holds a JSON array of briefs:
  `briefs.json holds no JSON array of briefs, so nothing was read from it.`
- A brief is a JSON object:
  `briefs.json: brief 1 is no JSON object, so it names no round.`
- A brief carries exactly the nine keys,
  with no key the command does not read:
  `briefs.json: brief 1 (a-round) names a key this command does not read: sized_at. It reads kind, name, branch_type, title, body, report, files, waits_for, sized_as, so a key it would drop is refused.`
- A brief carries every one of the nine keys:
  `briefs.json: brief 1 (a-round) holds none of report. Every brief carries kind, name, branch_type, title, body, report, files, waits_for, sized_as.`
- `kind` is one the package reads:
  `briefs.json: brief 4 (d-round) has kind "wide", and kind is wrapper-rented, driver-host.`
- `branch_type` is one of the five:
  `briefs.json: brief 1 (a-round) has branch_type "chore", and branch_type is fix, feat, test, refactor, docs.`
- `sized_as` is one of the two texts:
  `briefs.json: brief 1 (a-round) has sized_as "small", and sized_as is fix with a control, cheapest safe change and one control.`
- `name`,
  `title`,
  `body` and `report` are texts:
  `briefs.json: brief 1 holds no name as text, so no prompt and no batch list could be named after it.`,
  `briefs.json: brief 1 (a-round) holds no title as text, so no prompt could begin with it.`,
  `briefs.json: brief 1 (a-round) holds no body as text, so the round would read no task.`,
  `briefs.json: brief 1 (a-round) holds no report as text, so the run would be asked for nothing.`
- `body` begins `## What this is`,
  holds `## Your task` and holds `One thing:`:
  `briefs.json: brief 1 (a-round) has a body that does not begin "## What this is", which every brief's body begins.`,
  `briefs.json: brief 1 (a-round) has a body that holds no "## Your task".`,
  `briefs.json: brief 1 (a-round) has a body that holds no "One thing:".`
- `files` and `waits_for` are lists of names:
  `briefs.json: brief 1 (a-round) holds files that is no list of file paths, so two rounds could not be kept off one file.`,
  `briefs.json: brief 1 (a-round) holds waits_for that is no list of round names, so nothing could be held for it.`
- No two briefs name one round (a check this brief did not list,
  chosen against writing one prompt twice):
  `briefs.json: brief 3 (a-round) names a round brief 1 (a-round) already names, so two briefs would write one prompt.`
- No two briefs name one file unless the later one waits for the earlier,
  the one rule that keeps two rounds off one file:
  `briefs.json: brief 2 (b-round) names package/pi-shared/subagent-driver/README.md, which brief 1 (a-round) also names, and it does not wait for a-round. The later round must wait for the earlier one, so two rounds stay off one file.`
- A file holding a `driver-host` brief needs the frame the caller names:
  `--frame-for-a-driver-host-round is required: this file holds a driver-host brief, and a read-only round and a round that changes a package are both on this workstation, so the brief's kind does not say which frame its prompt takes.`
- A frame outside `ROUND_FRAME_NAMES` is refused:
  `--frame-for-a-driver-host-round names no frame this package has: it reads wrapper-round-on-a-rented-machine, read-only-round, round-on-a-package-of-this-repository, and it was given "a-round-of-some-other-kind".`
- `--first-order` is a whole number above zero:
  `--first-order must be a whole number above zero; it was "98.5".`
- `--briefs`,
  `--first-order` and `--waiting-folder` are required,
  each in the shape the package's other commands use:
  `--briefs is required.` and its usage line.

The order numbers are read as numbers,
not as text,
and a brief the session has already handled takes none.

## 4. The frame each kind takes, and the option a `driver-host` brief needs named

- A `wrapper-rented` brief takes `wrapper-round-on-a-rented-machine`,
  whatever frame the caller names
  (`WRAPPER_ROUND_FRAME`,
  `frameOfAKind`).
- Every `driver-host` brief takes the frame `--frame-for-a-driver-host-round` names,
  and that option is required as soon as the file holds one such brief,
  because a read-only round and a round that changes a package are both on this workstation and the brief's shape names neither.
  `frameOfAKind` refuses a `driver-host` brief with no frame named,
  in the package's own `RoundFrameError`,
  so a caller that skipped the command-line check cannot be handed a default either.
- A frame name outside `ROUND_FRAME_NAMES` is refused.
- No machine prefix is inserted and none is read:
  a wrapper round's prefix stands in the brief's own `body`.

## 5. The two lines a queued brief and a waiting brief get, and the last line

From one real invocation of 2026-12-04,
kept whole in
`keep/a-real-invocation-a-session-shape-three-briefs-2026-12-04.log` in the round's scratch folder.
The three briefs were written into one file:
`a-round` waits on nothing,
`b-round` waits for `a-round`,
`c-round` waits on nothing.

```text
a-round: prompt /home/user/temp/agent/pi-shared-subagent-driver-a-briefs-file-becomes-prompts-batches-and-held-files-scratch/a-real-invocation/a-session-shape/pi-runs/a-round-prompt.md, batch list /home/user/temp/agent/pi-shared-subagent-driver-a-briefs-file-becomes-prompts-batches-and-held-files-scratch/a-real-invocation/a-session-shape/pi-runs/batch-of-2026-12-04-a-round.json, held at order 98 as 98-a-round
b-round: prompt /home/user/temp/agent/pi-shared-subagent-driver-a-briefs-file-becomes-prompts-batches-and-held-files-scratch/a-real-invocation/a-session-shape/pi-runs/b-round-prompt.md, batch list /home/user/temp/agent/pi-shared-subagent-driver-a-briefs-file-becomes-prompts-batches-and-held-files-scratch/a-real-invocation/a-session-shape/pi-runs/batch-of-2026-12-04-b-round.json, written and not held: it waits for a-round
c-round: prompt /home/user/temp/agent/pi-shared-subagent-driver-a-briefs-file-becomes-prompts-batches-and-held-files-scratch/a-real-invocation/a-session-shape/pi-runs/c-round-prompt.md, batch list /home/user/temp/agent/pi-shared-subagent-driver-a-briefs-file-becomes-prompts-batches-and-held-files-scratch/a-real-invocation/a-session-shape/pi-runs/batch-of-2026-12-04-c-round.json, held at order 99 as 99-c-round
the next free order is 100
```

The held files after that run were `98-a-round` and `99-c-round`,
each holding the round's name,
and `b-round` had no held file.

Other real invocations,
each kept in its own log under `keep/`:

- `keep/a-real-invocation-three-briefs-2026-12-04.log`:
  the same three briefs into a folder that already held a held file at 97,
  which shows the queue's earlier order left where it was and the new briefs taking 98 and 99.
- `keep/a-real-invocation-a-wrapper-rented-brief-takes-the-rented-machine-frame-2026-12-04.log`:
  a `wrapper-rented` brief with `--frame-for-a-driver-host-round=read-only-round` was written from the rented machine frame
  (`status 0`,
  `held at order 98 as 98-w-round`),
  and its prompt carries the wrapper frame's own workstation paragraph.
- `keep/a-real-invocation-a-brief-with-a-key-the-command-does-not-read-2026-12-04.log`,
  `keep/a-real-invocation-two-briefs-on-one-file-and-the-later-does-not-wait-2026-12-04.log`,
  `keep/a-real-invocation-a-driver-host-brief-with-no-frame-named-2026-12-04.log` and
  `keep/a-real-invocation-a-frame-this-package-has-none-of-2026-12-04.log`:
  one real invocation of each refusal,
  each `status 1`,
  with stdout empty and both folders empty afterwards.

## 6. The control, its red run and its green run

One control,
the one this round is sized by (`AGENTS.md` rule `SZ2`:
no real run has met the state,
and two rounds on one
file would lose the first round's work,
so the round is the cheapest change that makes it safe plus one control):

- **refuses a file whose two briefs name one file and the later one does not wait for the earlier,
  and names both**,
  in `src/write-the-prompts-and-batches-of-a-file-of-briefs.unit.test.ts`.
  It writes two briefs that name `package/pi-shared/subagent-driver/README.md`,
  with `waits_for` empty in both,
  puts a held batch at 97 in the queue,
  and asks the command to write them.
  It asserts the exit is 1,
  stdout is empty,
  stderr is the one line naming both briefs,
  the runs folder holds nothing,
  and the queue still holds only `97-a-batch-held-before`.
- Committed red at `0045f7e78e`,
  before the command made the check:
  `keep/control-two-briefs-on-one-file-red-run-2026-12-04.log` holds the whole run,
  whose failing line is
  `[FAIL] AssertionError: expected +0 to equal 1`:
  the command exited 0 and wrote both briefs.
  At that commit the reader that makes the check stood in its own module with its test,
  and no command called it,
  so the branch made no such check;
  the commit message says exactly that.
- Green at `73d8e543d6`,
  the commit that made the command call the check:
  `keep/control-two-briefs-on-one-file-green-run-2026-12-04.log`,
  whose line for that test is `[PASS]`,
  and whose run exits 0.

No other control is asked of this round by its brief,
and the report rests the rest on tests and real invocations.

## 7. That nothing is written for a refused brief

Every refusal prints its lines on standard error,
writes nothing to the runs folder,
holds nothing in the queue,
and exits 1.
The real invocation of each refusal (`keep/a-real-invocation-*`) records the runs folder and the queue after the command as
`(empty)`,
and the control records the queue as the one file it found before.
The tests assert the same for a file whose fourth brief is wrong:
no prompt is written for the first.

## 8. The README's section

Added beside `write-a-prompt-and-its-batch-entry-from-a-frame`,
the section that names the three frames,
and quoted whole:

````markdown
### `write-the-prompts-and-batches-of-a-file-of-briefs`

`--briefs`,
`--first-order`,
`--waiting-folder`,
`--frame-for-a-driver-host-round`,
`--already-handled`,
`--runs-folder`,
`--provider`,
and `--model`.

A session that writes briefs writes them as one file,
and this command is what turns that file into what starts each round:
a prompt in the runs folder,
a batch list of one entry,
and,
for a brief that waits on nothing,
a held file in the queue of held batches at the next order.
It starts nothing and merges nothing.

A brief is one JSON object whose keys are exactly `kind`,
`name`,
`branch_type`,
`title`,
`body`,
`report`,
`files`,
`waits_for`
and `sized_as`.
`kind` is `wrapper-rented` or `driver-host`,
`branch_type` is one of `fix`,
`feat`,
`test`,
`refactor`
and `docs`,
`body` begins `## What this is` and holds `## Your task` and `One thing:`,
and `sized_as` is `fix with a control` or `cheapest safe change and one control`.
The round's branch is its `branch_type` and its name,
as `feat/a-round`.

The frame follows the brief's kind.
A `wrapper-rented` brief takes `wrapper-round-on-a-rented-machine`.
Every `driver-host` brief takes the frame `--frame-for-a-driver-host-round` names,
and that option is required as soon as the file holds one such brief:
a read-only round and a round that changes a package are both on this workstation,
and the brief's kind names neither,
so a default would hand a read-only round a frame that lets it write.
A frame name outside the three this package ships is refused.
No machine prefix is inserted:
a wrapper round's prefix stands in the brief's own `body`,
and `next-free-machine-prefix` is how the session chooses one.

Every brief of the file is checked before anything is written,
so a file whose fourth brief is wrong writes no prompt for its first.
A brief that fails a check gets one line naming the brief and the key or rule it failed,
and the command exits nonzero with nothing written for it and nothing queued:

```text
/home/a/temp/agent/briefs-of-2026-12-04-a-key.json: brief 1 (a-round) names a key this command does not read: sized_at. It reads kind, name, branch_type, title, body, report, files, waits_for, sized_as, so a key it would drop is refused.
```

That line is one run's own of 2026-12-04,
with the round's scratch folder written as `/home/a/temp/agent`,
as the sections above write it.

The checks are the brief's shape,
the values each key reads,
the three sentences its body carries,
two briefs of one name,
and the one rule that keeps two rounds off one file:
no two briefs name one file unless the later one waits for the earlier,
which is read from `files` and `waits_for`.
A file whose later brief names a file its earlier brief names and does not wait for it writes nothing at all,
and its line names both briefs:

```text
/home/a/temp/agent/briefs-of-2026-12-04-one-file.json: brief 2 (b-round) names package/pi-shared/subagent-driver/README.md, which brief 1 (a-round) also names, and it does not wait for a-round. The later round must wait for the earlier one, so two rounds stay off one file.
```

A brief whose `waits_for` is empty is held at the next order:
`--first-order` is the order the first of them takes,
and the command prints the next free order as its last line.
A brief that waits is written and not held,
and its line names the rounds it waits for,
because a hold is what releases it,
and `hold-a-batch-until-every-named-round-has-merged` is the command the session runs once they have merged.
`--already-handled` names a round whose brief the session has already written and held:
nothing is written for it and it takes no order,
so a session that adds a brief to the file runs the command again without writing the others twice.
No day is typed into a batch list's name:
it is `batch-of-<the day the command runs on>-<the round's name>.json`,
and the held file's content is the round's name.
The provider and the model are the virtual writer's unless `--provider` names another.

```text
a-round: prompt /home/a/temp/agent/pi-runs/a-round-prompt.md, batch list /home/a/temp/agent/pi-runs/batch-of-2026-12-04-a-round.json, held at order 98 as 98-a-round
b-round: prompt /home/a/temp/agent/pi-runs/b-round-prompt.md, batch list /home/a/temp/agent/pi-runs/batch-of-2026-12-04-b-round.json, written and not held: it waits for a-round
c-round: prompt /home/a/temp/agent/pi-runs/c-round-prompt.md, batch list /home/a/temp/agent/pi-runs/batch-of-2026-12-04-c-round.json, held at order 99 as 99-c-round
the next free order is 100
```

Those four lines are one run's own of 2026-12-04,
with the round's scratch folder written as `/home/a/temp/agent`.

A prompt and a batch list are written under a dotted name and renamed into place,
as `write-a-prompt-and-its-batch-entry-from-a-frame` writes them,
and a held file is written the same way by `holdBatch`.
The session's further policies about a brief's wording stay the session's own:
they are a judgement about prose,
and this command is not their owner.
````

The section is rendered once with `pandoc --from=gfm --to=html5` and read:
`keep/the-rendered-markdown/readme-2026-12-04.html` in the round's scratch folder,
83 rendered lines of that section,
whose last ones read `... they are a judgement about prose, and this command is not their owner.`
This report is rendered the same way,
into `keep/the-rendered-markdown/the-report-2026-12-04.html`,
and read there.

## 9. The package's three tasks and their exit statuses

Run on the tree the second merge of `origin/main` left (`38995280a9`,
over `main` at `73c37d73db`),
each in its own `systemd-run --user --scope --slice=agent-work.slice`:

- `mise run //package/pi-shared/subagent-driver:lint:types`:
  exit 0 (`lint-types-final-2026-12-04.log` in the round's scratch folder).
- `mise run //package/pi-shared/subagent-driver:lint:oxlint`:
  exit 0 (`lint-oxlint-final-2026-12-04.log`);
  `format:oxlint` was run while the work was written,
  and ended `0 warnings and 0 errors` (`format-oxlint-6.log`).
- `mise run //package/pi-shared/subagent-driver:test:unit`,
  the whole suite:
  exit 0,
  `Finished in 353.35s`,
  no `FAIL` line (`keep/test-unit-whole-suite-final-2026-12-04.log`).

The suite before it,
run on the tree the first merge left (`2d0aa972b3`),
was also green in `352.46s`
(`keep/test-unit-whole-suite-after-merge-2026-12-04.log`).
The tests were run after each merge,
not only before the first of them.

## 10. Each new test file run alone

Each of the six files was run alone through `mise run //package/pi-shared/subagent-driver:test:unit -- <file>`,
and each is green alone (its log is `keep/test-alone-<file>-2026-12-04.log` in the round's scratch folder):

- `src/values-a-brief-carries.unit.test.ts`:
  exit 0,
  `Finished in 10.17s`.
- `src/lines-a-refused-brief-gets.unit.test.ts`:
  exit 0,
  `Finished in 9.77s`.
- `src/checks-of-a-file-of-briefs.unit.test.ts`:
  exit 0,
  `Finished in 11.86s`.
- `src/two-briefs-that-name-one-file.unit.test.ts`:
  exit 0,
  `Finished in 11.05s`.
- `src/a-briefs-file-becomes-prompts-and-batches.unit.test.ts`:
  exit 0,
  `Finished in 12.15s`.
- `src/write-the-prompts-and-batches-of-a-file-of-briefs.unit.test.ts`:
  exit 0,
  `Finished in 11.43s`.

`src/a-file-of-briefs-fixture.ts` holds the folder and the briefs-file writer the command's tests share;
it has no test file of its own,
and it is not a test file by its name.

## 11. The lines added and removed

By `git show --numstat` over this round's four commits (`dec85784e3`,
`0045f7e78e`,
`73d8e543d6`,
`38a128dba3`),
summed by a command rather than by hand:

- outside test files:
  **+2047 -60**
- test files (`*.unit.test.ts`):
  +1819 -0
- the fixture `src/a-file-of-briefs-fixture.ts`:
  +152 -0

The files touched,
and why:

- `src/write-the-prompts-and-batches-of-a-file-of-briefs.ts` (new,
  +373 -11):
  the command.
- `src/a-briefs-file-becomes-prompts-and-batches.ts` (new,
  +408):
  what each brief becomes.
- `src/checks-of-a-file-of-briefs.ts` (new,
  +450):
  reading a brief and a whole file.
- `src/values-a-brief-carries.ts` (new,
  +273):
  the shape and one reader per value.
- `src/lines-a-refused-brief-gets.ts` (new,
  +163):
  the lines a refusal prints.
- `src/two-briefs-that-name-one-file.ts` (new,
  +76):
  the one rule that keeps two rounds off one file.
- `src/entry-of-a-rounds-batch-list.ts` (new,
  +103):
  the entry,
  moved here from the frame command.
- `src/write-a-prompt-and-its-batch-entry-from-a-frame.ts` (+39 -44):
  calls the moved building,
  and reads its branch once.
- `src/index-of-the-round-tools.ts` (+45 -3):
  the new exports,
  each where its module's name sorts among its neighbours.
- `package/pi-shared/subagent-driver/README.md` (+113 -2):
  the command's section,
  and the captures its two examples quote.
- `package/pi-shared/subagent-driver/mise.toml` (+4):
  the package's task for the command,
  beside the task of the frame command.
- six `*.unit.test.ts` files (+1819) and `src/a-file-of-briefs-fixture.ts` (+152).
- this report,
  `doc/the-round-that-turns-a-file-of-briefs-into-prompts-batches-and-held-files-2026-12-04.md`,
  which is outside the counts above because they are of the commits before it.

## 11b. Each commit of the round

The list is the round's commits up to the one that wrote it;
every commit after it touches this report alone.

- `dec85784e3`:
  the modules of the reading,
  the checks and the plan,
  the entry moved out of the frame command,
  and the exports.
- `0045f7e78e`:
  the tests,
  and the control,
  committed red with the command making no check yet.
- `73d8e543d6`:
  the command calls the check,
  and the control turns green.
- `38a128dba3`:
  the README's section and the package's task.
- `92a29687d0`:
  the README's two examples are one run's own lines.
- `2d0aa972b3`:
  the first merge of `origin/main`.
- `3f07b556ed`:
  this report.
- `38995280a9`:
  the second merge of `origin/main`.
- `33604c0fad`:
  this report names that merge and the checks run on it.
- `3da997515e`:
  this report points at the rendered files it read.

## 12. Which commit of `main` the work rests on

`9d4668d8057a092f69a000006a174f83654ef509`,
the commit the worktree was made from.
Two merges of `origin/main` followed:
`2d0aa972b3`,
over `main` at `213af73ce335ddc2e6a42730ec0249bfe6a0d04c`,
and `38995280a9`,
over `main` at `73c37d73dbee1b40b8366c08890f4cdbf13b2188`,
which is the tree the last checks ran on.
Both merges left every list
both branches added to with both sides' entries:
`src/index-of-the-round-tools.ts`,
`README.md` and `mise.toml` merged without
a conflict,
and the section and the task still stand in their places.

## 13. What was not verified, and why

- No round was started from the prompts and batches this command writes,
  and no held file it wrote was taken by the starter:
  that is another writer's machine and another round's work,
  and this brief starts no round.
- The held file's content is the round's name,
  which is what `hold-a-batch-until-every-named-round-has-merged` takes as
  `--batch`.
  The launcher `start-batches-in-turn-and-say-which-rounds-did-not-start` builds a batch list's path with a day
  typed into the code,
  `2026-11-29` (`src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts:436`,
  `batch-of-2026-11-29-${batch}.json`),
  so a batch list this command writes on any other day cannot be found by that launcher.
  This is no defect of this command and no file this brief lets this round touch;
  it is named here for the session to size.
- The command was not run through `mise run //package/pi-shared/subagent-driver:write-the-prompts-and-batches-of-a-file-of-briefs`:
  the captures were taken by running the command's own file with `node`,
  which is what the task runs.
  The task is added and
  named in `README.md`,
  and the package's own task-name test (`tasks-hand-every-word-to-their-command.unit.test.ts`) is green.
- `monochromatic-lint` on `package/pi-shared/subagent-driver/README.md` exits 1 with three errors of
  `markdown/semantic-line-breaks` at lines 2550 and 2575 and 43 warnings,
  all of them on lines this round did not write:
  `git blame` names commit `05eeb28630` for those lines,
  which arrived in the merge of `origin/main`.
  This brief forbids
  rewriting a line another brief of the seven wrote,
  so they are named and left.
  No finding stands on a line this round wrote.

## 14. What this round chose that its brief did not decide

- The command's name,
  `write-the-prompts-and-batches-of-a-file-of-briefs`,
  and its option names:
  `--briefs`,
  `--first-order`,
  `--waiting-folder`,
  `--frame-for-a-driver-host-round`,
  `--already-handled`,
  `--runs-folder`,
  `--provider` and `--model`.
- `--waiting-folder` is required always,
  even for a file whose every brief waits,
  because the queue is where a brief that
  waits on nothing goes and a command that guessed a queue would be guessing about the session's own folder.
- A refusal is printed on standard error and the command exits 1;
  the lines of the briefs that passed are not printed,
  because nothing was written for them either.
- Two briefs of one name are refused:
  this is the one check beyond the brief's list,
  and it is the shape of the file's own
  rule,
  since two briefs of one name would write one prompt twice.
- A brief the session has already handled is written by nothing at all:
  its line says so and it takes no order,
  which is what
  makes a second run of the command on a grown file safe.
- The day in a batch list's name is read from the clock (`new Date().toISOString().slice(0, 10)`) and is not an option.
- `--provider` and `--model` are offered although the brief asks only that the entry name the package's own writer by
  default:
  the session may want another lane,
  and the frame command already offers the two.

## 15. That nothing of the round is left

Every command this round started ran in its own `systemd-run --user --scope --slice=agent-work.slice` and ended with it:
`systemctl --user --no-ask-password list-units 'run-p*' --all` names none of this round's scope names.
No unit,
service,
container or guest was started,
and none of another round's was touched.
No editor,
no install,
no `sudo`,
no service manager and no provider API was asked for anything.
The only processes this round left running are the run itself:
its driver,
its launcher and its Pi,
which the driver started
before this session and owns.
