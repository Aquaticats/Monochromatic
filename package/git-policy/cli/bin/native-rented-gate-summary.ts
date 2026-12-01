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

import type {
  GuestFacts,
} from './mvm-guest-guest-facts.ts';
import {
  machineSamplesOf,
  timedLinesOf,
} from './native-rented-gate-log-lines.ts';
import {
  readMachineFile,
} from './native-rented-gate-run.ts';
import {
  CHECK_END_MARK,
  GATE_END_MARK,
  RENTED_GATE_CHECKS_LOG,
  RENTED_GATE_LOG,
  RENTED_GATE_SAMPLES_FILE,
} from './native-rented-gate-script.ts';
import {
  secondsRounded,
} from './native-rented-gate-step.ts';
import {
  gateStagesOf,
  highestMemoryMibOf,
  type GateStages,
} from './native-rented-gate-timeline.ts';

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
 One stage of a report, with its length or with the reason the files cannot show it.
 */
type ReportedStage = {
  /**
   Marks a stage both files show.
   */
  readonly kind: 'shown';
  /**
   The stage's own name, as the report prints it.
   */
  readonly name: string;
  /**
   The stage's length in seconds.
   */
  readonly seconds: number;
} | {
  /**
   Marks a stage the files cannot show.
   */
  readonly kind: 'absent';
  /**
   The stage's own name, as the report prints it.
   */
  readonly name: string;
};

/**
 One stage the files cannot show, as the report reads it.

 @param name - the stage's own name

 @returns the stage, with the reason the report prints for it

 @example
 ```ts
 absentStageOf({ name: 'suite' });
 ```
 */
function absentStageOf({ name, }: { readonly name: string; },): ReportedStage {
  return {
    kind: 'absent',
    name,
  };
}

/**
 One stage this run's files show, as the report reads it.

 @param name - the stage's own name

 @param seconds - the stage's length, read from the line that ended it

 @returns the stage, with the length the report prints for it

 @example
 ```ts
 shownStageOf({ name: 'suite', seconds: 61 });
 ```
 */
function shownStageOf({
  name,
  seconds,
}: {
  readonly name: string;
  readonly seconds: number;
},): ReportedStage {
  return {
    kind: 'shown',
    name,
    seconds,
  };
}

/**
 One stage as the report reads it: this run's length, or that the files cannot show one.

 @param stages - the stages the two files show

 @param name - the stage's own name

 @returns the stage, as the line for it reads it

 @example
 ```ts
 reportedStageOf({ stages, name: 'compile' });
 ```
 */
function reportedStageOf({
  stages,
  name,
}: {
  readonly stages: GateStages;
  readonly name: string;
},): ReportedStage {
  /**
   The stage's own span, absent when the files cannot show it.

   Each of the four names is read by its own branch, so a stage the report prints and the files never show is a name no
   branch answers rather than a property nobody noticed was missing.
   */
  const span = name === 'image build'
    ? stages.imageBuild
    : (name === 'compile' ? stages.compile : (name === 'suite' ? stages.suite : stages.clippy));
  if (span === undefined)
    return absentStageOf({ name, },);
  return shownStageOf({
    name,
    seconds: span.seconds,
  },);
}

/**
 One stage's line, as a report prints it.

 @param stage - the stage as {@link reportedStageOf} answered it

 @returns the line

 @example
 ```ts
 stageLineOf({ stage: { kind: 'shown', name: 'suite', seconds: 61 } });
 ```
 */
function stageLineOf({ stage, }: { readonly stage: ReportedStage; },): string {
  if (stage.kind === 'absent')
    return `stage ${stage.name}: not shown by this run`;
  return `stage ${stage.name}: ${String(stage.seconds,)} s`;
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
  const end = lines.find(function ended(line): boolean {
    /**
     The line's own text, which is what the gate's end stamp is looked for in.
     */
    const { text, } = line;
    return text.startsWith(GATE_END_MARK,);
  },);
  /**
   The highest memory the machine had in use while it worked.
   */
  const peak = highestMemoryMibOf({ samples, },);
  /**
   The end line's own text, which carries the status the gate ended with.
   */
  const endText = end === undefined ? '' : end.text;
  /**
   The gate's whole wall time in seconds, absent when the files show no end.
   */
  const wall = ((stages.startMilliseconds === undefined) || (stages.endMilliseconds === undefined))
    ? undefined
    : secondsRounded({ milliseconds: stages.endMilliseconds - stages.startMilliseconds, });
  return [
    ...REPORTED_STAGE_NAMES.map(function named(name: string,): string {
      return stageLineOf({ stage: reportedStageOf({
        stages,
        name,
      },), },);
    },),
    ...(wall === undefined ? ['gate wall time: not shown by this run'] : [`gate wall time: ${String(wall,)} s`]),
    ...(end === undefined
      ? ['gate status: not shown by this run']
      : [`gate status: ${endText.slice(GATE_END_MARK.length,)}`]),
    ...(peak.found
      ? [`highest memory in use: ${String(peak.peakMib,)} MiB, from the machine's own /proc/meminfo`]
      : ['highest memory in use: not shown by this run']),
  ];
}

/**
 The place of the check's own name in the line its end wrote, and of the status beside it: the mark's own line is
 `CHECKS-END: <name> <status>`, stamped at its front.
 */
const CHECK_NAME_WORD = 2;

/**
 The place of the status the check ended with.
 */
const CHECK_STATUS_WORD = 3;

/**
 One line per check the run answered for, read from the line each check's own end wrote.

 A check the run never answered for is absent rather than printed as a pass: the three run beside the gate in their own
 processes, and a machine that ended before one of them did leaves no line for it.

 @param checksText - the checks' own log, as the machine wrote it

 @returns one line per check, naming it and the status it ended with

 @example
 ```ts
 const lines = checkLinesOf({ checksText });
 ```
 */
export function checkLinesOf({ checksText, }: { readonly checksText: string; },): readonly string[] {
  /**
   Every line of the checks' log, each on the machine's clock.
   */
  const lines = timedLinesOf({ text: checksText, },);
  return lines.map(function checkLine(line): string {
    /**
     The line's own text, which is what the mark is looked for in.
     */
    const { text, } = line;
    return text;
  },)
    .filter(function endedACheck(text: string,): boolean {
      return text.includes(CHECK_END_MARK,);
    },)
    .map(function answerOf(text: string,): string {
      /**
       The mark's words: the mark itself, the check's name and the status it ended with.
       */
      const words = text.split(' ',);
      /**
       The check's own name, which is the third word.
       */
      const name = words[CHECK_NAME_WORD] ?? '';
      /**
       The status the check ended with, which is the fourth word.
       */
      const status = words[CHECK_STATUS_WORD] ?? '';
      return `check ${name}: exit ${status}`;
    },);
}

/**
 The last lines of one gate's own log, printed when the run ended before it printed a stage.

 A run that stops in its first second leaves a log whose stage lines are all `not shown`, and the reason is in the log's
 own text; a reader of the call needs it without asking the machine, which a call that was interrupted may no longer have.

 @param gateText - the gate's own log, as the machine wrote it

 @param lines - how many of its last lines to keep

 @returns the lines, each with the machine's clock

 @example
 ```ts
 const tail = gateTailOf({ gateText, lines: 40 });
 ```
 */
export function gateTailOf({
  gateText,
  lines,
}: {
  readonly gateText: string;
  readonly lines: number;
},): readonly string[] {
  return timedLinesOf({ text: gateText, },)
    .slice(-lines,)
    .map(function stamped(line): string {
      return `${String(line.atMilliseconds,)} ${line.text}`;
    },);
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
  /**
   The gate's own log, as the machine wrote it.
   */
  const gateText = await readMachineFile({
    chosen,
    path: RENTED_GATE_LOG,
  },);
  /**
   The machine's samples file, as the sampler wrote it.
   */
  const samplesText = await readMachineFile({
    chosen,
    path: RENTED_GATE_SAMPLES_FILE,
  },);
  /**
   The checks' own log, which holds each check's answer.
   */
  const checksText = await readMachineFile({
    chosen,
    path: RENTED_GATE_CHECKS_LOG,
  },);
  return [
    ...stageLinesOf({
      gateText,
      samplesText,
    },),
    ...checkLinesOf({ checksText, },),
  ];
}
