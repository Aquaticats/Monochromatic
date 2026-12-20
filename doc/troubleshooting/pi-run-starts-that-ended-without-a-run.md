# Pi run starts that ended without a run

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/invocation/entry.rs` is now `package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `783f43efcd`.

Seven Pi run starts by `package/pi-shared/subagent-driver` ended without a run on 2026-11-26 between 20:28 and 21:31 -05:00,
on a host reported at load average 100 to 235 with a disk stall `some avg10` up to 92 percent (issue 6556).
Each was started again at 2026-11-27T01:20:30 to 01:20:31 and ran.
The record then held that one day.
Two starts of 2026-11-27 are added below,
because they ended the same way and for the same reason,
and the name now says what the subject is instead of which day it was:
this file was `pi-run-starts-that-ended-without-a-run-2026-11-26.md` until 2026-11-30.

This record is unapproved and not final:
the owner declares completion (rule `SGO`).
It holds what each of the seven starts left,
which wait ended it and at what bound,
and how each fact was established.

## Where the evidence is

Each start wrote into the run folder of its round under `${HOME}/temp/agent/<round>-2026-11-26/run-1`,
with the retried run beside it in `run-2` and the launcher's own output in `starter.log`.
That scratch expires a day after its last change,
so the four journal records in section `Where the evidence is` are quoted here whole.

The journal quotes came from `journalctl --user --unit=<unit> --since "2026-11-26 20:00" --until "2026-11-26 22:00" --lines 200`,
read on 2026-11-27,
one unit at a time and bounded as the rules file requires.
No run folder held a copy of what the driver printed,
which is the defect the last section answers.

## The four starts that ended in 32 seconds with no summary and no standard error

The units were `restate-the-scratch-evidence-cited-by-handover-audit-research-and-package-docs`,
`restate-the-scratch-evidence-cited-by-troubleshooting-records`,
`split-mpm-shadow-cli-files-over-the-line-budget-part-3-of-3` and
`subagent-driver-worktree-launcher-skips-pnpm-install-after-the-add`.

Each run folder held one 61-byte feed line,
`{"t":1,"kind":"environment","removedNames":["ICEAUTHORITY"]}`,
and nothing else:
no `summary.json`,
no `stderr.log`,
no session.
The launcher's line for each was `{"unit":"<unit>","runFolder":"<folder>","status":1}` with no `ended` and no `turns`.

Each unit's journal says the same thing,
here for the first of them:

```text
Nov 26 20:28:12 ... Started [systemd-run] ... drive-pi-subagent.ts --run-folder=.../run-1 --working-folder=... --provider=rate-limit-fallback --model=writer --wall-seconds=28200 --turn-cap=500.
Nov 26 20:28:28 ... node[2340681]: logger file sink: No ancestor node_modules directory was found; using fallback "~/.local/state/monochromatic/log"
Nov 26 20:28:44 ... node[2340681]: SecretEnvironmentUnreadableError: the .env.local.json of ~/Monochromatic/.claude/worktrees/<worktree> holds values of this machine's secret environment and cannot be read, so no value of it could be masked before it reached the model, and no run was started: sops could not decrypt env store ~/Monochromatic/.env.local.json (timeout)
```

The wait was therefore the sops decrypt of the checkout's store,
run by the store reader in `@monochromatic-dev/env-local-json-core`,
whose bound is `SOPS_TIMEOUT_MS`,
15 000 ms
(`package/env-local-json/core/src/constants.ts`).
The driver's own process spent the first 16 seconds of each unit's 32 seconds before that read began
(the first logger line came at 20:28:28,
sixteen seconds after the unit started),
so 32.285 to 32.322 seconds of unit
runtime is a loaded host's node start plus the 15 seconds the sops child was allowed.

Nothing of this reached the run folder,
and no summary was written,
because `supervisePiRun` throws before it starts Pi
and nothing in that path wrote a record:
the thrown error goes to the unit's journal and nowhere else.

## The one that ended on a TimeoutError

`split-cargo-shadow-cli-files-over-the-line-budget-part-4-of-4`,
run 1,
ended `pi-exited-before-prompt` after `totalMilliseconds` 169 656,
with `piStartAttempts` 1 and `piStartStoppedBy` `start-sequence-spent`.

Its feed named the exit and the reason in Pi's own words:
`{"t":168385,"kind":"exit","code":1}` then
`{"t":169653,"kind":"start_exited","attempt":1,"code":1,"reason":"DOMException [TimeoutError]: The operation was aborted due to timeout"}`.
Pi's standard error shows the abort was one of its own timers inside an extension
(`pi-plugin-neuralwatt`'s store read,
attempted twice,
the second `aborted`),
not a bound of the driver's:
the driver's start-up bound is 120 000 ms and Pi left at 168 385 ms.
The wait that refused a second start was `START_SEQUENCE_MILLISECONDS`,
one start-up answer,
120 000 ms,
already spent when Pi left.

So this start did name what Pi said,
but not the driver's bound that stopped the starts,
not how long the start had taken,
and not what to do next.

## The two that ended prompt-rejected after four minutes and a half

`issue-6398-daily-update-regenerates-manifests-and-locks-with-a-catalog-floor` and
`issue-6491-forbidden-strings-embedding-control-runs-on-a-utf8only-home`,
run 1 of each,
ended `prompt-rejected` after 272 513 and 272 451 ms with `turns` 0 and `piStartAttempts` 1.

Their feeds put the two start-up answers at their bounds:

```text
{"t":3,"kind":"environment"}
{"t":403,"kind":"secret_values",...}
{"t":120456,"kind":"state"}                       # the get_state answer had 120 000 ms, and came back at ~120 456 ms
{"t":243579,"kind":"commands","names":[]}         # the get_commands answer had 120 000 ms more, and came back at ~243 579 ms
{"t":244717,"kind":"masking_not_armed","handedOver":39,"answered":false,"commands":[]}
{"t":267707,"kind":"problem","problem":"Pi was still running 5000 ms after SIGKILL."}
```

The wait that ended each of them was `START_UP_ANSWER_MILLISECONDS`,
120 000 ms,
spent twice:
once on `get_state` and once on
`get_commands` (`src/supervise-pi-run.ts` asks them one after the other in `noteStartingState`,
each with that bound).
Because the command list never came,
`maskingIsArmedIn` had nothing to read,
and the run ended as `prompt-rejected` with `sessionStats` `no answer in 5000 ms` (the teardown) and `feedProblem`
`Error [ERR_STREAM_WRITE_AFTER_END]: write after end`.

What those two summaries did not say:
which ask each 120 seconds was spent on,
that the bound is 120 000 ms,
that the get_state wait and the get_commands wait were the two that ended it,
and that no prompt was ever sent.

## What each start would have had to write

- For the four:
  a line naming the sops read of the checkout's store,
  its `SOPS_TIMEOUT_MS` of 15 000 ms,
  the 15 seconds it had waited,
  and what to do next.
  A summary could not be written where the run stopped,
  so the line has to live in the run folder under a name of its own,
  and the launcher has to print it.
- For the TimeoutError start:
  the bound that refused another start (`START_SEQUENCE_MILLISECONDS`),
  how long the start took,
  and that Pi left on its own error,
  not on a driver bound.
- For the two `prompt-rejected` starts:
  the ask each bound was spent on (`get_state`,
  then `get_commands`),
  the bound itself,
  how long each had waited,
  and that no prompt was sent because the masking could not be confirmed.

## What the driver writes now

Every start that ends without a run leaves `start-ended-without-a-run.txt` in its run folder,
prints the same line where the ending is printed,
and,
when a summary can be written,
carries the same facts as `startThatEndedWithoutARun`.
The launcher prints the line from the folder,
which is what makes a start that wrote no summary say how it ended.
The package README's section "A start that ended without a run" states the shape,
and issue 6556's first half,
the bound sized from a measurement under load,
is still open:
this change measures nothing and changes no bound.

## Two starts of 2026-11-27, and what each run folder holds

### The start of 2026-11-27T04:21:51: Pi's own read was aborted, and Pi died on the rejection

The run is `break-wrapper-file-loops-in-worktree-1`.
Its start began about 04:19:34 -05:00,
which is the feed's `exit` at 137 267 ms counted back from Pi's last printed line at 2026-11-27T09:21:51.608Z,
so the two agree to within a second.
The summary says:

```json
{
  "endReason": "pi-exited-before-prompt",
  "piExit": { "code": 1 },
  "totalMilliseconds": 137324,
  "turns": 0,
  "piStartAttempts": 1,
  "piStartStoppedBy": "start-sequence-spent",
  "piStartFailures": [
    {
      "attempt": 1,
      "exit": { "code": 1 },
      "reason": "DOMException [TimeoutError]: The operation was aborted due to timeout"
    }
  ]
}
```

This start reached Pi,
so it left a summary and not the start line of a start that ended before Pi
(that line landed at 04:19:09 that morning,
as `d53b1c5f81`).
Its feed shows that the driver's own store read succeeded,
which is the part that differs from the four starts of 2026-11-26:

```text
{"t":3,"kind":"environment","removedNames":["ICEAUTHORITY"]}
{"t":1820,"kind":"secret_values","sources":[{"source":"the .env.local.json of ~/Monochromatic/.claude/worktrees/pi-break-wrapper-file-loops-in-worktree","count":35}, …]}
{"t":121867,"kind":"state"}
{"t":137267,"kind":"exit","code":1}
{"t":137268,"kind":"commands","names":[]}
{"t":137268,"kind":"masking_not_armed","handedOver":39,"answered":false,"commands":[]}
{"t":137309,"kind":"start_exited","attempt":1,"code":1,"reason":"DOMException [TimeoutError]: The operation was aborted due to timeout"}
```

Pi's standard error holds three store reads,
and the last of them is the one the crash follows.
Times are its own,
168 lines of which these are the ones that name a read or the crash:

```text
[warn] [2026-11-27T09:20:12.931Z] [pi-search-fetch] [config] [loadLinkupConfig] encrypted store unavailable: sops could not decrypt env store ~/Monochromatic/.env.local.json (timeout)
[warn] [2026-11-27T09:21:34.573Z] [pi-plugin-neuralwatt] [createRememberingStoreRead] [readStoreAttempt] encrypted store read attempt 1 of 2 failed: sops could not decrypt env store ~/Monochromatic/.env.local.json (timeout)
[warn] [2026-11-27T09:21:34.582Z] [pi-plugin-neuralwatt] [createRememberingStoreRead] [refresh] encrypted store read failed, falling through to the environment: sops could not decrypt env store ~/Monochromatic/.env.local.json (timeout)
[warn] [2026-11-27T09:21:51.339Z] [pi-plugin-neuralwatt] [createRememberingStoreRead] [readStoreAttempt] encrypted store read attempt 1 of 2 failed: sops could not decrypt env store ~/Monochromatic/.env.local.json (aborted)
[warn] [2026-11-27T09:21:51.608Z] [pi-plugin-neuralwatt] [createRememberingStoreRead] [refresh] encrypted store read failed, falling through to the environment: sops could not decrypt env store ~/Monochromatic/.env.local.json (aborted)
node:internal/per_context/domexception:79
    const self = new Error();
                 ^

DOMException [TimeoutError]: The operation was aborted due to timeout
    at new DOMException (node:internal/per_context/domexception:79:18)
    at Timeout._onTimeout (node:internal/abort_controller:212:9)
    at listOnTimeout (node:internal/timers:685:17)
    at process.processTimers (node:internal/timers:618:7)

Node.js v26.13.1
```

The same log holds nine `logger internal error: file sink (entry 3) … had not answered within 5000ms`
lines from the logger's own start-up,
so a sink meant to answer in 5 s did not answer in 5 s on this host that night.
No summary line says which process aborted the read.

### The start of 2026-11-27T23:03:05: a read given 15 000 ms that had waited 34 915 ms

The run is `dylint-driver-proposal-revised-against-its-gate-review-with-the-toolchain-question-measured-1`.
This start ended before Pi was started,
so its record is the file the 2026-11-26 round added,
and that file is the only place the wait's own length is written down
(`start-ended-without-a-run.txt`,
mtime 2026-11-27T23:03):

```text
The start in ~/temp/agent/pi-runs/dylint-driver-proposal-revised-against-its-gate-review-with-the-toolchain-question-measured-1 ended without a run. nothing could be read from it, so no value of this machine's secret environment could be masked before it reached a model, and Pi was never started: the .env.local.json of ~/Monochromatic/.claude/worktrees/pi-dylint-driver-proposal-revised-against-its-gate-review-with-the-toolchain-question-measured holds values of this machine's secret environment and cannot be read, so no value of it could be masked before it reached the model, and no run was started: sops could not decrypt env store ~/Monochromatic/.env.local.json (timeout). The wait that ended it: the read of this machine's secret environment, whose the .env.local.json of ~/Monochromatic/.claude/worktrees/pi-dylint-driver-proposal-revised-against-its-gate-review-with-the-toolchain-question-measured is read through the sops reader this package asks for the store: given 15000 ms, and it had waited 34915 ms. …
```

The handover of that day records the same start in its own words
(`doc/handover/cli-git-rust-implementation.md`,
"Nine rounds of 2026-11-27 were still running at 01:55"):

```text
The Dylint driver proposal's revision round never ran on 2026-11-27:
its start ended without a run at 23:03,
because the secrets file could not be decrypted while the machine was out of memory,
and the session listed it as running until 2026-11-28T02:49.
It was started again at 02:50:06.
```

So this one is the same failure as the four of 2026-11-26,
with one new fact in it:
the read was given 15 000 ms and waited 34 915 ms.
The bound reported its own word,
`(timeout)`,
and the read went on waiting for 20 s after it.

## Eight starts of 2026-12-20 that ran under a two-percent CPU quota

Note of 2026-12-20:
the option was renamed to `--cpu-percent` and the batch field to `cpuPercent` on that day
(`doc/decision/owner-answer-of-2026-12-20-the-pi-launchers-cpu-option-carries-its-unit.md`).
The paragraphs below record that day as it was written:
where they say `--cpu` or `cpu`,
the current names are `--cpu-percent` and `cpuPercent`,
and the old names are now refused.

Eight starts of 2026-12-20 ended `prompt-rejected` after about four and a half minutes,
with no prompt sent,
and the text each left blamed host load.
The failed start folders were `~/temp/agent/pi-runs/<name>-1` for each name below,
and the retried start of `vet-feruca-for-the-shared-search-tie-order` is kept as
`~/temp/agent/pi-runs/vet-feruca-for-the-shared-search-tie-order-2`:

- `music-player-search-core-holds-the-desktops-search`
- `music-player-android-app-kotlin-generator-crate-for-uniffis-jni-backend`
- `uniffi-jni-backend-findings-of-the-shared-search-prototype-get-troubleshooting-records`
- `music-player-shared-search-plan-and-prototype-results-enter-the-planning-records`
- `vet-icu4x-collator-for-the-shared-search-tie-order`
- `vet-feruca-for-the-shared-search-tie-order`
- `vet-rust-icu-ucol-for-the-shared-search-tie-order`
- `triple-buckets-measured-on-the-real-music-library`

The retried start `vet-feruca-for-the-shared-search-tie-order-2` is the folder whose unit was measured while it ran.
The folders are scratch and expire;
the facts below are what the record needs from them.

### What the session that started the runs found on 2026-12-20

The session that started the runs measured the quota and the throttling while the retried start's unit ran:

- `systemctl --user show` gave `CPUQuotaPerSecUSec=20ms` for `vet-feruca-for-the-shared-search-tie-order-2`.
- That unit's cgroup `cpu.max` read `2000 100000`.
- Its `cpu.stat` read `usage_usec 3217812`,
  `nr_periods 1654`,
  `nr_throttled 1652`,
  `throttled_usec 299451353`.

Each failed start's feed showed `secret_values` at 4 to 14 s,
`state` at about 124 s,
`commands` (empty) at about 244 s,
`masking_not_armed`,
then `exit` with `SIGKILL`.
The session recorded one unit's journal line as:
`Consumed 5.290s CPU time over 4min 25.595s wall clock time`.

What Pi was doing then:
the plugin `package/pi-plugin/refresh-before-load` awaits its refresh child
(`src/refresh-the-built-files-of-the-pi-plugins.ts --quiet-when-current`) inside its factory,
and Pi awaits that factory before it answers,
so at 2 percent that work took minutes.
Pi's `stderr.log` repeats:

```text
logger notice: file sink (entry 3) verification had not answered within 5000ms; the probe is still running, so this sink simply receives nothing yet and the records logged meanwhile are kept for it. Logging continues through the remaining sinks. Pass a larger verifyTimeoutMs to createLogger if a slow but working probe is expected.
```

The host at the time had load average 5 to 11 on 30 threads,
and `/proc/pressure/io` read `some avg10` 4.68,
so the line `Start the run again when the host is quieter` pointed away from the cause.
The same eight rounds started again with `"cpu": 200` sent their prompts within a minute.

### What this round confirmed from the folders that still stand

This round read the failing folders' feeds,
summaries and `stderr.log` files,
and the retried folders' feeds:

- Seven `-1` folders and `vet-feruca-for-the-shared-search-tie-order-2` show the `secret_values`,
  `state`,
  `commands` and `masking_not_armed` sequence;
  the music-player-search-core one has `secret_values` at 14498 ms,
  `state` at 134963 ms,
  `commands` (empty) at 255044 ms,
  `masking_not_armed` at 255044 ms,
  and `exit` with `SIGKILL` at 270219 ms,
  with summary `endReason` `prompt-rejected`,
  `totalMilliseconds` 271297,
  `turns` 0 and `piStartAttempts` 1.
- The failing `-1` folders' `start-failure.log` unit endings read,
  in service runtime and CPU time:
  4min 36.239s and 5.462s,
  4min 25.753s and 5.260s,
  4min 26.106s and 5.275s,
  4min 20.461s and 5.154s,
  4min 25.338s and 5.272s,
  4min 25.268s and 5.281s,
  and 4min 25.544s and 5.283s.
  The retried `vet-feruca-for-the-shared-search-tie-order-2` stopped at 3min 17.020s and 3.851s,
  and its feed held `secret_values` at 13301 ms and `state` at 133800 ms with no summary written.
- The restarted `-2` folders' feeds (and `vet-feruca-for-the-shared-search-tie-order-3`)
  show `prompt_sent` with `success: true` at 6772 to 7154 ms,
  and the vet-feruca one at 6828 ms.
- The `stderr.log` files still hold the logger notice lines:
  the music-player-search-core `-1` folder holds 3,
  the android one 3,
  the uniffi one 4,
  the shared-search-plan one 3,
  the icu4x one 6,
  the rust-icu one 2,
  and the triple-buckets one 6.

### The cause

The starts' own batch lists said `"cpu": 2`,
written by a session that meant two processors.
The launcher hands `--cpu` to systemd as a percentage of one processor,
so each unit ran under `CPUQuota=2%`,
which the kernel wrote as `cpu.max` `2000 100000`.
A 2 percent unit gets about 5.3 CPU-seconds over four and a half minutes,
which is less than a start of this machine needs to answer its first state ask.
The old ending line reported the 120000 ms waits and then advised starting when the host is quieter,
which named neither the quota nor the throttling.

### What was measured for the new refusal

The driver now records the CPU time its unit has used when Pi first answers `get_state`,
on the feed's `state` line as `cpuUsedMicroseconds`.
On 2026-12-20 at 10:06:15 (-05:00) this round ran one real start with the instrumented driver
under `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota=200%`,
`MemoryMax=1G`,
`MemorySwapMax=1G`,
`TasksMax=512`,
`IOWeight=1` and `RuntimeMaxSec=90`,
with a throwaway run folder under this round's scratch folder and
`--provider=rate-limit-fallback --model=writer --wall-seconds=60 --turn-cap=1 --pi-argument=--no-session`.
Its feed's state line read:

```json
{"t":14211,"kind":"state","model":"writer","thinkingLevel":"high","cpuUsedMicroseconds":7223230}
```

At that moment its cgroup `cpu.max` read `200000 100000`,
and `cpu.stat` read `usage_usec 7264158`,
`nr_periods 150`,
`nr_throttled 0`,
`throttled_usec 0`.
So a start on this machine used 7.22323 CPU-seconds before Pi first answered,
with no throttling at 200 percent.
The driver gives one start-up answer `START_UP_ANSWER_MILLISECONDS`,
which is 120000 ms.
The smallest accepted `--cpu-percent` is four times 7.22323 CPU-seconds inside one 120 s bound,
which is 24.08 percent of one processor rounded up to 25
(`MINIMUM_CPU_PERCENT_OF_A_RUN` in `package/pi-shared/subagent-driver/src/minimum-cpu-percent-of-a-run.ts`).

### What the programs do now

Before a start,
the worktree launcher,
the batch list's reader,
and the command that writes a prompt and its batch entry from a frame refuse a `--cpu-percent` below 25 before a worktree,
a run folder or a unit is made,
naming the option,
its unit,
the value it got,
the smallest accepted value,
and the measurement that value rests on.
The batch list's reader refuses an entry whose `cpuPercent` is below 25 before any entry starts.
The worktree launcher and the frame command refuse the old option name `--cpu`,
and the batch list's reader refuses the old field name `cpu`,
before anything is made,
in a sentence naming `--cpu-percent` and `cpuPercent`,
the unit in plain words,
and the value the caller gave.
After a start that ended without a run,
the driver reads its own unit's `cpu.max` and `cpu.stat`,
and when the unit was throttled it adds the quota,
the throttled periods out of the total periods,
the seconds throttled and what to change to `start-ended-without-a-run.txt` and to the summary's `startThatEndedWithoutARun`.
A start whose unit was not throttled keeps its present advice.

## Symptom

Two shapes,
and they are told apart by whether Pi was started at all.

A start that never reached Pi leaves `start-ended-without-a-run.txt` in its run folder,
prints the same line,
and writes no summary:
the line names the store,
the reader's bound,
how long the read had waited,
and what to do next.
The four starts of 2026-11-26 left no such file,
and it is the line they asked for (see "What the driver writes now").

A start that reached Pi and lost it before any prompt leaves a summary whose `endReason` is `pi-exited-before-prompt`,
whose `piStartFailures[0].reason` is the last line of Pi's standard error that stands on its own,
and whose `turns` is 0.
When the line is a Node report,
the reason is the error's own words and not a diagnosis of them:
`reason-in-a-failed-start.ts` takes the last line that is not a stack frame,
not a place,
not Node's version line and not empty.

A round that ends on the same read is not a start failure at all:
`doc/troubleshooting/pi-neuralwatt-encrypted-store-timeout.md` records the credential it loses,
and the run of 2026-11-27T04:21 went further and lost its Pi.

## Root cause

The chain is the same for both days,
and the two lines that differ are marked.

1.  The driver reads the checkout's store before it starts Pi,
    to know which values to mask,
    and it does not pass a signal of its own
    (`package/pi-shared/subagent-driver/src/secret-values-in-the-checkout-store.ts:479`):

    ```ts
    const read = await readEnvLocalJson({
      keys: names,
      path: storePath,
      cwd: checkoutFolder,
      env: environmentForTheStore({ environment, names, },),
      home,
    },);
    ```

2.  The reader bounds one sops invocation at 15 000 ms,
    in two places that are not the same bound
    (`package/env-local-json/core/src/constants.ts:59`,
    `package/env-local-json/core/src/sops.ts:295` and `:312`):

    ```ts
    export const SOPS_TIMEOUT_MS = 15_000;
    …
    const timeoutSignal = AbortSignal.timeout(SOPS_TIMEOUT_MS,);
    …
    timeout: SOPS_TIMEOUT_MS,
    ```

    The arm below whose stand-in dies on `SIGTERM` is what that `timeout` option does to an ordinary child,
    and the read itself ends at the child's `close` event
    (`sops.ts:455-459`):

    ```ts
    const exitEvent: unknown = await once(
      child,
      'close',
    );
    ```

    So 15 000 ms is a bound on how long the child may run before it is signalled,
    never on how long the read waits:
    a child that does not act on that signal holds the read until it ends on its own.
    Both harness arms below turn on this one sentence.

3.  What the reader writes down is not the same as what happened,
    and it has two words for it
    (`sops.ts:139-143`):

    ```ts
    if (timeoutSignal.aborted)
      return { kind: 'timeout', };
    if (signal?.aborted === true)
      return { kind: 'aborted', };
    ```

    `(timeout)` says this reader's own 15 000 ms window ended the child.
    `(aborted)` says a caller's signal ended it while that window had not.
    The 2026-11-27T04:21 stderr holds both,
    in that order,
    so its last read was ended by its caller and not by the reader.

4.  That caller is Pi.
    The NeuralWatt extension forwards the signal Pi hands it
    (`package/pi-plugin/neuralwatt/src/credential.ts:543`):

    ```ts
    return rememberedStoreRead({ signal: input.signal, },);
    ```

    and one attempt's budget is a 15 000 ms `AbortSignal.timeout` combined with that signal
    (`package/pi-plugin/neuralwatt/src/credential-memory.ts:94-114`).
    Two attempts are allowed inside 32 000 ms,
    and a failed read is answered,
    not thrown (`credential-memory.ts:337-352`):

    ```ts
    catch (error) {
      rl.warn(
        `encrypted store read failed, falling through to the environment: ${caughtValueText(error,)}`,
      );
      if (previous === undefined) {
        remember({ revalidateAt: 0, },);
        return {};
      }
      …
      return previous;
    }
    ```

    The 09:21:51.608Z line of the run is that `rl.warn`,
    so the extension's read answered after logging it,
    and the rejection that ended Pi is a different promise carrying the same abort reason.

5.  What ended Pi's process was that rejection,
    handled by nobody.
    Node prints an unhandled rejection by its reason's own stack,
    which for a timeout abort is the timer that created it,
    so the report names `node:internal/abort_controller` and no frame of any caller's code:

    ```text
    DOMException [TimeoutError]: The operation was aborted due to timeout
        at new DOMException (node:internal/per_context/domexception:79:18)
        at Timeout._onTimeout (node:internal/abort_controller:212:9)
    ```

    and the process exits 1.
    Which promise that was is not established:
    Pi 1.6.0 is the version pinned that day
    (`pnpm-lock.yaml` at `df3536d484`,
    the head of `main` on 2026-11-27T10:00Z),
    it ships a bundle and no source,
    and the run's own records hold no stack beyond the frames above.
    What is established is that it was not the extension's read answer (item 4),
    and that the abort came from the request's signal.

6.  For the 2026-11-27T23:03 start the reader's own window is what ended the child,
    as its `(timeout)` says,
    and the read went on waiting 20 s after it:
    the child had been signalled at 15 000 ms and had not left.
    The driver wrote both numbers from its own clock.

## Verification

Versions under test:
`@monochromatic-dev/env-local-json-core` and `@monochromatic-dev/pi-shared-subagent-driver` at `main`'s `cfec607dfd`,
whose `package/env-local-json/core/src/sops.ts` holds no commit since 2026-11-26,
so the reader read here is the reader that ran on 2026-11-27;
node 26.13.1,
the version Pi reported in its own crash;
Pi 1.6.0 pinned on the day,
by the lock at `df3536d484`.

The harness is `keep/harness/read-store.ts` of this round's scratch folder,
with three stand-ins for `sops` in `keep/harness/fixtures/`:
one that refuses at once,
one that dies on `SIGTERM`,
and one that does not act on `SIGTERM` and stays.
It reads a fixture sops envelope through the package's built `readEnvLocalJson`,
with the stand-in first on the `PATH` it is handed,
and prints the failure's own words and the time it took.
Nothing of the real store is read and no value is printed.

What works cleanly,
the two arms where the read ends when it should
(`keep/measurements/sops-read-bound-arms.log`):

```json
{"arm":"refuses","outcome":"threw","name":"EnvLocalJsonDecryptError","message":"sops could not decrypt env store …/store.json (exit 1)","ms":9}
{"arm":"bound-obeying","outcome":"threw","name":"EnvLocalJsonDecryptError","message":"sops could not decrypt env store …/store.json (timeout)","ms":15078}
```

What fails,
the arm where the child does not act on `SIGTERM`
(`keep/measurements/sops-bound-arm-that-never-answered.txt`):

```text
2026-11-30T03:07:06.256Z started pid=3769740 ppid=3769700
2026-11-30T03:07:21.055Z SIGTERM received, staying
2026-11-30T03:08:05.895Z SIGTERM received, staying
```

The first `SIGTERM` is the reader's,
14 799 ms after the child started.
The read had not returned 25 s later,
so the scope's own `RuntimeMaxSec=60` ended the probe,
and the harness printed no result at all.
This is the 2026-11-27T23:03 start's mechanism with its cause made visible:
the bound fired,
and the wait did not end.

The arm that names the caller's signal as the one that ended the read:

```json
{"arm":"caller","outcome":"threw","name":"EnvLocalJsonDecryptError","message":"sops could not decrypt env store …/store.json (aborted)","ms":2009}
```

That is the `(aborted)` of the 2026-11-27T04:21 stderr,
produced by a caller's signal rather than by the reader's window,
2 009 ms into a read given 15 000.

The shape of what ended Pi,
`keep/harness/shape.ts`,
run twice (`keep/measurements/unhandled-abort-shape.log`):
a promise that rejects with `AbortSignal.timeout(50).reason` and is never handled
prints exactly the frames of the run's stderr and exits 1,
and the same rejection awaited and caught prints nothing and exits 0.
Its output beside the run's own:

```text
node:internal/per_context/domexception:79
    const self = new Error();
                 ^

DOMException [TimeoutError]: The operation was aborted due to timeout
    at new DOMException (node:internal/per_context/domexception:79:18)
    at Timeout._onTimeout (node:internal/abort_controller:212:9)
    at listOnTimeout (node:internal/timers:685:17)
    at process.processTimers (node:internal/timers:618:7)

Node.js v26.13.1
```

So the run's last 14 lines are an unhandled rejection of a timeout abort,
and the run died of one.

Not run,
and why:
a sops decrypt under real memory exhaustion.
That needs memory pressure on this machine (rule `NLG` forbids generating it),
and sops is a Go binary whose behaviour under swap cannot be arranged here.
What the 34 915 ms of 2026-11-27T23:03 rests on is the driver's own measurement in that start's file,
not on a reproduction.

## Verified workarounds

1.  **Start the run again when the host is quieter.**
    This is what the driver's own line says to do,
    and what the session did at 2026-11-28T02:50:06 for the 23:03 start.
    - Tradeoff:
      the work waits,
      and nothing measures when the host is quiet enough,
      so the next attempt can meet the same 15 000 ms read.
2.  **Measure a warm decrypt before a batch of starts.**
    One read of the real store,
    timed,
    says whether 15 000 ms is plausible at all:

    ```sh
    time sops --decrypt --output-type json ~/Monochromatic/.env.local.json > /dev/null
    ```

    The sibling record measured 17.6 to 23.4 ms warm and 1 125.8 ms in a fresh process,
    so a read that takes seconds is the host and not the store.
    - Tradeoff:
      it is a decrypt of the real store on the command line,
      which this repository's rules refuse for a run (a secret value must never reach a model);
      it belongs to a person's terminal,
      and its output must go to `/dev/null`.
3.  **Bound the wait,
    not the child's run**
    (a change to the reader,
    not made by this round).
    `runSopsDecrypt` could stop waiting at `SOPS_TIMEOUT_MS` and answer `(timeout)` then,
    leaving the child to the kernel,
    instead of waiting for its `close`.
    - Tradeoff:
      a decrypt that finishes a moment later is thrown away,
      and the child stays in the run's control group after the answer,
      which the run's ending then has to survive.
4.  **End the child with `SIGKILL` instead of `SIGTERM`**
    (`killSignal` in the `execFile` options,
    also not made).
    - Tradeoff:
      it reaches a child that ignores `SIGTERM`,
      which is what the bound arm shows,
      and it does not reach a child the kernel will not let run,
      which is what the 34 915 ms most likely was.
      It also cannot be a bound on the wait,
      for the same reason as item 3.

## What does not work

- Raising `SOPS_TIMEOUT_MS`.
  The sibling record walks it:
  a warm decrypt is about 20 ms,
  15 s is already hundreds of times the work,
  and a starved host starves a longer window as easily.
  `(timeout)` at 15 000 ms followed by 20 s of waiting is the measurement that says a longer window would change nothing.
- Reading `(aborted)` as sops's own timeout.
  The two words are chosen by `terminationFailure`
  (`sops.ts:139-143`),
  and only the first names the reader's window.
- Reading the summary's `reason` as a diagnosis.
  It is the last line of Pi's standard error that stands on its own
  (`reason-in-a-failed-start.ts`),
  so `DOMException [TimeoutError]: The operation was aborted due to timeout` is Pi's report of a rejection,
  not the driver saying a timeout ended the start.
- Treating the driver's read as skippable so a starved host can still start Pi.
  The read is what tells the driver which values to mask,
  and a run that cannot mask refuses to start rather than start unmasked
  (`package/pi-shared/subagent-driver/src/secret-environment-unreadable-error.ts`,
  and the rule that a run whose credential store cannot be read does not start).
- Sending `SIGTERM` a second time to a sops that did not act on the first.
  The bound arm received two and stayed for both.
- Catching the abort inside the extension.
  The extension already answers the failed read (item 4 of the root cause);
  the rejection that ended Pi is not the read's.

## Upstream filing decision

Two tools,
two decisions,
and nothing is filed.

For `sops` (`getsops/sops`):
nothing to file.
`sops` is killed by the reader when it is slow;
the slow run is the host's,
and the wait that outlives the signal is the reader's.

For Pi (`@earendil-works/pi-coding-agent` 1.6.0):
the constraints,
walked.

1.  Is it really upstream's fault?
    The crash is:
    an unhandled rejection of an abort reason ends the process,
    and no extension can make Pi's own promise handling attach a handler.
    It is behaviour and not wording.
2.  Can upstream fix it?
    Yes:
    a handler on whatever promise the abort path abandons keeps the process alive,
    and the shape reproduced here shows the handler is all that is missing.
    Whether that promise is theirs or one of their dependencies' is not established.
3.  Are they supporting this use case?
    Pi runs extensions that resolve credentials with its own signal
    (`ApiKeyAuth.resolve` receives `signal`),
    so a signal that aborts while an extension is working is a supported path,
    and it must not end the process.
4.  Would the repo welcome our contribution?
    Unassessable from this machine:
    `gh repo view earendil-works/pi-coding-agent` answers
    "Could not resolve to a Repository with the name 'earendil-works/pi-coding-agent'",
    so there is no public repository,
    contributor policy or issue template to read,
    and no tracker to search for duplicates.
    The installed package ships `dist` and no source,
    so there is nothing to patch and no place to send a patch.
5.  Will they fix it?
    Unassessable for the same reason.
6.  Have we prototyped a minimal fix?
    No,
    and it cannot be done from here:
    the package that runs is a bundle,
    and the source is not reachable.

So the draft in section `Upstream filing decision` is kept and is **do not file as-is**:
the report has no reproduction against a Pi a maintainer can build,
no source trace,
and no tracker to post it on.
A person who has Pi's own channel can send it,
and the risk to that person is theirs to weigh:
a report like this is exactly what a trust or blocklist system is built to judge,
and an agent-written one without a patch is the weakest kind.
A sharper report would carry the promise Pi abandons,
which this record does not have.

~~~md
# An unhandled rejection of an aborted request ends the process

Pi ends with exit code 1 and no run when a request's abort signal rejects a
promise nobody handles. The report names only Node's abort timer:

    DOMException [TimeoutError]: The operation was aborted due to timeout
        at new DOMException (node:internal/per_context/domexception:79:18)
        at Timeout._onTimeout (node:internal/abort_controller:212:9)
        at listOnTimeout (node:internal/timers:685:17)
        at process.processTimers (node:internal/timers:618:7)

Seen with @earendil-works/pi-coding-agent 1.6.0 on node 26.13.1, in `--mode
rpc`: a session whose availability pass was waiting on an extension's
credential read, when the request's signal aborted. The extension logged its
own failure and answered with no key; the process died about half a second
later. Because the reason's stack is the timer's, no frame of Pi's own code
appears, so the abandoned promise cannot be named from the report.

What would help: a handler on the promise the abort path abandons, so an
aborted request ends the request and not the process.
~~~

## A start refused because the wrapper answered slowly

Recorded 2026-11-29T23:22:47-05:00.
This section is a later incident of the same defect the rest of this record measures:
a bound read as an answer about the program it timed,
rather than about the machine it timed it on.
It carries its own date because the incident is not one of the days above it.

At about 2026-11-29T19:55-05:00 one launcher was starting twenty-five rounds while about forty other agent sessions ran.
The load average read above ninety and the I/O pressure `some avg10` about two thirds,
and the `git worktree add` of a start took up to eleven minutes.
Two of those twenty-five starts were refused,
and the sentence each was refused with says only this:

```text
`monochromatic-git-policy-cli --help` did not answer within 10000 milliseconds
```

The wrapper was there.
It was slow.
Its file was `${HOME}/temp/agent/pi-runs/batch-of-2026-11-29-twenty-five-rounds-that-measure-guest-builds.out`,
which is scratch and expires a day after its last change,
so the two refusals live in this section rather than at that path.

### What the question costs, and where the seconds go

Measured 2026-11-29T20:58:53-05:00 to 21:04:31-05:00 on this machine as it was found:
load average 68.02,
56.08 and 74.06 at the first run and 46.24,
49.51 and 66.18 at the second,
`/proc/pressure/io` `some avg10` 26.94 percent at the first look,
four processors.
Every arm ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=2G`,
`CPUQuota=200%`,
`TasksMax=512`,
`IOWeight=1` and `RuntimeMaxSec=900`.
Nothing synthetic was started:
these are process starts of real programs,
fifteen rounds each,
interleaved inside each round so a burst of another session's work lands on every arm.

Four arms of the question the preflight asks,
each a real program and none a stand-in
(the wrapper is the `git` of this checkout's `.cache/monochromatic-git-policy-cli-bin`,
which is the `git` a session here runs):

```text
arm            median    min     max
/usr/bin/true   2.9 ms   2.2     7.0
git --version   3.5 ms   2.5     7.7
git --help      3.2 ms   2.4     6.3
wrapper --help 54.6 ms  42.4    81.6
```

So one `git monochromatic-git-policy-cli --help` cost 16.85 times plain Git's own `--help` by the medians,
with the round-by-round ratio ranging from 8.69 to 26.18.
That was the cheap half of the evening.
Fifteen minutes later,
at 21:04:13,
the same question asked of the same binary cost this:

```text
arm                                  median      min      max
help in this worktree              1163.3 ms   904.7   1656.9
help in a folder outside any repo     5.1 ms     4.5     18.1
```

226 times the cost,
and the only difference between the arms is that one is inside this repository.
The second arm also skips the wrapper's pass over the repository's Git directory,
so 1158.2 ms of that 1163.3 ms answer is what the pass and the repository cost the answer,
and the spread of the first arm (904.7 ms to 1656.9 ms across fifteen identical rounds) is this disk.

`strace -f` on that same installed binary,
asking the same question in this checkout,
counts where the calls fall
(`strace -f -y -e trace=getdents64` and `strace -f -c -w`,
2026-11-29T21:05-05:00):

- 5,093 `getdents64` calls reading 604,712 bytes of directory entries,
  and 2,814 `openat`,
  2,813 `close` and 2,797 `fstat` around them;
- of those directory reads:
  3,699 read this repository's common Git directory (397,272 bytes),
  914 read the administrative directory of each of the ~86 linked worktrees under `.git/worktrees/` (78,560 bytes),
  and 477 read the worktree-copy journal under `.git/monochromatic-git-policy-cli-worktree-copy` (95,984 bytes),
  which is walked because it sits inside the common directory;
- plain Git's `--help` makes 14 `openat`,
  10 `fstat`,
  9 `close`,
  7 `read` and 17 `mmap` calls,
  with one `execve`;
- two `execve` calls are the wrapper's own launcher and the release it points at,
  and nothing else is started.

The pass is `meet_the_locks_of_the_working_directory`
(`package/git-policy/cli/src/native/invocation/entry.rs`),
which runs before the invocation is planned and walks the worktree's Git directory and the common one to a depth of eight,
so the first thing a wrapper invocation does on this machine is read 604 kB of directory entries of a repository it was not
asked about.
Every one of those reads can wait on a busy disk,
and none of them can be answered from a page cache that a build or another session's work has pushed out,
which is why the same question cost 54.6 ms in one quarter of an hour and 1163.3 ms in the next.

The steps between the wrapper's start and its answer,
in the order the binary takes them,
and which of them can wait on a busy disk:

1. The toolchain launcher's `execve` of the release,
   and the dynamic loader reading that release,
   which is bounded by the loader's own file cache and slow only when the release itself has been evicted.
2. `process_resolution_inputs`,
   which reads this process's own executable and this folder,
   two `/proc` and one `getcwd`,
   and waits on nothing.
3. `meet_the_locks_of_the_working_directory`,
   which is the 5,093 directory reads and the 2,814 opens above,
   plus one record written and removed in `.git/cli-git-lock-holders/`,
   and that write can wait on a busy disk for as long as the disk takes.
4. `plan_invocation` and the namespace grammar,
   which decide that the words are the help request from memory alone;
5. writing one constant to standard output.

Step 3 is the only step whose cost the answer does not need,
and it is the whole of the difference measured in section `What the question costs, and where the seconds go`.

### What the preflight asks now, and what a slow answer does

The preflight's question is unchanged:
the same `git monochromatic-git-policy-cli --help` through the same executable the session's `PATH` resolves,
judged against the same first help line,
which is why a program that merely carries the wrapper's name is still refused:
it has to print the wrapper's own line,
and the only way a program prints it is by being the wrapper or by copying it,
and a copy that answers the question as the wrapper does is the wrapper for every purpose this question has.

What changed is what a wait means
(`package/pi-shared/subagent-driver/src/git-wrapper-preflight.ts`):

- The wait for one answer is `GIT_WRAPPER_PREFLIGHT_ANSWER_MILLISECONDS`,
  three minutes.
  The measurement beside that value is the 1163.3 ms above:
  the bound is 155 times the slowest real answer measured here,
  and the same evening's worktree adds took up to eleven minutes,
  which is the shape of a wait a busy disk gives.
  A bound below the slowest real answer is what refused the two rounds,
  so this one is far above it rather than slightly above it.
- After `GIT_WRAPPER_PREFLIGHT_SILENCE_MILLISECONDS`,
  five seconds,
  the launcher says on its standard error that the wrapper has not answered yet and that it is still waiting.
  Five seconds is four times the slowest answer measured here,
  so the line is news rather than noise,
  and it is what makes a wait visible while it happens.
- An answer that arrives late is taken:
  the sentence "`did not answer within`" is gone from every refusal,
  because a program that answered used to be refused by that sentence as if it had not.
- A wait that runs out ends the question with `GitWrapperPreflightUnansweredError`,
  whose sentence says a slow wrapper is not a wrong one,
  that this question cannot tell a slow wrapper from a program that never answers,
  and that `--wait-for-the-git-wrapper` asks again instead of ending the question.
  That switch repeats the bounded wait rather than waiting without a bound,
  so nothing waits forever even then.
- A program that cannot be run at all,
  an interpreter that is not there or a file the kernel will not execute,
  is refused as "could not be run",
  naming what the operating system said,
  because it is a fact about the program and not about a bound.

The wrapper's own answer changed too:
`wrapper_invocation::asks_for_the_namespace_help` reads the words behind Git's own global options,
and asks the namespace's grammar whether they are its help request,
and `run_an_invocation` skips the lock pass when they are,
so no spelling of a command that reads the repository is skipped.
The reader lives in the file that already reads an invocation's own words,
because the namespace's grammar file is at its 300-code-line limit without it
(`rust/max-lines`) and `src/native/invocation` is a group folder that takes no new file beside its children
(`rust/folder-uses-links`).
The same strace of the same question against a build with that change counts 3 `getdents64` and 2 `openat` calls,
against the 5,093 and 2,814 above.

### The controls

Each was shown red by removing what it guards.

- A wrapper that answers late is taken,
  and the wait said it was still waiting.
  With the announcement's callback emptied,
  both announcing controls fail
  (`expected +0 to equal 1`,
  `expected 1 to be above 1`).
- A program that is not the wrapper is still refused:
  the stand-in that answers as the system git,
  the stand-in that prints the wrapper's command word and something other than its help,
  and the stand-in that prints nothing but exits 0 all keep their refusals,
  and their sentences name what each answered.
- A wrapper that never answers ends the question with its own sentence.
  With the new error class replaced by the old one,
  the control fails on
  `expected GitWrapperPreflightError: The session was… to be an instance of GitWrapperPreflightUnansweredError`.
- `--wait-for-the-git-wrapper` asks again.
  With that branch disabled,
  the control fails with the unanswered sentence itself.
- A program that cannot run says so.
  With `could not be run` reworded back to `did not answer`,
  the control fails on that text.
- The wrapper's own skip is guarded by three controls over its reader:
  dropping the namespace-word check made `git check --help` read as the question
  (`["check", "--help"] is not the namespace's help question`),
  and replacing the grammar's answer with one spelling made `-h` read as not the question
  (`monochromatic-git-policy-cli -h is the namespace's help question`).

### What this does not decide

The wrapper's pass over the repository is skipped for the namespace help question and for nothing else,
which is a reading of "every command of any kind meets a clear repository":
a `--help` answer touches no lock,
and the next command that does still meets the pass.
Whether the pass should also stop walking the ~86 linked worktrees' own directories for every command,
which is 914 of the 5,093 reads every invocation pays,
is a question about what that pass is for and is not answered here.
The eleven-minute worktree adds measure the disk,
not this question,
and no bound in this record is sized from them beyond the margin named in section `What this does not decide`.
