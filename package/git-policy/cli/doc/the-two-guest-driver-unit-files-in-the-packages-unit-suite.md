# The two guest-driver unit files in this package's unit suite

Recorded 2026-11-30T15:50:00-05:00 by a round working on issue 6728.
Unapproved and non-final;
the owner declares completion.

## What the failure was

`mise run //package/git-policy/cli:test:unit` failed,
in rounds' reports,
on files the round had not touched,
and on a different file each run.

`bin/mvm-guest-detached-script.unit.test.ts` reported,
in its two cases,
`the driver program exited -1 and printed: ` with nothing after `printed:`,
and `bin/mvm-guest-step-command.unit.test.ts` reported a step whose process group was still there at its bound,
a driver program started without a process number,
and a `/proc/<pid>/task/<pid>/children` that was not there.

Every one of those sentences is about a *start*,
not about the product these files test.
Neither file needs a guest:
both start a stand-in `mvm` on a fixture's own search path,
and each case starts a driver program of its own.

## What showed it

The rounds' own harness logs are the evidence,
and they are scratch under `~/temp/agent/module-test-logs`,
a day after its last change,
so what each held is quoted here.
Each path is given relative to that folder.

`2026-11-30T04-40-37.673Z-602305/2026-11-30/2026-11-30T04-40-40.290Z.bea65c05-24fb-4879-8c94-738aa1905f7e.log.jsonl`
holds both cases of `mvm-guest-detached-script` failing in 2.7 s and 3.1 s with
`Error: the driver program exited -1 and printed: `,
which is the sentence the file wrote at `:308` before this change.

`2026-11-30T04-39-45.814Z-598469/2026-11-30/2026-11-30T04-39-49.010Z.5aed9f2b-2e72-40a2-a8ac-cae4a06cf3e6.log.jsonl`
holds the same file's case failing with
`expected 'the start refused: spawn mvm EAGAIN\n' to include 'the launcher was refused'`,
and `2026-11-30T04-39-31.438Z-596836/2026-11-30/2026-11-30T04-39-34.510Z.0a4cf7be-093e-4058-bc40-6d917d2a3276.log.jsonl`
holds the same with `spawn mvm EAGAIN` beside it.

`2026-11-30T04-39-45.814Z-598469/2026-11-30/2026-11-30T04-39-49.800Z.f0512ab6-6af5-4c27-9efd-93af1ec82a57.log.jsonl`
holds `mvm-guest-step-command` failing with two sentences,
`Error: the driver program was started without a process number` and
`Error: ENOENT: no such file or directory, open '/proc/599193/task/599193/children'`,
which are one refused fork,
and one process that had already ended,
read as the product's answer.

`2026-11-30T00-35-19.358Z-1324459/2026-11-30/2026-11-30T00-35-19.390Z.3e4465a0-7f00-43f7-980a-2dea5d341c16.log.jsonl`
holds `mvm-guest-step-command`'s two signal cases failing with
`AssertionError: expected false to equal true` at `interruptAStartedStep`'s step group read,
after the case's own 30 s bound.

Two measurements on this host on 2026-11-30 name what a start makes of that pressure.

A fork the kernel refuses arrives as an `error` event and a `close` of minus eleven,
and never as an `exit`,
in every stdio shape
(`doc/troubleshooting/node-reports-a-refused-fork-as-an-error-and-a-close-and-never-an-exit.md`).
So a wait built on `exit` cannot see a refused start at all:
it spends its whole bound,
and the sentence it reports is about its own bound.

Those two files also held a timer past the case that armed it:
the detached script's file spent `wall 61 s` on cases that passed in `(327ms)`,
and the step-command file `wall 31 s`.
A file's process holds one of the suite's worker places for as long as it lives,
and the suite starts one process per file,
so those two files alone spent a minute of the suite's time waiting for nothing.

## What change removes it

`bin/mvm-guest-detached-script.unit.test.ts` now watches the start's refusal as well as the end,
names the signal when a signal ended the driver program,
clears its bound's timer whichever way the wait ended,
and waits for the calls its driver program makes before it judges what the program printed.
`bin/mvm-guest-step-command.unit.test.ts` clears its bound's timer the same way.
Both files' bound is still the case's own patience,
never a promise of the product.

Measured after the change,
on this host,
each file alone in a capped scope:

- `bin/mvm-guest-detached-script.unit.test.ts`:
  three cases pass in 628 ms,
  `wall 4 s`.
- `bin/mvm-guest-step-command.unit.test.ts`:
  its three suites pass,
  `wall 3 s`.

The whole package suite,
run once after that change at the checks' own caps
(`MemoryMax=4G`,
`CPUQuota=800%`,
`TasksMax=1024`,
at the suite's default concurrency),
reported both files green:

```text
[info] [2026-11-30T15:57:09.853Z] [mvm-guest-detached-script] [PASS] refuses at once when the launcher exited nonzero, naming the guest and the status, says at once that a driver program the kernel refused to start was never started, waits for the script when the launcher exited zero, which is what the refusal case is told apart from (1.2s)
[info] [2026-11-30T15:57:11.359Z] [mvm-guest-step-command] [a step command the kernel has started and this driver has not recorded] [PASS] watches its signals from before the command is started to the wait for it, so no signal in that stretch ends it unheard (961ms)
[info] [2026-11-30T15:57:11.367Z] [mvm-guest-step-command] [a step that has already ended] [PASS] stops and names no step that had already ended (969ms)
[info] [2026-11-30T15:57:11.670Z] [mvm-guest-step-command] [a signal that ends a driver] [PASS] stops the step it started when SIGINT ends the driver, and names what it stopped, stops the step it started when SIGTERM ends the driver, and names what it stopped (1.3s)
[info] [2026-11-30T15:57:11.670Z] [mvm-guest-step-command] [PASS] a signal that ends a driver, a step command the kernel has started and this driver has not recorded, a step that has already ended (1.3s)
```

That run held 225 `[PASS]` lines for the package's 102 unit files,
and one failing file that this round did not touch:
`bin/native-planted-controls-harness.unit.test.ts` fails on the digest literal
`f4e251255abff559e003786ddf5152a80a2c32909368b8dc59f94d2eba2776f6`,
and the three sources it digests now answer another digest:
`ec3fb53c011a3bee2966b46252f7788edeaf9940549bb35123bfe3f56e4f2120`.
The last of those three sources changed at `9a81713144` (2026-11-29T19:35:19-05:00),
which is after the commit that wrote the literal.
That staleness is another record's to write,
and this round left it alone.

The refusal's own sentence is held by the third case:
`says at once that a driver program the kernel refused to start was never started`.
Its red arm ran the same file with the `error` registration taken out again.
That run failed at 60.9 s with
`expected 'this case waited 60000 ms for the dri…' to include 'the driver program was never started'`.

The refusals themselves are the host's,
not these files':
they are what a control group at its task bound,
or an account at its process bound,
answers to any program.
The record of that behaviour is therefore under `doc/troubleshooting/`,
and this file's fixture is what was made independent of it.

## What this record does not claim

The sender of the signal that ended a driver program in the `04:40` run,
which printed `the driver program exited -1 and printed: ` with nothing after it,
is not named.
The round that wrote this record could not reproduce that ending:
a whole package suite at the checks' own caps
(`MemoryMax=4G`,
`CPUQuota=800%`,
`TasksMax=1024`,
with its 102 files at the default concurrency),
reported both files green twice,
and a suite run at `CPUQuota=200%`,
with every driver program of the detached script's file under `strace --trace=signal`,
delivered no signal to any of them:
`SIGCHLD` and normal exits were all the trace held.

What the change guarantees is that such an ending now names its signal instead of printing `-1`,
so the next run that meets it says what ended it.

## What this branch changed in those two files, and in the digest

Recorded 2026-11-30T19:35:35-05:00,
unapproved and non-final.
The timer of each bound is still cleared whichever way the wait ended,
and the shape that clears it is now a `using` disposal instead:
`no-restricted-syntax/no-promise-finally` refuses the promise's `finally`,
`no-restricted-syntax/no-try-finally` refuses the language's,
and neither may be excused,
so `bin/a-wait-a-case-stops-waiting-for.ts` holds the disposable both files take.
The sentence a bound prints at its end is still each case's own,
written where the case arms the wait.

The digest staleness this record left alone was mended in the same branch:
`bin/native-planted-controls-harness.ts` now carries
`ec3fb53c011a3bee2966b46252f7788edeaf9940549bb35123bfe3f56e4f2120`,
which is what the three sources answer,
in `75ed26180e`.
A run of the package's unit suite after that,
at the checks' own caps,
held 234 `[PASS]` lines for the package's 103 unit files and no failure.
