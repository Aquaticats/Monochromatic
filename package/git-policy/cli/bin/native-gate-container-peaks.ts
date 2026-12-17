#!/usr/bin/env node
/**
 Record one gate run's two containers while they run, as one JSON line per sample: the whole of `memory.current`,
 `memory.peak`, `memory.max`, `memory.stat` and `memory.events`, the process figures, and the tests holding the most
 memory at that moment.

 The gate's containers are `--rm`, so each one's cgroup exists only while the container does, and its figures are gone
 with it. This is the reader a measurement of the gate's own containers runs: it finds the run's evidence directory in
 the gate's log, reads each role's container ID from the file that run wrote, and polls that container's own
 `libpod-*.scope` until the scope goes, which it marks with one last line holding the figures the scope last gave. The
 tests are named from the processes themselves, by `bin/native-gate-container-processes.ts`.

 A dying group gives its files up one at a time, so a reading taken while it goes answers a part of it
 (`doc/troubleshooting/a-cgroup-gives-its-files-up-one-at-a-time-before-its-directory-goes.md`). Such a reading is no
 sample of this container and never becomes a line: what the record says is the last whole reading, and the end line that
 marks a role's scope gone repeats that reading.

 Usage:
   node bin/native-gate-container-peaks.ts --log <gate log> --out <jsonl> [--interval-ms 100]
     [--process-interval-ms 1000] [--deadline-seconds 5400]
 */

import { gateMemoryPollMilliseconds, } from './native-gate-container-memory.ts';
import { gateProcessPollMilliseconds, } from './native-gate-container-processes.ts';
import {
  NO_EVIDENCE_DIRECTORY,
  gatePeakRoles,
} from './native-gate-evidence-directory.ts';
import {
  type GatePeakOutcome,
  type PeakState,
  type GatePeakRecording,
  pollOnce,
} from './native-gate-container-peaks-the-peak-reading.ts';

export type {
  GatePeakOutcome,
  GatePeakRecording,
} from './native-gate-container-peaks-the-peak-reading.ts';

/**
 Record one gate run's containers while they run.

 @param recording - the log to follow, the file to write and how often to look

 @returns how many samples were written, which roles answered, and which were still running at the deadline

 @example
 ```ts
 const outcome = await recordGateContainerPeaks({ logPath, outPath, deadlineMilliseconds: 5_400_000 });
 ```
 */
export async function recordGateContainerPeaks(recording: GatePeakRecording,): Promise<GatePeakOutcome> {
  /**
   When this stops even if a container still runs.
   */
  const deadline = Date.now() + recording.deadlineMilliseconds;
  /**
   The containers to watch.
   */
  const roles = recording.roles ?? gatePeakRoles;
  /**
   What this recording has read so far.
   */
  const state: PeakState = {
    logRead: 0,
    evidence: NO_EVIDENCE_DIRECTORY,
    carried: '',
    ids: new Map(),
    lastSamples: new Map(),
    ended: new Set(),
    processesReadAt: new Map(),
    samples: 0,
  };
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the recording polls its containers once per interval
    await pollOnce({
      state,
      recording,
      roles,
    },);
    if (state.ended
      .size
      >= roles.length)
      break;
    if (Date.now() > deadline)
      break;
  }
  return {
    samples: state.samples,
    rolesRead: roles.filter(function read(role,) {
      return state.lastSamples
        .has(role,);
    },),
    rolesStillRunning: roles.filter(function stillRunning(role,) {
      return !state.ended
        .has(role,);
    },),
  };
}

//region The command line

/**
 How the command is called, printed by a refusal that reads the command line.
 */
const usage = 'usage: native-gate-container-peaks --log <gate log> --out <jsonl> [--interval-ms <count>] [--process-interval-ms <count>] [--deadline-seconds <count>]';

/**
 In numbers an option falls back to when the command line names it not at all.
 */
const defaultDeadlineSeconds = 5_400;

/**
 Milliseconds in one second, which a deadline given in seconds becomes.
 */
const millisecondsPerSecond = 1_000;

/**
 The statement that the command line gave no value for an option, which a sentinel carries because this repository
 models absence without nullish unions.
 */
export const NO_OPTION_VALUE: unique symbol = Symbol('command-line option the caller did not give',);

/**
 Read one option's value from the command line.

 @param name - the option

 @returns its value, or nothing when it was not given

 @example
 ```ts
 optionValue('--log');
 ```
 */
function optionValue(name: string,): string | typeof NO_OPTION_VALUE {
  /**
   Where the option sits in the command line.
   */
  const at = process.argv
    .indexOf(name,);
  return at === (-1) ? NO_OPTION_VALUE : (process.argv[at + 1] ?? NO_OPTION_VALUE);
}

/**
 Read one whole-number option, or the number this command falls back to.

 @param name - the option

 @param fallback - the number this command uses when the option is not given

 @returns the number the command line named, or the fallback

 @example
 ```ts
 numberOption({ name: '--interval-ms', fallback: gateMemoryPollMilliseconds });
 ```
 */
function numberOption({
  name,
  fallback,
}: {
  readonly name: string;
  readonly fallback: number;
},): number {
  /**
   The value the command line gave, when it gave one.
   */
  const given = optionValue(name,);
  return (typeof given) === 'symbol' ? fallback : Number(given,);
}

/**
 Record one gate run's containers and print what it wrote.

 @returns the exit status this command ends with, which is zero once the recording is written
 */
async function main(): Promise<number> {
  /**
   The gate log this follows.
   */
  const logPath = optionValue('--log',);
  /**
   The file one JSON line per sample is written to.
   */
  const outPath = optionValue('--out',);
  if (((typeof logPath) === 'symbol') || ((typeof outPath) === 'symbol'))
    throw new Error(usage,);
  /**
   What the recording found.
   */
  const outcome = await recordGateContainerPeaks({
    logPath,
    outPath,
    intervalMilliseconds: numberOption({
      name: '--interval-ms',
      fallback: gateMemoryPollMilliseconds,
    },),
    processIntervalMilliseconds: numberOption({
      name: '--process-interval-ms',
      fallback: gateProcessPollMilliseconds,
    },),
    deadlineMilliseconds: numberOption({
      name: '--deadline-seconds',
      fallback: defaultDeadlineSeconds,
    },) * millisecondsPerSecond,
  },);
  /**
   How the recording ended: every container's end, or the deadline with some still running.
   */
  const ending = outcome.rolesStillRunning
    .length
    === 0
    ? 'every container ended'
    : `the deadline came with ${outcome.rolesStillRunning
      .join(', ')} still running`;
  console.log(`${String(outcome.samples)} samples of ${outcome.rolesRead
    .join(', ')
    || 'no container'} written to ${outPath}; ${ending}`,);
  return 0;
}

if (import.meta.main)
  process.exitCode = await main();

//endregion The command line
