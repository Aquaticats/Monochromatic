/**
 The report one rented gate's own files make: each stage's length, the gate's whole wall time, its status and the highest
 memory the machine had in use while it worked.

 Two files say all of it, and each is written by a producer this module does not guess at: the gate's own log, which the
 machine stamps with its epoch second on every line, and the machine's samples, which hold its memory in use and the
 containers `podman ps` named once a second (`bin/native-rented-gate-script.ts`). A stage either file cannot show is
 reported as not shown rather than as zero, because a zero and an absence read the same in a table and mean different
 things.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import { machineSamplesOf, timedLinesOf, } from './native-rented-gate-log-lines.ts';
import { readMachineFile, } from './native-rented-gate-run.ts';
import { RENTED_GATE_LOG, RENTED_GATE_SAMPLES_FILE, GATE_END_MARK, } from './native-rented-gate-script.ts';
import { gateStagesOf, highestMemoryMibOf, type GateStages, } from './native-rented-gate-timeline.ts';

/**
 The stage names a report prints, in the order a reader compares them.

 The two container stages overlap, because the gate starts Clippy beside its suite: the report says so where it prints
 them, and never adds one to another.
 */
export const REPORTED_STAGE_NAMES: readonly string[] = [
  'image build',
  'compile',
  'suite',
  'clippy',
];

/**
 Milliseconds in one second, which is the unit a length is reported in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The number of hundredths a length is rounded to.
 */
const HUNDREDTHS = 100;

/**
 One stage's line, as a report prints it.

 @param name - the stage's own name

 @param span - the stage, absent when the files cannot show it

 @returns the line

 @example
 ```ts
 stageLineOf({ name: 'suite', span: { startMilliseconds: 0, endMilliseconds: 61_000, seconds: 61 } });
 ```
 */
function stageLineOf({
  name,
  span,
}: {
  readonly name: string;
  readonly span: { readonly seconds: number } | undefined;
},): string {
  return span === undefined
    ? `stage ${name}: not shown by this run`
    : `stage ${name}: ${String(span.seconds,)} s`;
}

/**
 The stage of one reported name, out of the stages two files show.

 @param stages - the stages the two files show

 @param name - the reported name, which is one of {@link REPORTED_STAGE_NAMES}

 @returns that stage, absent when the files cannot show it

 @example
 ```ts
 stageOf({ stages, name: 'compile' });
 ```
 */
function stageOf({
  stages,
  name,
}: {
  readonly stages: GateStages;
  readonly name: string;
}): { readonly seconds: number } | undefined {
  if (name === 'image build')
    return stages.imageBuild;
  if (name === 'compile')
    return stages.compile;
  if (name === 'suite')
    return stages.suite;
  if (name === 'clippy')
    return stages.clippy;
  return undefined;
}

/**
 The lines that say what one gate's two files show.

 @param gateText - the gate's own log, as the machine wrote it

 @param samplesText - the machine's samples file

 @returns one line per stage, the gate's whole wall time, its status and the machine's highest memory in use

 @example
 ```ts
 const lines = stageLinesOf({ gateText, samplesText });
 ```
 */
export function stageLinesOf({
  gateText,
  samplesText,
}: {
  readonly gateText: string;
  readonly samplesText: string;
},): readonly string[] {
  /**
   The gate's lines, each on the machine's clock.
   */
  const lines = timedLinesOf({ text: gateText, },);
  /**
   The machine's samples, each on its own second.
   */
  const samples = machineSamplesOf({ text: samplesText, },);
  /**
   The stages those two files show.
   */
  const stages = gateStagesOf({
    lines,
    samples,
  },);
  /**
   The gate's own end line, which carries the status its program exited with.
   */
  const end = lines.find(function ended(line,): boolean {
    return line.text.startsWith(GATE_END_MARK,);
  },);
  /**
   The highest memory the machine had in use while it worked.
   */
  const peak = highestMemoryMibOf({ samples, },);
  /**
   The gate's whole wall time, which needs both of its ends.
   */
  const wallSeconds = ((stages.startMilliseconds === undefined) || (stages.endMilliseconds === undefined))
    ? undefined
    : Math.round((stages.endMilliseconds - stages.startMilliseconds) / MILLISECONDS_PER_SECOND * HUNDREDTHS,) / HUNDREDTHS;
  return [
    ...REPORTED_STAGE_NAMES.map(function named(name: string,): string {
      return stageLineOf({
        name,
        span: stageOf({
          stages,
          name,
        },),
      },);
    },),
    wallSeconds === undefined
      ? 'gate wall time: not shown by this run'
      : `gate wall time: ${String(wallSeconds,)} s`,
    ...(end === undefined ? ['gate status: not shown by this run'] : [`gate status: ${end.text.slice(GATE_END_MARK.length,)}`]),
    peak === undefined
      ? 'highest memory in use: not shown by this run'
      : `highest memory in use: ${String(peak,)} MiB, from the machine's own /proc/meminfo`,
  ];
}

/**
 The report of one gate, read back off the machine that ran it.

 @param chosen - the machine the call drives

 @returns the lines that report each stage

 @example
 ```ts
 const lines = await stageLinesOfTheGate({ chosen });
 ```
 */
export async function stageLinesOfTheGate({ chosen, }: { readonly chosen: GuestFacts; },): Promise<readonly string[]> {
  return stageLinesOf({
    gateText: await readMachineFile({
      chosen,
      path: RENTED_GATE_LOG,
    },),
    samplesText: await readMachineFile({
      chosen,
      path: RENTED_GATE_SAMPLES_FILE,
    },),
  },);
}
