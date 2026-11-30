/**
 The daily update's steps: one step's commands in order, and a group's steps with each failure's restore.

 Kept beside `daily-update-run.ts` so the runner that decides a group's fate stays inside the file's line budget; the
 runner re-exports both functions.

 A group that names a peer hold (the dependency group does) runs its commands through {@link runWithHold}, and writes down
 what it held back so the next night can say when the hold started and a night without one takes the record away.

 @module
 */

import type { FileText, } from './daily-update-file-absence.ts';
import { oneAfterAnother, } from './daily-update-one-after-another.ts';
import type {
  UpdateGroup,
  UpdateStep,
} from './daily-update-plan.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import type { HeldPackage, } from './daily-update-catalog-hold.ts';
import type { CommandRun, } from './daily-update-peer-hold.ts';
import { absoluteOf, restoreFiles, } from './daily-update-restore-files.ts';
import {
  NO_HOLD_RECORD,
  NO_HOLDS,
  holdRecordOf,
  recordText,
  withHolds,
} from './daily-update-hold-record.ts';
import { runWithHold, } from './daily-update-peer-hold.ts';

//region One step

/**
 Runs one step's commands in order.

 @param effects - the outside world

 @param step - the step to run

 @param group - the group it belongs to

 @param snapshot - the text each of the group's files had before it began

 @param record - what the record says the machine already held back

 @returns a problem text when a command failed, empty when every command succeeded, and the family a hold put back

 @example
 ```ts
 const { problem, } = await runStep({ effects, step, group, snapshot, record, },);
 ```
 */
export async function runStep({
  effects,
  step,
  group,
  snapshot,
  record,
}: {
  readonly effects: DailyUpdateEffects;
  readonly step: UpdateStep;
  readonly group: UpdateGroup;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly record: ReturnType<typeof holdRecordOf>;
},): Promise<CommandRun> {
  // Commands of one step depend on each other, so they run one after another and the first failure stops the rest.
  for await (const run of oneAfterAnother({
    items: step.commands,
    run: function runOne(command,) {
      // A group that names no hold runs its commands as they are: no reader, no retry, no catalog edit.
      return (group.peerHold === undefined)
        ? runPlain({ effects, command, },)
        : runWithHold({
          effects,
          group,
          command,
          snapshot,
          record,
        },);
    },
  },)) {
    if (run.problem !== '')
      return run;
  }
  return { problem: '', };
}

/**
 Runs one command of a group that names no hold.

 @param effects - the outside world

 @param command - the command

 @returns the problem text, empty when the command succeeded

 @example
 ```ts
 await runPlain({ effects, command, },);
 ```
 */
async function runPlain({
  effects,
  command,
}: {
  readonly effects: DailyUpdateEffects;
  readonly command: UpdateStep['commands'][number];
},): Promise<CommandRun> {
  effects.log(`running: ${command.label}`,);
  /**
   What the command answered.
   */
  const outcome = await effects.runCommand(command,);
  if (outcome.exitCode === 0)
    return { problem: '', };
  /**
   Why the command ended, in words the owner can act on.
   */
  const reason = outcome.timedOut
    ? 'ran past its time bound and was stopped'
    : `exited with status ${outcome.exitCode}`;
  return { problem: `\`${command.label}\` ${reason}. Last output:\n${outcome.outputTail}`, };
}

//endregion One step

//region The record of what was held back

/**
 Writes down what this run held back, or takes the record away when it held nothing.

 @param effects - the outside world

 @param peerHold - the group's hold names

 @param record - the record as it stood

 @param held - what the run held back

 @example
 ```ts
 await writeHoldRecord({ effects, peerHold, record, held, },);
 ```
 */
async function writeHoldRecord({
  effects,
  peerHold,
  record,
  held,
}: {
  readonly effects: DailyUpdateEffects;
  readonly peerHold: NonNullable<UpdateGroup['peerHold']>;
  readonly record: ReturnType<typeof holdRecordOf>;
  readonly held: readonly HeldPackage[];
},): Promise<void> {
  /**
   Absolute path of the record.
   */
  const absolutePath = absoluteOf({
    repository: effects.repository,
    repositoryPath: peerHold.record,
  },);
  /**
   One entry per package, so a family met by two commands is written once.
   */
  const unique = new Map(held.map(function byName(entry,) {
    return [entry.name, entry,] as const;
  },),);
  /**
   The record to write, or nothing when no family is held.
   */
  const next = withHolds({
    record,
    held: [...unique.values(),],
    now: new Date(),
  },);
  if (next === NO_HOLD_RECORD) {
    await effects.removeFile(absolutePath,);
    return;
  }
  await effects.writeText({
    absolutePath,
    text: recordText(next,),
  },);
}

//endregion The record of what was held back

//region A group's steps

/**
 Runs the steps of a group in order, putting files back as each failure requires.

 @param effects - the outside world

 @param group - the group

 @param snapshot - the text each file had before the group began, or `FILE_NOT_THERE` where nothing was

 @returns the problems found and whether a hard step ended the group

 @example
 ```ts
 const { problems, ended, } = await runSteps({ effects, group, snapshot, },);
 ```
 */
export async function runSteps({
  effects,
  group,
  snapshot,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly snapshot: ReadonlyMap<string, FileText>;
},): Promise<{
  readonly problems: readonly string[];
  readonly ended: boolean
}> {
  /**
   Problems found so far.
   */
  const problems: string[] = [];
  /**
   The record as the machine left it, which says when a hold this run meets first started.
   */
  const record = (group.peerHold === undefined)
    ? NO_HOLDS
    : holdRecordOf(await effects.readText(absoluteOf({
      repository: effects.repository,
      repositoryPath: group.peerHold.record,
    },),));
  /**
   Every family this run put back, in the order the commands met them.
   */
  const held: HeldPackage[] = [];
  /**
   Names already reported, so a family met twice is still said once.
   */
  const reported = new Set<string>();
  // Steps depend on each other and a hard failure ends the group, so they run one after another, each with its own restore.
  for await (const result of oneAfterAnother({
    items: group.steps,
    run: async function runAndRestore(step,): Promise<{
      readonly problem: string;
      readonly ended: boolean
    }> {
      /**
       What the step's commands did, and the family a hold put back.
       */
      const run = await runStep({
        effects,
        step,
        group,
        snapshot,
        record,
      },);
      /**
       Whether this problem is a family the owner has already been told about by an earlier command of this run.
       */
      const alreadySaid = (run.hold !== undefined)
        && (run.hold.held.length > 0)
        && run.hold.held.every(function wasSaid(entry,) {
          return reported.has(entry.name,);
        },);
      if (run.hold !== undefined) {
        held.push(...run.hold.held,);
        for (const entry of run.hold.held) {
          reported.add(entry.name,);
        }
      }
      if (run.problem === '') {
        return {
          problem: '',
          ended: false,
        };
      }
      /**
       The problem, or the empty string when the same family was said by an earlier command.
       */
      const problem = alreadySaid ? '' : run.problem;
      if (step.soft) {
        await restoreFiles({
          effects,
          snapshot,
          selector: step.touches,
        },);
        return {
          problem: (problem === '') ? '' : `${group.name}: "${step.name}" failed and its files were put back; the rest of the group went on. ${problem}`,
          ended: false,
        };
      }
      await restoreFiles({
        effects,
        snapshot,
      },);
      return {
        problem: (problem === '') ? '' : `${group.name}: "${step.name}" failed, so nothing from this group was landed and its files were put back. ${problem}`,
        ended: true,
      };
    },
  },)) {
    if (result.problem !== '')
      problems.push(result.problem,);
    if (result.ended) {
      return {
        problems,
        ended: true,
      };
    }
  }
  // The group's steps all ran: what it held back is what the machine now stands on, and a night that held nothing takes
  // the record away.
  if (group.peerHold !== undefined) {
    await writeHoldRecord({
      effects,
      peerHold: group.peerHold,
      record,
      held,
    },);
  }
  return {
    problems,
    ended: false,
  };
}

//endregion A group's steps
