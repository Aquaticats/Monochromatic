# One start path for Pi runs

The tasks of this plan are done on 2026-12-23.

The owner,
2026-12-23:
"This is a good opportunity to de-dup start paths too."
This map and its proposal were written by one Pi agent on the same day and read by the coordinating session,
which takes the order of tasks as it stands.
The missing flag it found in the pool gate and in the retrying start was real:
both commands refused `--no-enforce-task-time-limit`,
although the refusal behind them names it.
It is repaired,
and a test sends a batch entry through every command between the list and the launcher.
Line numbers are those of 2026-12-23T03:03-05:00.

Read-only map of `package/pi-shared/subagent-driver` as it stands in this checkout,
made 2026-12-23T02:59:46-05:00.
It includes the uncommitted work on `src/the-time-limit-of-one-task.ts` and its callers,
read as it stood.
No repository file was changed and no Pi run was started.
Every path is relative to the repository root.

## 1. Every path that starts a Pi run

The paths are listed from the bottom (what a run's process is) upward (what starts that).
Each entry says who uses it and what it adds over the path below it.

### 1.1 `pi` itself

- `package/pi-shared/subagent-driver/src/connection-to-pi.ts:105-124` spawns `pi`
  with the words of `package/pi-shared/subagent-driver/src/pi-command-line-of-a-run.ts:45-59`
  (`--mode rpc`,
  masking extension,
  main-checkout guard,
  ended-command notice,
  `--provider`,
  `--model`,
  optional `--session`,
  then `--pi-argument` words).
  It is the only place in the repository that starts the `pi` program for a run,
  and its only caller is `package/pi-shared/subagent-driver/src/starts-of-a-run.ts:233-279`.
- `package/pi-shared/subagent-driver/src/pi-start-check.ts:238-247` runs `pi --help`
  (`words: [PI_START_CHECK_WORD]`).
  This is a probe,
  not a run:
  it starts no agent and carries none of a run's settings.
  It is called from `package/pi-shared/subagent-driver/src/checks-before-a-start.ts:488`,
  which `package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts:264` runs before anything is made.

### 1.2 `drive-pi-subagent`

- `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:232-272` (`unitCommandOf`)
  builds the `systemd-run --user` unit whose program is `node <driver entry>` with the driver's options.
  It adds over the bare driver:
  `--slice=agent-work.slice` (:235),
  `--unit=pi-<name>.service` (:237),
  `--collect`,
  `--expand-environment=no` (:242),
  `RuntimeMaxSec` = wall plus grace (`:243`,
  `runtimeMaxSecondsOf` :208-210,
  `UNIT_GRACE_SECONDS` :38),
  `MemoryMax`,
  `MemorySwapMax` (`swapCapOf` :79),
  `CPUQuota`,
  `TasksMax`,
  `IOWeight`,
  `OOMPolicy` (:245-250),
  `ReadOnlyPaths=`/`ReadWritePaths=` (:251),
  `--setenv` words for `PATH`,
  `HOME`,
  optional `PI_RUNS_POOL_LIMITS` and optional `XDG_RUNTIME_DIR` (:252-257),
  then `--run-folder=` through `--session=` (:259-271).
  The driver entry is found at `package/pi-shared/subagent-driver/src/unit-request-of-a-start.ts:155-158`;
  the request is built at `unit-request-of-a-start.ts:128-170` and run at
  `package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts:405-423`
  (`runUnitOf` :313-322 adds the manager-socket check for `XDG_RUNTIME_DIR`).
- `.agents/skills/pi-as-subagent/SKILL.md:385-398` (same text in `.claude/skills/pi-as-subagent/SKILL.md`)
  is a `systemd-run --user --wait --pipe` call written out by hand for a person or an agent.
  It adds nothing over the path below:
  it has no worktree,
  no `--scratch-folder`,
  no `ReadOnlyPaths`,
  no pool placement,
  no preflight checks,
  no turn-cap sizing,
  and its own numbers in the words (`RuntimeMaxSec=2500`,
  `MemoryMax=3G`,
  `CPUQuota=200%`,
  `TasksMax=300`,
  `IOWeight=1`,
  `--wall-seconds=2400`).

### 1.3 `start-pi-run-in-a-worktree`

This is the command that makes the worktree and scratch folder,
runs the preflight checks,
starts the driver's unit,
waits for it,
wakes a run whose work outlived its turn,
clears the scratch folder and removes the worktree.
Paths that start it:

- `package/pi-shared/subagent-driver/src/start-pi-run-when-a-pool-has-room.ts:256-271`
  resolves the launcher entry and runs it with the gate's words (`outcome.arguments.words`).
  It adds over the launcher:
  counting the runs going (`src/pool-gate.ts:318-447`),
  choosing the pool (`poolChoiceFor` :109-190),
  `--counts-only` (:337-342),
  and `src/launcher-arguments.ts:95-177` which rewrites `--session-of=` to `--session=`,
  replaces or appends provider,
  model and runs folder,
  rewrites `--wall=` for a moved pool,
  and appends `--no-enforce-task-time-limit` when a pool's wall factor pushes the wall above the limit (:161-170).
- `package/pi-shared/subagent-driver/src/retry-pi-run-start-until-a-pool-has-room.ts:70-73, 87-112`
  asks that gate again and again while it answers `NO_SLOT_EXIT_STATUS` (`src/pool-gate.ts:50`).
  It adds over the gate only the wait and the `WAITING:` line (`src/retry-start.ts:100-170, 294-323`).
- `package/pi-shared/subagent-driver/src/start-through-the-retrying-start.ts:29-33, 52-134`
  resolves the retrying start and spawns it with `process.execPath`,
  keeping both streams into one line per start.
  Its callers are `src/start-pi-runs-from-a-batch-list.ts:59, 98-109`
  and `src/start-reviews-of-finished-branches.ts:86, 183-212`.
- `package/pi-shared/subagent-driver/src/start-a-batch-in-its-own-unit.ts:175-208`
  builds a `systemd-run --user` unit named `launch-<the list's name>`
  (`src/batch-run-as-a-unit.ts:194-225`,
  name :130-139,
  caps :26-53) that runs `node <start-pi-runs-from-a-batch-list entry> --batch-file=... --deadline-seconds=...`.
  It adds over the batch list:
  a unit that outlives the caller,
  its own caps,
  and output appended to `<list>.out`.
- `package/pi-shared/subagent-driver/src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts:293-296, 377-390`
  runs `start-a-batch-in-its-own-unit` once per `--batch`,
  after waiting for no `git worktree add` in flight
  and for room under a cap (`src/a-batch-started-in-turn.ts`).
  It adds the room wait and the report of which rounds did not start.
- `package/pi-shared/subagent-driver/src/start-held-batches-at-the-writers-pace.ts:493-506`,
  `src/start-each-waiting-brief-the-moment-a-place-frees.ts` (through
  `src/filling-a-waiting-briefs-queue.ts:321-329` and `src/reading-and-starting-the-waiting-briefs.ts:148-195`),
  and `src/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.ts`
  (through `src/the-commands-a-pass-of-the-resume-loop-starts.ts:246-260`)
  all start the program named by `--launcher=<file>`.
  The option is required (`src/parse-waiting-brief-filling-options.ts:151-160`,
  `src/start-held-batches-at-the-writers-pace.ts:360-366`),
  and the session's recorded command lines pass the built
  `start-batches-in-turn-and-say-which-rounds-did-not-start.mjs` (`README.md:4816, 5094`).
  They add over that command:
  the queue,
  the room/gate question and the five-minute loop.
- `package/pi-shared/subagent-driver/src/send-back-an-ended-agent.ts:337-358, 363-366`
  with `src/send-back-launch-command.ts:128-204` starts a `systemd-run --user --unit=launch-<name>-<n>` unit
  whose program is the launcher with `--session`,
  `--run`,
  `--cpu-percent=400`,
  `--memory=6G`,
  `--tasks=2048`,
  `--wall=3600`,
  `--provider=rate-limit-fallback`,
  `--model=writer`,
  `--turn-cap=`,
  `--runs-folder`,
  `--checkout-folder` (`send-back-launch-command.ts:186-201`).
  It adds over the launcher:
  a wrapper unit with its own caps (`:23-38`),
  a working directory and a truncated output file.
- `package/pi-shared/subagent-driver/src/the-resume-of-a-session.ts:127-141`
  from `src/finish-a-run.ts:340-382` re-runs the same launcher with `wakeResumeWordsOf`
  (`src/wake-a-run-whose-work-outlives-its-turn.ts:143-160`:
  the same words minus `prompt`,
  `session` and `run`,
  plus `--prompt=<wake-prompt>` and `--session=<session>`) and `PI_RUN_WAKES` incremented.
- `package/pi-shared/subagent-driver/src/check-a-start-after-a-merge-to-the-drivers-source.ts:365-388`
  runs the launcher with `--branch=none` and its own `CHECK_UNIT_CAPS` (:139-144) against stand-in programs.
  It is a check,
  not a run path for a person.

What the launcher itself adds over the driver's unit is in
`start-pi-run-in-a-worktree.ts`:
pool placement for a command line naming no provider
(`src/pool-placement-of-a-worktree-launch.ts:228-374`),
the worktree (`src/worktree-of-a-run.ts:261`),
the scratch folder (`src/making-the-scratch-folder-of-a-run.ts`,
named by `src/naming-the-scratch-folder-of-a-run.ts:60-82`),
the preflight checks (`src/checks-before-a-start.ts:408`),
the session `PATH` (`src/the-session-path-of-a-start.ts:109-139`),
the `podman` hand-over wrapper on `PATH`
(`src/podman-for-a-run.ts`),
the file system properties (`src/file-system-of-a-run.ts:250`),
turn-cap sizing (`src/turn-cap-of-finished-runs.ts:283-311`),
and the after-run work
(`src/follow-the-unit-to-its-end.ts`,
`src/finish-a-run.ts`).

### 1.4 Commands that only write batch entries

These start nothing themselves;
a run they describe is started by one of the paths above.

- `package/pi-shared/subagent-driver/src/write-a-prompt-and-its-batch-entry-from-a-frame.ts:376-403`
  writes one entry through `entryOfARound` (`src/entry-of-a-rounds-batch-list.ts:80-103`),
  leaving out every limit
  the caller did not name.
- `package/pi-shared/subagent-driver/src/write-the-prompts-and-batches-of-a-file-of-briefs.ts:328-341`
  through `src/a-briefs-file-becomes-prompts-and-batches.ts:250-256`.
- `package/pi-shared/subagent-driver/src/write-a-fix-brief-for-each-review.ts:510-521`
  writes `wall: options.wallSeconds`,
  whose default is `FIX_BRIEF_WALL_SECONDS` (`src/fix-brief.ts:313`)
  read at `src/parse-fix-brief-options.ts:319-327`.
- `package/pi-shared/subagent-driver/src/resume-one-ended-round-with-a-note-from-the-session.ts:428-432`
  through `resumeEntryOf` (`src/a-resume-of-one-ended-round.ts:86-100`).
- `package/pi-shared/subagent-driver/src/the-rounds-a-provider-error-ended.ts:296-301, 452-471`
  spreads the round's own entry and sets `sessionOf`,
  through `resumeEntryOf`;
  run by `src/resume-every-round-a-provider-error-ended.ts:126-132`.

### 1.5 Other `systemd-run` builders near these paths

- `package/pi-shared/subagent-driver/src/batch-run-as-a-unit.ts:199` (the batch's own unit).
- `package/pi-shared/subagent-driver/src/send-back-launch-command.ts:166` (the send-back's launch unit).
- `package/pi-shared/subagent-driver/src/hand-a-podman-command-to-the-manager.ts:243`
  (a `--scope` for a container command inside a run,
  not a Pi run).
- The `systemd-run` scope a brief tells a run to use (`doc/...`,
  `SKILL.md`,
  `README.md` command lines).

## 2. Settings of a run: where each is decided today and after

Counting rule:
the number in a heading is the number of places named in the bullets below it.
One bullet is one place;
a coupled constant and the one line that uses it count as one,
and a caller
and its writer for one command count as one.
Tests and docs are not counted as places except the skill recipe,
because it is a start path.

### Time limit: 14 places

1. `package/pi-shared/subagent-driver/src/the-time-limit-of-one-task.ts:26,31,36,50-52,70-84,102-123,137-156`
   holds `TASK_TIME_LIMIT_SECONDS = 3_600`,
   the flag name,
   isAboveTheTaskTimeLimit,
   the refusal and the batch-entry check.
2. `package/pi-shared/subagent-driver/src/parse-driver-options.ts:272-278` checks `--wall-seconds` and reads the flag.
3. `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts:300-306` checks `--wall` and reads the flag.
4. `package/pi-shared/subagent-driver/src/batch-list.ts:288,366` refuses an entry above the limit and emits the flag.
5. `package/pi-shared/subagent-driver/src/launcher-arguments.ts:161-170` adds the flag when a pool's factor pushes a wall above it.
6. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:268` adds the flag to the driver's words and `:208-210,243`
   derives `RuntimeMaxSec` from the wall.
7. `package/pi-shared/subagent-driver/src/reviews-of-finished-branches.ts:43,217` sets `REVIEW_WALL_SECONDS`.
8. `package/pi-shared/subagent-driver/src/send-back-launch-command.ts:58,196` sets `RUN_WALL_SECONDS`.
9. `package/pi-shared/subagent-driver/src/fix-brief.ts:313` with `src/parse-fix-brief-options.ts:319-327` sets `FIX_BRIEF_WALL_SECONDS`.
10. `package/pi-shared/subagent-driver/src/write-a-prompt-and-its-batch-entry-from-a-frame.ts:394-401`
    parses `--wall` as a positive number only;
    it has no limit check and no exception field.
11. `package/pi-shared/subagent-driver/src/check-a-start-after-a-merge-to-the-drivers-source.ts:120,378` fixes `WALL_SECONDS = 60`.
12. `.agents/skills/pi-as-subagent/SKILL.md:385-398` (same in `.claude/skills/...`) types `--wall-seconds=2400` and `RuntimeMaxSec=2500`.
13. `package/pi-shared/subagent-driver/src/parse-pool-gate-options.ts:310-317` parses `--wall` with `requiredSeconds`
    and its option set at `:198-228` has no `--no-enforce-task-time-limit`.
14. `package/pi-shared/subagent-driver/src/parse-retry-start-options.ts:195-255` forwards the gate's words
    and its option set at `:200-224` has no `--no-enforce-task-time-limit`.

The repeated defaults are literal copies of the same value:
`BATCH_DEFAULT_WALL_SECONDS: number = TASK_TIME_LIMIT_SECONDS;` (`batch-list.ts:43`),
`REVIEW_WALL_SECONDS: number = TASK_TIME_LIMIT_SECONDS;` (`reviews-of-finished-branches.ts:43`),
`RUN_WALL_SECONDS: number = TASK_TIME_LIMIT_SECONDS;` (`send-back-launch-command.ts:58`),
`FIX_BRIEF_WALL_SECONDS: number = TASK_TIME_LIMIT_SECONDS;` (`fix-brief.ts:313`),
`const WALL_SECONDS = 60;` (`check-a-start-after-a-merge-to-the-drivers-source.ts:120`),
and `--wall-seconds=2400` (`SKILL.md:396`).

Gap as the checkout stands:
a batch entry with `"noEnforceTaskTimeLimit": true` makes `retryWordsOf`
emit `--no-enforce-task-time-limit` (`batch-list.ts:366`),
but the retry parser refuses that word as unknown
(`parse-retry-start-options.ts:200-224`),
and the pool gate parser does not take it either
(`parse-pool-gate-options.ts:198-228`).
The driver and the launcher accept it (`parse-driver-options.ts:225,277`,
`parse-worktree-launcher-options.ts:426,305`).
The consumer that enforces the wall is `what-a-run-settles-before-it-starts-pi.ts:147-160`.

### Turn limit: 10 places

1. `package/pi-shared/subagent-driver/src/parse-driver-options.ts:285-288` requires a positive `--turn-cap`.
2. `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts:318-321` makes `--turn-cap` optional.
3. `package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts:394-399` applies the launcher's default by calling the sizer.
4. `package/pi-shared/subagent-driver/src/turn-cap-of-finished-runs.ts:33,283-311` sizes a quarter above finished runs
   or refuses when none finished (`:306-307`).
5. `package/pi-shared/subagent-driver/src/batch-list.ts:169-184,342-374` has no turn-cap field and emits no `--turn-cap`,
   so every batch entry uses place 3 and 4.
6. `package/pi-shared/subagent-driver/src/reviews-of-finished-branches.ts:51-56,218` fixes `REVIEW_TURN_CAP`.
7. `package/pi-shared/subagent-driver/src/turn-cap-of-a-send-back.ts:298-329` sizes over seven days with fallback 400,
   called at `send-back-an-ended-agent.ts:321-324`,
   written at `send-back-launch-command.ts:199`.
8. `package/pi-shared/subagent-driver/src/check-a-start-after-a-merge-to-the-drivers-source.ts:143,379` fixes `turnCap: 10`.
9. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:270` writes `--turn-cap` to the driver.
10. `.agents/skills/pi-as-subagent/SKILL.md:377-410` tells a person to size it with `jq` and pass `--turn-cap`.

The consumer that enforces it is `src/watch-pi-run.ts:303-305` (turn count against `options.turnCap`).

### Memory: 8 places

1. `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts:292-295` requires `--memory` as text.
2. `package/pi-shared/subagent-driver/src/batch-list.ts:53,363` defaults `BATCH_DEFAULT_MEMORY = '12G'` and writes `--memory=`.
3. `package/pi-shared/subagent-driver/src/reviews-of-finished-branches.ts:215` reuses `BATCH_DEFAULT_MEMORY` and has no memory option of its own.
4. `package/pi-shared/subagent-driver/src/send-back-launch-command.ts:48,194` fixes `RUN_UNIT_MEMORY = '6G'`.
5. `package/pi-shared/subagent-driver/src/check-a-start-after-a-merge-to-the-drivers-source.ts:141,376` fixes `'1G'`.
6. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:245-246` writes `MemoryMax` and `MemorySwapMax`
   through `swapCapOf` (`:79-81`).
7. `package/pi-shared/subagent-driver/src/write-a-prompt-and-its-batch-entry-from-a-frame.ts:376-403` passes it through only when named.
8. `.agents/skills/pi-as-subagent/SKILL.md:385-386` types `MemoryMax=3G` and no `--memory` for the driver.

The repeated default is `BATCH_DEFAULT_MEMORY = '12G'` reused at `reviews-of-finished-branches.ts:215`;
`send-back` has its own `'6G'` at `send-back-launch-command.ts:48`.

### Processor share: 9 places

1. `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts:236-245,288-291` parses and checks the minimum.
2. `package/pi-shared/subagent-driver/src/minimum-cpu-percent-of-a-run.ts:38-100` holds `MINIMUM_CPU_PERCENT_OF_A_RUN`
   and both refusal sentences.
3. `package/pi-shared/subagent-driver/src/batch-list.ts:48,283-287,362` defaults `800`,
   refuses too small,
   writes `--cpu-percent=`.
4. `package/pi-shared/subagent-driver/src/reviews-of-finished-branches.ts:214` reuses `BATCH_DEFAULT_CPU_PERCENT`.
5. `package/pi-shared/subagent-driver/src/send-back-launch-command.ts:43,193` fixes `RUN_UNIT_CPU_PERCENT = 400`.
6. `package/pi-shared/subagent-driver/src/check-a-start-after-a-merge-to-the-drivers-source.ts:140,375` fixes `100`.
7. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:247` writes `CPUQuota=<n>%`.
8. `package/pi-shared/subagent-driver/src/write-a-prompt-and-its-batch-entry-from-a-frame.ts:253-270,385` checks and passes it through.
9. `.agents/skills/pi-as-subagent/SKILL.md:385` types `CPUQuota=200%`.

The repeated default is `BATCH_DEFAULT_CPU_PERCENT = 800` (`batch-list.ts:48`) reused at
`reviews-of-finished-branches.ts:214`;
the old name refusal is at `minimum-cpu-percent-of-a-run.ts:145-153`.

### Task count: 8 places

1. `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts:296-299` requires positive `--tasks`.
2. `package/pi-shared/subagent-driver/src/batch-list.ts:58,364` defaults `BATCH_DEFAULT_TASK_COUNT = 3_000` and writes `--tasks=`.
3. `package/pi-shared/subagent-driver/src/reviews-of-finished-branches.ts:216` reuses `BATCH_DEFAULT_TASK_COUNT`.
4. `package/pi-shared/subagent-driver/src/send-back-launch-command.ts:53,195` fixes `RUN_UNIT_TASK_COUNT = 2_048`.
5. `package/pi-shared/subagent-driver/src/check-a-start-after-a-merge-to-the-drivers-source.ts:142,377` fixes `100`.
6. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:249` writes `TasksMax=<n>`.
7. `package/pi-shared/subagent-driver/src/write-a-prompt-and-its-batch-entry-from-a-frame.ts:386-393` passes it through only when named.
8. `.agents/skills/pi-as-subagent/SKILL.md:385` types `TasksMax=300` and no `--tasks`.

The repeated default is `BATCH_DEFAULT_TASK_COUNT = 3_000` reused at `reviews-of-finished-branches.ts:216`.

### Provider and model: 12 places

1. `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts:312-317` defaults to
   `PROVIDER_OF_A_RUN_NAMING_NONE` and `MODEL_OF_A_RUN_NAMING_NONE` (`src/pool-limits.ts:230-236`).
2. `package/pi-shared/subagent-driver/src/parse-driver-options.ts:259-266` requires both.
3. `package/pi-shared/subagent-driver/src/pool-placement-of-a-worktree-launch.ts:228-374` places a run on a pool or virtual selection
   and multiplies the wall;
   `src/place-a-run-on-a-virtual-selection.ts` and `src/pool-of-a-run-naming-no-provider.ts` hold the two branches.
4. `package/pi-shared/subagent-driver/src/pool-gate.ts:109-190,390-446` chooses the pool before the launcher runs.
5. `package/pi-shared/subagent-driver/src/launcher-arguments.ts:120-154` rewrites or appends `--provider=` and `--model=`.
6. `package/pi-shared/subagent-driver/src/entry-of-a-rounds-batch-list.ts:84-97` defaults an entry to `VIRTUAL_WRITER`
   when no provider is named;
   `src/batch-list.ts:369-370` emits only what the entry names.
7. `package/pi-shared/subagent-driver/src/reviews-of-finished-branches.ts:219-220` writes `REVIEWING_PROVIDER` and `REVIEWING_MODEL`
   (`src/reviewer-of-a-change.ts:21,26`).
8. `package/pi-shared/subagent-driver/src/send-back-launch-command.ts:63-68,197-198` fixes `rate-limit-fallback` and `writer`.
9. `package/pi-shared/subagent-driver/src/check-a-start-after-a-merge-to-the-drivers-source.ts:382-383` fixes `OPENCODE_GO`.
10. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:263-264` writes `--provider=` and `--model=` to the driver.
11. `package/pi-shared/subagent-driver/src/pi-command-line-of-a-run.ts:50-53` writes `--provider` and `--model` to Pi.
12. `.agents/skills/pi-as-subagent/SKILL.md:347-348,389,396` says a writer names the virtual writer
    `rate-limit-fallback` / `writer`.

The two pool choices must stay one logic after the change:
a run naming a virtual selection keeps its pair
(`pool-gate.ts:118-120`,
`pool-placement-of-a-worktree-launch.ts:10-13`).

### Session: 9 places

1. `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts:311` accepts optional `--session`.
2. `package/pi-shared/subagent-driver/src/parse-driver-options.ts:238-241,267` reads optional `--session`.
3. `package/pi-shared/subagent-driver/src/parse-pool-gate-options.ts:283-303` resolves `--session-of` to a run folder.
4. `package/pi-shared/subagent-driver/src/pool-gate.ts:352-368,423-425` refuses a resume whose unit still runs
   and reads the session file;
   `src/launcher-arguments.ts:120-123` rewrites `--session-of=` into `--session=`.
5. `package/pi-shared/subagent-driver/src/batch-list.ts:144-152,371-372` accepts `session` and `sessionOf` fields and emits them.
6. `package/pi-shared/subagent-driver/src/send-back-an-ended-agent.ts:189-245` chooses the newest run's session,
   written into the launch unit at `send-back-launch-command.ts:191`.
7. `package/pi-shared/subagent-driver/src/the-resume-of-a-session.ts:89-135` reads the summary's session and passes it
   through `wakeResumeWordsOf` (`src/wake-a-run-whose-work-outlives-its-turn.ts:143-160`).
8. `package/pi-shared/subagent-driver/src/what-pi-is-handed-for-a-run.ts:90-139,248-259` masks a resumed session into a copy.
9. `package/pi-shared/subagent-driver/src/pi-command-line-of-a-run.ts:54-57` writes `--session` to Pi.

The resume writers set `sessionOf` through `src/a-resume-of-one-ended-round.ts:86-100`.
The consumer that refuses a second writer on one session is `pool-gate.ts:352-368` and
`the-rounds-a-provider-error-ended.ts:207-216`.

### Scratch folder: 9 places

1. `package/pi-shared/subagent-driver/src/naming-the-scratch-folder-of-a-run.ts:31-34` holds
   `AGENT_SCRATCH_FOLDER_PARTS = ['temp','agent']` and `:18,78-81` names `<run>-scratch`;
   `src/start-pi-run-in-a-worktree.ts:120-123` joins them to the launcher's `HOME`.
2. `package/pi-shared/subagent-driver/src/checks-before-a-start.ts:230,459` refuses a bad root or name.
3. `package/pi-shared/subagent-driver/src/making-the-scratch-folder-of-a-run.ts` makes it,
   called at `start-pi-run-in-a-worktree.ts:293-297`.
4. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:262` writes `--scratch-folder=`.
5. `package/pi-shared/subagent-driver/src/parse-driver-options.ts:163-189,255-258` accepts optional `--scratch-folder`
   and requires an absolute path when present.
6. `package/pi-shared/subagent-driver/src/supervise-pi-run.ts:130-138` writes the `scratch-folder` feed line.
7. `package/pi-shared/subagent-driver/src/scratch-folder-of-a-run.ts:129-...` clears it beside `keep/`
   at `finish-a-run.ts:404-430`.
8. `package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts:416` passes the made folder in the unit request.
9. `.agents/skills/pi-as-subagent/SKILL.md:330-345` tells a person to make one and name it in the brief;
   the manual recipe has no `--scratch-folder`.

A second folder,
the temporary folder of a run (`temporary-files-pi-wrote` and the short link),
is `package/pi-shared/subagent-driver/src/temporary-folder-of-a-run.ts` with `SCRATCH_ROOT_VARIABLE`
(`src/driver-constants.ts:84`),
which is not the agent scratch folder;
keep the two apart.

### Environment: 10 places

1. `package/pi-shared/subagent-driver/src/unit-request-of-a-start.ts:137-149` reads `PI_RUNS_POOL_LIMITS`,
   `XDG_RUNTIME_DIR` and `HOME`.
2. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:252-257` writes `--setenv` words for `PATH`,
   `HOME`,
   optional pool limits and optional runtime folder.
3. `package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts:199-202,370-374` builds the session `PATH`
   and puts the run's `podman` first.
4. `package/pi-shared/subagent-driver/src/environment-of-a-run.ts:171-238` strips credentials and desktop variables,
   adds temporary-folder variables,
   guard and stand-in variables,
   unit prefix and ended-command notice.
5. `package/pi-shared/subagent-driver/src/what-pi-is-handed-for-a-run.ts:196-243` arms secret masking and hands Pi the masking extension.
6. `package/pi-shared/subagent-driver/src/starts-of-a-run.ts:241-246` adds the nested-run variable and the secret descriptor.
7. `package/pi-shared/subagent-driver/src/batch-run-as-a-unit.ts:215-218` writes `--setenv` for the batch unit.
8. `package/pi-shared/subagent-driver/src/start-a-batch-in-its-own-unit.ts:186-193` passes session path,
   home and pool limits.
9. `package/pi-shared/subagent-driver/src/send-back-launch-command.ts:184-185` writes `--setenv=PATH` and `--setenv=HOME` for the launch unit.
10. `package/pi-shared/subagent-driver/src/the-resume-of-a-session.ts:137-140` adds `PI_RUN_WAKES` when it starts the launcher again.

### Slice and unit name: 13 places

1. `package/pi-shared/subagent-driver/src/agent-work-slice.ts:16` holds `AGENT_WORK_SLICE = 'agent-work.slice'`.
2. `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:235,237` writes `--slice=` and `--unit=` for a run.
3. `package/pi-shared/subagent-driver/src/running-pi-units.ts:109-125` computes `pi-<name>.service`.
4. `package/pi-shared/subagent-driver/src/batch-run-as-a-unit.ts:202-203,130-139` writes `--slice=` and `launch-<list>`.
5. `package/pi-shared/subagent-driver/src/send-back-launch-command.ts:169-175,84-92` writes `--unit=launch-<name>-<n>` and `--slice=agent-work.slice`.
6. `package/pi-shared/subagent-driver/src/follow-the-unit-to-its-end.ts:107,125,128` uses `unitNameOfGiven`.
7. `package/pi-shared/subagent-driver/src/checks-before-a-start.ts:186` uses `unitNameOfGiven`.
8. `package/pi-shared/subagent-driver/src/containers-of-a-run-that-ended.ts:222` uses `unitNameOfGiven`.
9. `package/pi-shared/subagent-driver/src/resume-one-ended-round-with-a-note-from-the-session.ts:349` spells `pi-${entry.name}.service` by hand.
10. `package/pi-shared/subagent-driver/src/remove-finished-worktrees.ts:297` spells `pi-${name}.service` by hand.
11. `package/pi-shared/subagent-driver/src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts:402` builds `pi-${name}.service` by hand.
12. `package/pi-shared/subagent-driver/src/the-run-unit-of-a-hand-over.ts:28,33,60-62` and `src/environment-of-a-run.ts:120-138` recognize or derive the `pi-` prefix.
13. `.agents/skills/pi-as-subagent/SKILL.md:385` types `--unit=pi-<task>`.

The batch unit and send-back launch unit must keep their `launch-` names:
`batch-run-as-a-unit.ts:5-7,56` and `send-back-launch-command.ts:84-92` say the slot count reads every `pi-*` unit as a run.

### Worktree: 10 places

1. `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts:48,53-61,351-363` holds
   `NO_WORKTREE_BRANCH = 'none'`,
   `WORKTREE_PREFIX = 'pi-'` and `worktreeFolderOf`.
2. `package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts:142,179-184,299-331,336-349`
   decides `readOnlyInMain`,
   the path,
   makes the worktree and checks it still stands.
3. `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:261` makes it with Git;
   `src/finish-a-run.ts:502` removes it.
4. `package/pi-shared/subagent-driver/src/worktree-of-an-ended-agent.ts:23-28,49-61` builds the same path
   for send-back with its own `WORKTREES_FOLDER` and `RUN_WORKTREE_PREFIX`.
5. `package/pi-shared/subagent-driver/src/frames-of-a-round.ts:129-142` builds the same path again as `worktreeOfARound`.
6. `package/pi-shared/subagent-driver/src/fix-brief.ts:205` writes that path into a fix brief.
7. `package/pi-shared/subagent-driver/src/file-system-of-a-run.ts:250` grants the worktree as writable inside the read-only checkout.
8. `package/pi-shared/subagent-driver/src/send-back-an-ended-agent.ts:280-285` ensures the worktree before the launch unit.
9. `package/pi-shared/subagent-driver/src/check-a-start-after-a-merge-to-the-drivers-source.ts:373` fixes `--branch=none`.
10. `.agents/skills/pi-as-subagent/SKILL.md:332-340` tells a person to run
    `git worktree add -b <branch> .claude/worktrees/<name> main` by hand.

### What one place decides after the proposal

All eleven settings are decided in one module,
`run-settings-of-one-run.ts` (the name its existing unit test
`src/run-settings-of-one-run.unit.test.ts` already uses):
one typed input,
one `normalise` step for defaults and checks,
one serializer to launcher argv and to
driver argv,
and one call to the unit builder in `unit-command-of-a-run.ts`.
The other sites keep only what they alone must do:
the driver parses its own process argv into the same
typed settings when started by hand;
the launcher performs the worktree,
scratch and wait;
batch writers copy the caller's fields;
the scheduler commands choose which run and when.

## 3. One proposal

### The single place

Put the single start path in the package's existing starting modules,
not in a new layer:
`src/run-settings-of-one-run.ts` holds the one schema,
the one default table,
the one validation
(including the time limit and its `--no-enforce-task-time-limit` exception,
the CPU minimum,
turn-cap sizing,
provider/model placement,
session resolution and scratch naming) and the two serializers
(one for launcher argv,
one for driver argv).
`src/unit-command-of-a-run.ts` keeps the one unit builder and one helper for the common
`--user --slice=agent-work.slice --collect --expand-environment=no ... --setenv` words used by a run unit,
the batch unit and the send-back launch unit.
`start-pi-run-in-a-worktree.ts` keeps the one executor:
normalise the request,
make worktree and scratch,
run preflight,
call `unitCommandOf`,
wait,
wake,
clear,
remove.
Every other command becomes an adapter that produces the typed request or calls the executor.

### What each command becomes

- `drive-pi-subagent`:
  kept as the inner entry.
  Its parser calls the same normaliser on its own argv,
  so the unit and a hand start read the same defaults and checks.
  It stays the one program the unit runs.
- `start-pi-run-in-a-worktree`:
  kept as a thin entry around the one executor.
  Its options stay,
  minus duplicated defaults and checks,
  which move to the normaliser.
- `start-pi-run-when-a-pool-has-room`:
  joined into the launcher for starting;
  kept as a thin entry for
  `--counts-only` and for callers that still name it.
  Its start branch and `launcherArgumentsOf` word rewriting
  are removed:
  the launcher already has `poolPlacementOfAWorktreeLaunch` and applies a chosen pool to typed
  settings instead of raising argv.
  The gate's choice function is shared with the launcher,
  not copied.
- `retry-pi-run-start-until-a-pool-has-room`:
  kept as a thin entry around the wait loop,
  but its loop calls
  the launcher's slot refusal (status 3) directly instead of going through the gate command;
  or kept calling the
  thin gate entry if a smaller first step is wanted.
  Both keep its status contract and `WAITING:` line.
- `start-pi-runs-from-a-batch-list`:
  kept as a thin entry.
  `batch-list.ts` keeps only reading,
  checking the closed field list and serialising one entry through the shared serializer;
  its private default constants
  and its hand-built `retryWordsOf` go.
- `start-a-batch-in-its-own-unit`:
  kept as a thin entry.
  `batch-run-as-a-unit.ts` uses the shared unit-words
  helper;
  its unit name stays `launch-`.
- `start-batches-in-turn-and-say-which-rounds-did-not-start`,
  `start-held-batches-at-the-writers-pace`,
  `start-each-waiting-brief-the-moment-a-place-frees`,
  `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes`:
  kept as orchestration commands;
  they choose which batch/run and when,
  and call the same start path.
- `send-back-an-ended-agent`:
  kept as a thin entry.
  It builds a typed request and calls the one executor
  (or asks the manager for its launch unit built by the shared unit-words helper),
  instead of owning its own
  caps,
  wall,
  provider/model and argv builder.
- `start-reviews-of-finished-branches`:
  kept as a thin entry.
  It passes review settings (provider/model and
  explicit turn cap) to the one serializer and calls the retrying start;
  it no longer imports the batch defaults
  as its own defaults.
- Prompt and batch writers (`write-a-prompt-and-its-batch-entry-from-a-frame`,
  `write-the-prompts-and-batches-of-a-file-of-briefs`,
  `write-a-fix-brief-for-each-review`,
  `resume-one-ended-round-with-a-note-from-the-session`,
  `resume-every-round-a-provider-error-ended`):
  kept as entries;
  they build entries from the shared `RunInput` type and serializer,
  and copy only what
  the caller named.
  They never invent a default or validate the task limit.
- `check-a-start-after-a-merge-to-the-drivers-source`:
  kept as its check;
  it calls the one executor with
  fixture caps and stand-in programs.
- `.agents/skills/pi-as-subagent/SKILL.md` and `.claude/skills/pi-as-subagent/SKILL.md`:
  change the "Start a run"
  recipe from a hand-built `systemd-run ... drive-pi-subagent.ts` call to the launcher (or to the one
  documented entry),
  so the manual path no longer carries its own caps,
  wall,
  slice and env.

### Order of tasks, each leaving every command working

1. **Move the run settings schema,
   defaults and checks into one module,
   behind unchanged command lines.**
   Create `run-settings-of-one-run.ts` with the typed input,
   the default table,
   validation (including the time
   limit helper,
   CPU minimum,
   turn-cap sizing hook),
   provider/model placement hook and the two serializers.
   Make `parse-driver-options.ts`,
   `parse-worktree-launcher-options.ts`,
   `parse-pool-gate-options.ts` and
   `parse-retry-start-options.ts` read through it;
   make the gate and retry accept `--no-enforce-task-time-limit`
   so the existing batch flag travels.
   Keep every command's options,
   usage lines and exit statuses as they are.
   Add the shared serializer to `batch-list.ts`'s `retryWordsOf` and `launcher-arguments.ts`,
   replacing their hand-built fields;
   keep the defaults the shared table gives them.
   Done check:
   the new module's unit test covers every setting and every refusal;
   the existing unit tests for
   `parse-driver-options`,
   `parse-worktree-launcher-options`,
   `batch-list`,
   `retry-start`,
   `pool-gate` and
   `the-time-limit-of-one-task` pass;
   `pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:test.unit`
   passes and its `[PASS]` lines name those suites.
   Nothing breaks for an outside caller:
   every option name,
   usage line and status stays.

2. **Make the launcher the only starting entry and fold the gate's start branch into it.**
   Move the launcher's start sequence into one exported executor in `start-pi-run-in-a-worktree.ts` (or a
   sibling library module it owns),
   taking the typed request and returning the same result.
   Change `start-pi-run-when-a-pool-has-room.ts` so its start branch either calls that executor or is only the
   counts query plus a thin refusal,
   with the same status 3 and 4 answers.
   Change `retry-pi-run-start-until-a-pool-has-room.ts` and its `start-through-the-retrying-start.ts` helper to call
   the launcher (or thin gate) with the same words.
   Keep `start-pi-run-when-a-pool-has-room` available.
   Done check:
   `start-pi-run-when-a-pool-has-room.unit.test.ts`,
   `start-pi-run-in-a-worktree.unit.test.ts`,
   `retry-start-and-the-batch.unit.test.ts`,
   `start-held-batches-at-the-writers-pace.unit.test.ts` and
   `start-each-waiting-brief-the-moment-a-place-frees.unit.test.ts` pass;
   the start recording and
   `check-a-start-after-a-merge-to-the-drivers-source` answer the same lines.
   Outside callers of the gate keep its name,
   options and statuses;
   callers that used its start line see the
   launcher's unchanged output.

3. **Put send-back,
   reviews,
   fixes and the wake on the same executor and unit helper.**
   Replace `send-back-launch-command.ts`'s own caps/wall/provider/model/argv building with a typed request
   and the shared unit-words helper;
   keep its `launch-` unit name and its caps as request values.
   Replace `reviews-of-finished-branches.ts`'s copied batch defaults with the shared table and its own review
   values;
   replace `write-a-fix-brief-for-each-review`'s default wall with the shared default.
   Change `the-resume-of-a-session.ts`/`wake-a-run-whose-work-outlives-its-turn.ts` to pass a typed request rather
   than rebuilding launcher argv;
   keep `PI_RUN_WAKES` and the same run folder numbering.
   Done check:
   `send-back-an-ended-agent.unit.test.ts`,
   `write-a-fix-brief-refusals.unit.test.ts`,
   `reviews-of-finished-branches.unit.test.ts`,
   `the-resume-of-a-session.ts` tests and
   `wake-a-run-whose-work-outlives-its-turn.unit.test.ts` pass;
   `check-a-start-after-a-merge-to-the-drivers-source`
   still passes;
   the `--help` of each changed command prints the same option names.
   Outside callers keep `send-back-an-ended-agent`,
   `start-reviews-of-finished-branches` and the writer
   commands with the same names and fields;
   only the `--wall`/provider/model values they used to duplicate
   now come from one table.

4. **Update the skill recipe and the README records.**
   Replace the hand-built `systemd-run ... drive-pi-subagent.ts` recipe with the one start path,
   move the task-time-limit and setting descriptions to the one module,
   and record the old numbers as history in
   `doc/decision/` if needed.
   Keep the direct driver section for a hand start,
   naming that it has no launcher
   cleanup.
   Done check:
   `VB7` rendered check of the changed Markdown and `rg` finds no second copy of the task wall
   default or the four hand-built unit property lists in the skill.
   No command breaks;
   only documentation readers who copied the old recipe now call the launcher.

Steps 1 and 2 are the de-dup the owner asked for;
steps 3 and 4 remove the remaining duplicate settings and
the manual path.

## 4. What must stay apart, with the reason in code or records

- The direct `drive-pi-subagent` entry stays a separate,
  hand-startable program.
  It is what the systemd unit runs
  (`unit-request-of-a-start.ts:155-158`),
  and a hand start is deliberately different:
  no launcher,
  no scratch folder (`parse-driver-options.ts:163-189`,
  `driver-types.ts:439-445`),
  no git-wrapper preflight
  (`what-a-run-settles-before-it-starts-pi.ts:153-156`),
  and it refuses a closed pool itself
  (`drive-pi-subagent.ts:5-6,29-34`).
  It must not be reduced to "only callable by the launcher".
- The launcher's wait after starting the unit stays in the launcher,
  not in a systemd `OnSuccess=`/`OnFailure=`
  handler.
  The record
  `package/pi-shared/subagent-driver/doc/part-2-of-issue-6991-the-launcher-keeps-its-wait-because-the-systemd-unit-has-no-caller-2026-12-16.md`
  states that the caller's promise (exit status and after-run lines) cannot be kept by a handler,
  and that polling would put back the timer issue 6991 forbids.
- The batch's own unit and the send-back launch unit stay separate transient units with `launch-` names and
  their own caps/output.
  `batch-run-as-a-unit.ts:5-7,56` records that the slot count reads every `pi-*` unit as a
  run,
  and the batch unit must outlive the caller after the 2026-11-11 restart loss;
  `send-back-launch-command.ts:166-183` runs the launcher after `send-back` has returned,
  with a wrapper cap
  (`:23-38`) that is not a run cap.
- `start-pi-run-when-a-pool-has-room --counts-only` stays a read-only query (`pool-gate.ts:5-6,337-342`).
  It starts nothing and must stay callable without a run name;
  do not make counts depend on the start executor.
- The wake path from `finish-a-run.ts:340-382` stays separate from a new external start:
  it re-runs the same
  launcher with `wakeResumeWordsOf` (`wake-a-run-whose-work-outlives-its-turn.ts:143-160`),
  replaces `prompt`,
  `session` and `run`,
  and increments `PI_RUN_WAKES`.
  It preserves the run's own settings and
  must not be turned into a fresh run or a second pool slot.
- A run in the checkout itself (`--branch=none`) stays apart from a worktree run:
  it gets no worktree and
  the checkout is its working folder (`start-pi-run-in-a-worktree.ts:142,179-184`);
  the file-system rules
  are built around that difference (`file-system-of-a-run.ts:25-27`).
- The batch,
  review and resume orchestration commands stay separate from the one start executor.
  They choose which work starts and when,
  and their output shapes are read by other commands
  (`src/a-pass-of-the-resume-loop.ts:14-18`;
  `src/parse-waiting-brief-filling-options.ts:28-41`).
  Folding them into the start path would put scheduling and run start back together.
- `pi-start-check.ts` asking `pi --help` stays a preflight probe,
  not the run's Pi start
  (`checks-before-a-start.ts:488`);
  its cached answer is a check,
  and its stand-in in tests is separate from
  the real Pi process (`the-programs-a-check-of-a-start-writes.ts:169`).
- The check `check-a-start-after-a-merge-to-the-drivers-source.ts` keeps its own throwaway repository,
  no-session-bus environment and stand-in `systemd-run`/`systemctl`/`git`/`pi`
  (`check-a-start-after-a-merge-to-the-drivers-source.ts:338-388,439-457`);
  it must not be made to call the
  real manager or a provider.

## 5. What is unsure or unverified

- No Pi run or unit was started,
  as required,
  so the runtime effect of the missing
  `--no-enforce-task-time-limit` in the retry and gate parsers was read from the source,
  not exercised.
  It is a source-level conclusion from `parse-retry-start-options.ts:200-224`,
  `parse-pool-gate-options.ts:198-228` and `batch-list.ts:366`.
- The session's actual unit command lines are recorded in
  `package/pi-shared/subagent-driver/README.md:4805-4820,5080-5100`;
  no unit file on the machine was read
  (no `systemctl` verb allowed),
  so whether a live unit still uses a different command line is not known from
  this checkout.
- `start-each-waiting-brief-the-moment-a-place-frees` takes `--launcher` from its caller
  (`parse-waiting-brief-filling-options.ts:151-160`);
  the repository records the built
  `start-batches-in-turn...mjs` as the launcher,
  but the fixture in the unit tests and the old scratch
  `start-a-batch.py` path are not in this repository (`README.md:3937-3939`).
- The README still says a review's wall is six hours (`README.md:5339`) and the send-back launch's
  `--wall=21600` (`README.md:8552`),
  while the code as it stands sets both to `TASK_TIME_LIMIT_SECONDS`
  (`reviews-of-finished-branches.ts:43`,
  `send-back-launch-command.ts:58,196`).
  I did not decide which is
  intended;
  the map cites the code.
- I did not inspect external scripts,
  personal scratch files or other checkouts that may invoke the
  commands,
  so the list of outside callers that would break is based only on this repository's records and code.
