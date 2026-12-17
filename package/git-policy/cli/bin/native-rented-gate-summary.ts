/**
 The report one rented gate's own files make: each stage's length, the gate's whole wall time, its status and the highest
 memory the machine had in use while it worked.

 Three files say all of it, and each is written by a producer this module does not guess at: the gate's own log, which the
 machine stamps with its epoch second on every line, the machine's samples, which hold its memory in use and the
 containers `podman ps` named once a second, and the machine's timeline of step marks, which says how far the run's own
 script came (`bin/native-rented-gate-script.ts`). A stage either file cannot show is reported as not shown rather than as
 zero, because a zero and an absence read the same in a table and mean different things.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  machineSamplesOf,
  timedLinesOf,
} from './native-rented-gate-log-lines.ts';
import {
  CONTROLS_RAN_MARK,
  PID_NAMESPACE_CONTROLS,
  controlsRanCountOf,
} from './native-rented-gate-pid-namespace-controls.ts';
import {
  GATE_END_MARK,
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
 The line one gate's report prints for its status: the status the machine's own end mark carries, or, when the log holds
 no end mark, what the log shows ended the run.

 The end mark is the line the script stamps into the gate's own log after the gate's program answered
 (`GATE_END_MARK`, `bin/native-rented-gate-script.ts`), so a log that holds it says the run finished and what its status
 was. A log without one belongs to a run that stopped earlier, and a reader then needs the machine's own step marks and
 the log's last line rather than a line saying the status is not shown: a call of 2026-12-06 printed `gate status: not
 shown by this run` for a gate whose suite and Clippy had both finished, and a reader could not tell a status the read
 lost from a run that never answered.

 @param gateText - the gate's own log, as the machine wrote it

 @param timelineText - the machine's timeline of step marks, which says how far the run's own script came

 @returns the line the report prints

 @example
 ```ts
 gateStatusLineOf({ gateText, timelineText }); // 'gate status: 1'
 ```
 */
export function gateStatusLineOf({
  gateText,
  timelineText,
}: {
  readonly gateText: string;
  readonly timelineText: string;
},): string {
  /**
   The gate's lines, each on the machine's clock.
   */
  const lines = timedLinesOf({ text: gateText, },);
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
  if (end !== undefined) {
    /**
     The end line's own text, which is the mark and the status after it.
     */
    const { text, } = end;
    return `gate status: ${text.slice(GATE_END_MARK.length,)}`;
  }
  /**
   The log's last line, which is the last thing the run printed before it stopped.
   */
  const last = lines.at(-1,);
  // A call that ran no gate at all, and one whose machine is gone, leave a log this reader can read nothing out of: the
  // line then says only that this run shows no status, as it always has.
  if (last === undefined)
    return 'gate status: not shown by this run';
  /**
   The last step the machine's own script marked, which says where the run stopped.
   */
  const mark = timedLinesOf({ text: timelineText, },)
    .at(-1,);
  return `gate status: not shown by this run, whose log holds no end mark: its last line is '${last.text}'${mark === undefined ? '' : `, and the last step the machine marked is '${mark.text}'`}`;
}

/**
 The lines that say what one gate's own files show.

 @param gateText - the gate's own log, as the machine wrote it

 @param samplesText - the machine's samples file

 @param timelineText - the machine's timeline of step marks, which the status line is read with

 @returns one line per stage, the gate's whole wall time, its status and the machine's highest memory in use

 @example
 ```ts
 const lines = stageLinesOf({ gateText, samplesText, timelineText });
 ```
 */
export function stageLinesOf({
  gateText,
  samplesText,
  timelineText,
}: {
  readonly gateText: string;
  readonly samplesText: string;
  readonly timelineText: string;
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
    gateStatusLineOf({
      gateText,
      timelineText,
    },),
    ...(peak.found
      ? [`highest memory in use: ${String(peak.peakMib,)} MiB, from the machine's own /proc/meminfo`]
      : ['highest memory in use: not shown by this run']),
  ];
}

/**
 The lines one gate's verdict prints about the four controls its suite's container cannot run.

 The four run on the machine itself, outside the containers, as the gate's first step
 (`bin/native-rented-gate-pid-namespace-controls.ts`), and the step's own count line is what says how many of them passed.
 A gate whose log holds no such line, or one whose count is below four, is named as not green here, so a gate whose step
 did not run cannot read as green whatever its suite printed.

 @param gateText - the gate's own log, as the machine wrote it

 @returns one line naming the step, its count and the place it ran

 @example
 ```ts
 const lines = pidNamespaceControlLinesOf({ gateText });
 ```
 */
export function pidNamespaceControlLinesOf({ gateText }: { readonly gateText: string; },): readonly string[] {
  /**
   The count the step's own line states, or that the log holds no such line.
   */
  const stated = controlsRanCountOf({ text: gateText, },);
  /**
   How many controls the step runs, which its count line is read against.
   */
  const expected = PID_NAMESPACE_CONTROLS.length;
  if (stated.kind === 'absent') {
    return [
      `pid-namespace controls: not shown by this run, whose log holds no ${CONTROLS_RAN_MARK} line, so this gate is not green`,
    ];
  }
  if (stated.count !== expected) {
    return [
      `pid-namespace controls: ${String(stated.count,)} of ${String(expected,)} passed outside the containers, so this gate is not green`,
    ];
  }
  return [
    `pid-namespace controls: ${String(stated.count,)} of ${String(expected,)} passed outside the containers on the machine, before the suite's container started`,
  ];
}

/**
 Whether one gate's own log shows that all four controls ran and passed outside the containers.

 @param gateText - the gate's own log, as the machine wrote it

 @returns true only when the step's count line states that all four passed

 @example
 ```ts
 if (!pidNamespaceControlsRan({ gateText })) process.exitCode = 1;
 ```
 */
export function pidNamespaceControlsRan({ gateText }: { readonly gateText: string; },): boolean {
  /**
   The count the step's own line states, or that the log holds no such line.
   */
  const stated = controlsRanCountOf({ text: gateText, },);
  return (stated.kind === 'stated') && (stated.count === PID_NAMESPACE_CONTROLS.length);
}

//region The controls the suite's log says did not run

/**
 The marker every control that did not run prints in its own line, which `--success-output=final` brings into the gate's
 log for a test that passed without checking anything.
 */
export const CONTROL_NOT_RUN_MARK = 'CONTROL NOT RUN';

/**
 The marker the four controls that ran on the machine itself print in the suite's log, which are not controls that failed
 to run: they ran in the gate's first step and their count line says so.
 */
const PID_NAMESPACE_NOT_RUN_MARK = 'PID NAMESPACE CONTROL NOT RUN';

/**
 One control a run's gate log names as not run: the marker that opened its line and the control's own name.
 */
type NotRunControl = {
  /**
   The words before `CONTROL NOT RUN`, such as `BTRFS`, `ZFS` or `CLONE`, which name the kind of control.
   */
  readonly marker: string;
  /**
   The control's own name after the marker's colon, or empty text when its line names none.
   */
  readonly control: string;
};

/**
 The answer a line that names no control which did not run gives, so absence travels as a value of its own.
 */
const NO_NOT_RUN_CONTROL: unique symbol = Symbol('the line names no control that did not run');

/**
 One line of the gate's log read as a control that did not run, or {@link NO_NOT_RUN_CONTROL} when the line names none or
 names one of the four that ran on the machine itself.

 @param text - one line of the gate's own log, without its timestamp

 @returns the marker and control that line names, or {@link NO_NOT_RUN_CONTROL} for any other line

 @example
 ```ts
 notRunControlOf({ text: 'BTRFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on ext4)' });
 // { marker: 'BTRFS', control: 'a_module::tests::a_control' }
 ```
 */
function notRunControlOf({ text, }: { readonly text: string; },): NotRunControl | typeof NO_NOT_RUN_CONTROL {
  /**
   Where the marker stands in the line, which is no place at all for a line that names no control.
   */
  const at = text.indexOf(CONTROL_NOT_RUN_MARK,);
  if (at === (-1))
    return NO_NOT_RUN_CONTROL;
  if (text.includes(PID_NAMESPACE_NOT_RUN_MARK,))
    return NO_NOT_RUN_CONTROL;
  /**
   The words before the marker, which name the kind of control that did not run.
   */
  const marker = text.slice(
    0,
    at,
  )
    .trim();
  /**
   What stands after the marker: a colon when the line is the crate's own, and the control's name with a parenthesis
   naming what it found.
   */
  const afterRaw = text.slice(at + CONTROL_NOT_RUN_MARK.length,)
    .trim();
  /**
   That same text without the colon the marker is followed by.
   */
  const after = afterRaw.startsWith(':',) ? afterRaw.slice(1,)
    .trim() : afterRaw;
  /**
   Where the parenthesis naming what the control found begins, or the end of the line when it prints none.
   */
  const parenthesisAt = after.indexOf(' (',);
  /**
   The control's own name, or the rest of the line when no parenthesis follows it.
   */
  const control = (parenthesisAt === (-1) ? after : after.slice(
    0,
    parenthesisAt,
  )).trim();
  return {
    control,
    marker: (marker === '') ? 'UNNAMED' : marker,
  };
}

/**
 The lines a run's verdict prints for every control its log names as not run, and the count that says none of them is
 counted as passed.

 A control that cannot run on this machine prints its own `CONTROL NOT RUN` line and passes under the image's
 acknowledgement, which `--success-output=final` brings into the log. Without this reading, a green verdict would
 leave a reader to count those lines by hand, and a machine whose kernel lacks btrfs or ZFS would look as though every
 control checked something. Each distinct marker and control is printed once, in the order the log first names it, and
 the four controls that ran on the machine itself are left out because their own step's line counts them as passed there.

 @param lines - the log's lines, without any timestamp a producer put in front of them

 @returns one line per control named as not run, then the sentence saying how many there are and that none is counted as
   passed; no line at all when the log names none

 @example
 ```ts
 const lines = notRunControlLinesFromLinesOf({ lines: ['    ZFS CONTROL NOT RUN: a_control (on ext4)'] });
 ```
 */
export function notRunControlLinesFromLinesOf({ lines }: { readonly lines: readonly string[]; },): readonly string[] {
  /**
   Every distinct marker and control the log names, in the order it first names each.
   */
  const seen = new Set<string>();
  /**
   One entry per control that did not run, in the log's order.
   */
  const controls: NotRunControl[] = [];
  for (const text of lines) {
    /**
     What this line names, absent for a line that names no control that did not run.
     */
    const found = notRunControlOf({ text, },);
    if (found === NO_NOT_RUN_CONTROL)
      continue;
    /**
     The key this control is deduplicated by: its marker and its own name.
     */
    const key = `${found.marker}\u0000${found.control}`;
    if (seen.has(key,))
      continue;
    seen.add(key,);
    controls.push(found,);
  }
  if (controls.length === 0)
    return [];
  return [
    ...controls.map(function oneLine(control: NotRunControl,): string {
      return (control.control === '')
        ? `not run: ${control.marker} ${CONTROL_NOT_RUN_MARK}`
        : `not run: ${control.marker} ${CONTROL_NOT_RUN_MARK}: ${control.control}`;
    },),
    `not run: ${String(controls.length,)} controls this run's log names as not run, none of them counted as passed`,
  ];
}

/**
 The lines one gate's verdict prints for every control its gate log names as not run.

 @param gateText - the gate's own log, as the machine wrote it with its timestamp in front of every line

 @returns one line per control named as not run, then the sentence saying how many there are and that none is counted as
   passed; no line at all when the log names none

 @example
 ```ts
 const lines = notRunControlLinesOf({ gateText: gateLog });
 ```
 */
export function notRunControlLinesOf({ gateText, }: { readonly gateText: string; },): readonly string[] {
  return notRunControlLinesFromLinesOf({
    lines: timedLinesOf({ text: gateText, },)
      .map(function textOf(line): string {
        return line.text;
      },),
  },);
}

//endregion The controls the suite's log says did not run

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
