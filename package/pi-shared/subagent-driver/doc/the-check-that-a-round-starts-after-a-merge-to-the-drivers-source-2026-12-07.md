# The round that puts a check of a start after a merge to the driver's source

The report of one round of this package.
It adds the command a merge owner runs after a merge to `src/` in place of the fifteen-minute watch,
and it answers issue 6747's second incident with a check that refuses it.
The page is kept here because the logic and the sentences it records live in the code and the README,
not in any folder under `~/temp/agent`.

**UNAPPROVED AND NON-FINAL.**
The owner declares completion.
What was done and checked is below;
what is open is section 8.

The worktree is
`/home/user/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-a-merge-to-the-driver-is-checked-by-one-start-against-a-stand-in-pi`,
and the branch carries the same name.
It was made from `main` at `78bc14069b`,
whose commit time is `2026-12-07T11:29:13-05:00`,
and `origin/main` still named that commit when the round ended,
so the branch carries no merge of it.

## 1. The state the round found, and the search

Every start runs the driver from the checkout's working tree:

- `src/start-pi-run-in-a-worktree.ts:399` to `:402` hands the unit the entry beside the launcher,
  which is `drive-pi-subagent` in the folder the launcher's own module sits in.
- `src/unit-command-of-a-run.ts:191` to `:193` makes that entry one word of the unit's command,
  after the node `mise` names and before every option of the run.
- `src/sibling-command-entry.ts:70` is the lookup itself:
  the TypeScript source when the package runs from a checkout,
  the built file when it is installed.

At the round's base,
`rg --line-number 'stand-in-pi-for-tests|drive-pi-subagent' package/pi-shared/subagent-driver/src --glob '!*.unit.test.ts'`
answered with seven lines:

```text
src/main-checkout-guard-words.ts:101:      `this Pi loads the main-checkout guard, which only a run started by this package's driver is given, and ${MAIN_CHECKOUT_GUARD_VARIABLE} names nothing, so there are no folders to guard. Start the run with \`drive-pi-subagent\`, or load Pi without this extension.`,
src/index.ts:2: Library surface of the Pi subagent driver. The bin is `drive-pi-subagent.ts`.
src/drive-pi-subagent.ts:3: `drive-pi-subagent`: runs one Pi agent unattended over RPC. See `README.md` for the options and the files a run writes.
src/parse-driver-options.ts:29:  'drive-pi-subagent --run-folder=<folder> --working-folder=<folder> --prompt-file=<file> --provider=<name> --model=<name> --wall-seconds=<n> --turn-cap=<n> [--scratch-folder=<folder>] [--idle-seconds=<n>] [--session=<file>] [--retry-cap=<n>] [--retry-base-seconds=<n>] [--start-pause-seconds=<n>] [--pi-argument=<word>]...';
src/unit-command-of-a-run.ts:168: const command = unitCommandOf({ runName: 'copy-route', cpuPercent: 800, memory: '12G', taskCount: 3_000, wallSeconds: 7_200, pathOfMiseEnvironment: '/bin', home: '/home/a', node: '/bin/node', driverEntry: '/pkg/src/drive-pi-subagent.ts', runFolder: '/runs/copy-route-4', workingFolder: '/repo/.claude/worktrees/pi-copy-route', promptFile: '/runs/copy-route-prompt.md', scratchFolder: '/home/a/temp/agent/copy-route-scratch', provider: 'neuralwatt', model: 'deepseek-v4.1-flash', idleSeconds: 120, turnCap: 400, },);
src/sibling-command-entry.ts:36: const there = await isThere('/pkg/src/drive-pi-subagent.ts',);
src/start-pi-run-in-a-worktree.ts:401:    command: 'drive-pi-subagent',
```

No non-test file of this package names `stand-in-pi-for-tests`,
and the only non-test line that hands the driver its own name is the launcher's.
Nothing here starts the launcher and the driver on one run folder of the check's own:
the pool gate starts the launcher as a real run,
with a real unit and the machine's real runs folder,
which is no check of a start and runs nothing between a merge and the next start.
The launcher reached by the package's tests is a stand-in `systemd-run` that writes what a driver writes,
not the driver (`src/start-pi-run-in-a-worktree.unit.test.ts`,
"the unit manager,
which writes the words it was asked with").

## 2. What the check runs, and what it refuses

`src/check-a-start-after-a-merge-to-the-drivers-source.ts` is the command,
`mise run //package/pi-shared/subagent-driver:check-a-start-after-a-merge-to-the-drivers-source` the one line a merge owner runs.

It makes one folder under `${HOME}/temp/agent` named `check-a-start-after-a-merge-to-the-drivers-source-<stamp>`,
and inside it:

- `repository/`,
  a real throwaway repository with one commit on `main`,
  made with `git init`,
  `git add` and a commit that names its paths,
  so this repository's wrapper lets it through;
- `runs/`,
  the runs folder of the check's own,
  which holds the run folder and nothing of this machine's;
- `home/`,
  the home the run gets,
  whose `temp/agent` holds the run's scratch folder and whose settings name nothing;
- `bin/`,
  the stand-in programs:
  `mise`,
  `systemctl`,
  `systemd-run`,
  `pi`,
  and the stand-in Pi they start;
- `prompt.md`,
  the run's one-line brief;
- `launcher.log`,
  the launcher's own output on both streams,
  which a refusal of a missing folder quotes.

The launcher is started as this package's task starts it,
`node src/start-pi-run-in-a-worktree.ts` through the same node,
with `--branch=none` so no worktree is made and the throwaway repository itself is the run's working folder,
with `--provider=opencode-go --model=deepseek-v4.1-flash` so the pool gate keeps a pair that takes runs and reads no flex lane,
and with an environment the launcher builds from this command's own,
with `DBUS_SESSION_BUS_ADDRESS` deleted from the check's process before anything starts.
Every command of this package merges its own environment over this process's,
so the deletion reaches the launcher,
the driver the stand-in `systemd-run` runs,
and the stand-in Pi:
no program of the check is handed this machine's session bus,
which is what a program reaches a user manager through.

The stand-in `systemd-run` runs the last words of the unit's command in the check's own process tree,
so the driver really runs,
really starts Pi,
and really writes the run folder.
The unit inherits the words `--setenv=PATH` and `--setenv=HOME` name,
and one seam beside them:
`PI_RUNS_START_UP_ANSWER_MILLISECONDS` from the check's own environment,
which this package's tests use and which no launcher of a real run sets,
so `--never-answers` is refused inside the check's own bound instead of after the shipped two minutes per answer.
The stand-in `systemctl` names no unit of this machine:
`LoadState` is `not-found`,
`is-active` is `inactive`,
and a listing is empty.

The decision is `src/deciding-whether-a-round-started.ts`,
whose sentences are in `src/what-a-run-folder-without-a-turn-holds.ts`.
It reads,
in this order,
and passes only when Pi took a turn:

- `summary.json`:
  a summary whose `endReason` is one of `pi-exited-before-prompt`,
  `prompt-rejected`,
  `compaction-failed` or `masking-not-armed` names a start that never took the prompt,
  and one whose turn count is zero names no turn:
  each is refused naming the summary and what it held,
  with the first line of `start-ended-without-a-run.txt` when that is there;
- `feed.jsonl`,
  when there is no summary:
  a `turn_start` record passes,
  and a feed holding records and no turn is refused naming the feed and the kinds it held;
- neither,
  which is the state the second incident left:
  the refusal names the folder,
  the entries it holds,
  and the note it read with the line that note held;
- a folder that is not there at all:
  the refusal names it and quotes the launcher's own last line.

## 3. The control, red before the command existed and green after

`src/checking-whether-a-round-started.unit.test.ts` is the control over that decision,
with seven arms written as run folders of the test's own:
a summary over one turn passes,
a feed holding a `turn_start` passes,
a folder holding only `pi-plugins-refresh.txt` is refused naming the note and its line,
a summary of `pi-exited-before-prompt` is refused naming the summary and the reason,
a summary of `idle` over zero turns is refused,
a feed of records and no turn is refused naming the kinds,
and a folder the launcher never made is refused naming it and the launcher's last line.

The red run is the commit `3f30f9a71b`,
whose test was committed before anything exported the verdict,
and its log ends:

```text
SyntaxError: The requested module '../dist/final/node/index.mjs' does not provide an export named 'verdictOfARunFolder'
Error: test files failed: .../src/checking-whether-a-round-started.unit.test.ts
```

The green run,
on the commit that carries the command,
ends:

```text
[info] [2026-12-07T17:15:23.041Z] [a run folder a check of a start reads] [PASS] passes a folder whose summary counts a turn of Pi's, naming the summary and what it held, passes a folder whose feed holds a turn and no summary, naming the feed and the turn it held, refuses a folder holding only the launcher's note, naming the note and the line it held, refuses a summary whose end reason names a failed start, naming the summary and the reason it held, refuses a summary that names no turn even when its reason is one a run ends on its own terms with, refuses a feed that holds records and no turn, naming the feed and the records it held, refuses a run folder the launcher never made, naming the folder and the launcher's own last line (11ms)
Finished in 10.76s
```

Both logs are kept under `keep/` of the round's scratch folder with their own names.

## 4. The real command, once passing and once refused

The passing run on the branch tip printed its clock as `2026-12-07T12:58:40-0500`,
read the run folder's `summary.json` as `endReason "idle" over 1 turn(s)`,
and ended with status 0 after `2.2 s`.
An earlier passing run,
before the session bus was deleted from the check's own process,
printed `2026-12-07T12:44:41-0500` and the same `2.2 s`;
the first passing run,
on the commit that carried the command,
printed `2026-12-07T12:15:59-0500`.
The lines below are the tip's,
with the check's own folder written as `<check>`:

```text
the-start-after-a-merge: the launcher ended with status 0 after 2.2 s
a round started: <check>/runs/the-start-after-a-merge-1/summary.json holds endReason "idle" over 1 turn(s), so Pi took a turn and this round started
the scratch folder <check> was removed
```

The refusal against a stand-in Pi that never answers ran on the branch tip and printed its clock as `2026-12-07T12:58:46-0500`,
its launcher ended with status 1 after `10.3 s`.
An earlier refusal printed `2026-12-07T12:45:19-0500` and `10.3 s`,
and the first one,
on the commit that carried the command,
`2026-12-07T12:16:33-0500` and `11.3 s`.
The tip's verdict was
(the paths are written as `<check>` here,
and the start's own line is left out of the middle of the first sentence,
which the log holds whole):

```text
no round started: <check>/runs/the-start-after-a-merge-1/summary.json holds endReason "prompt-rejected" over 0 turn(s), which names a start that never took the prompt, so no round started. The line the start left says: <the line the start left, quoted whole in the log>
the scratch folder <check> is kept, with the run folder <check>/runs/the-start-after-a-merge-1 and the launcher's own output <check>/launcher.log
```

The task exits non-zero there,
which is what a merge owner reads as "do not go on".
Both logs are kept under `keep/` of the round's scratch folder with their own names.

## 5. What a start after a merge still costs, with the check in place

- The check itself is 2.2 seconds of wall clock when a round starts,
  against the quarter of an hour the second incident of 2026-11-30 stood before anybody read its note
  (`gh issue view 6747 --comments`,
  the correction:
  the note at 08:09:05 and the refusals seen at 08:23:49).
- It covers the driver's own start only.
  The stand-ins for Pi,
  `mise` and the manager answer in the shapes this package's tests hand the driver,
  so a real Pi that answers differently is the first real run's to show;
  the worktree add,
  the refresh of Pi's built plugin files,
  and the batch's own check of the driver's built files are not exercised.
- Nothing runs it by itself.
  A merge that lands outside such a run is caught by the next real start,
  exactly as before;
  what the check changes is that the merge owner has one line to run,
  and that the second incident's state is refused by it in a test.
- The habit the handover describes is unchanged in the code:
  `doc/handover/cli-git-rust-implementation.md` still says the merge owner watches for fifteen minutes,
  and this round did not edit a handover to say otherwise (the brief forbids it).
  What the README now says is that this command is the check the merge owner runs in place of that watch.

## 6. Checks

Each ran once,
in its own `systemd-run --user --scope --slice=agent-work.slice`,
with its own bound.

- `mise run //package/pi-shared/subagent-driver:lint:types` exited 0.
- `mise run //package/pi-shared/subagent-driver:lint:oxlint` exited 0 with `Found 0 warnings and 0 errors.`
  over `534 files`.
- `mise run //package/pi-shared/subagent-driver:test:unit` exited 0 over the package's whole unit suite:
  `486` lines carry `[PASS]`,
  no line carries `[FAIL]`,
  and it ends `Finished in 488.49s`.
  It ran last,
  after the session bus was deleted from the check's own process;
  the run before it,
  after the control's last change,
  ended `Finished in 485.49s` with the same counts.
  The control's own suite is the line `[a run folder a check of a start reads] [PASS] ...`,
  quoted in section 3.
- The control's red and green runs are section 3's.
- The command's own two arms are section 4's.
- `monochromatic-lint`,
  from the worktree's root,
  over every file this round changed:
  its first run reported `141` findings,
  all of them the two semantic-line-break rules on the README's new section and this page,
  and `monochromatic-lint --fix` plus a handful of line joins by hand cleared them.
  The last run names 43 findings,
  each a `markdown/semantic-line-breaks-at-no-boundary` warning in a README paragraph older than this round,
  and none on a line this round wrote.
- `pandoc --from=gfm --to=html5` rendered this page and the README's whole file,
  and the new section and this page were read after the render.

Runs that failed on the way,
each with its log kept under `keep/` of the round's scratch folder:

- the control before the verdict existed (`SyntaxError`,
  section 3);
- `lint:types` on the first draft,
  with two errors
  (`exactOptionalPropertyTypes` on the launcher-output option,
  and a constant removed from the module that still used it);
- `lint:oxlint` five times on the drafts,
  for rules named in its own output:
  TSDoc tag spacing and asterisk prefixes,
  chains and call arguments on their own lines,
  a magic number,
  two nullish unions,
  an unbound `catch`,
  a `let` at a function body's root,
  and a destructured-parameter rule;
- the command started once before `startedAt` was restored to its module (`ReferenceError: startedAt is not defined`);
- the refusal arm once before the start-up bound was handed through the stand-in `systemd-run`,
  which took `66.7 s` and ended `wall-clock` instead of `prompt-rejected`.

## 7. What was chosen that the brief left open

- One arm in the command,
  `--never-answers`,
  rather than a second command:
  the refusal a merge owner must see is the same command's,
  and the arm is what a change to the check is tried against.
- The stand-in Pi is the check's own,
  written into the scratch folder,
  rather than the package's test stand-in.
  The package's stand-in against Pi's protocol carries every scenario the unit tests need,
  and it reads a module of `dist`,
  so a check that started it would test the build and not the working tree.
  The check's stand-in is about 200 code lines and writes only the records one turn needs.
- `--keep` on a passing check:
  a refusal keeps its folder without asking,
  and a person who wants the passing run's files asks.
- The check resolves the launcher and its stand-in Pi through `siblingCommandEntry`,
  so the task's `node src/...` and the built `bin` both find an entry beside themselves.
- The stand-in `systemd-run` hands the start-up bound through to the driver.
  The way not taken is leaving it out:
  that reads as a real unit reads,
  and it cost the full wall clock (`66.7 s`) and a `wall-clock` summary instead of a `prompt-rejected` one.
  The cost of taking it is one sentence in the code saying which variable it is and that no real launcher sets it.

## 8. What is open

- The owner's decision on issue 6747 is answered by this command only if the owner accepts a check a person runs.
  Nothing schedules it,
  and this round did not build a hook,
  a unit or a workflow for it.
- The second incident's state is refused by the control's own arm and by the decision's code,
  not by a full end-to-end reproduction:
  the launcher in this round's own run does not write a note the driver refuses,
  because the defect that made it do so is fixed.
  A reproduction would have to plant the note in a run folder between the launcher and the driver,
  which is more machinery than the state's refusal needs.
- The check starts a fixed provider and model (`opencode-go`,
  `deepseek-v4.1-flash`) whose shipped limit takes runs.
  It therefore says nothing about a pool that is closed on the day a merge owner runs it.
- `verdictOfARunFolder` reads `summary.json` and `feed.jsonl` by name.
  The two names are this package's own,
  and a rename moves the reader with the writers (the test imports the exported name).
