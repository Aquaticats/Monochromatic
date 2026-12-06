/**
 The daily update's group steps: a group's steps in order, with each failure's restore, and the record of what a peer hold
 put back.

 Kept beside `daily-update-run.ts` so the runner that decides a group's fate stays inside the file's line budget; the
 runner re-exports both functions. One step's commands are in `daily-update-run-one-step.ts`, which this file calls.

 A group that names a peer hold (the dependency group does) runs its commands through {@link runWithHold}, and writes down
 what it held back so the next night can say when the hold started and a night without one takes the record away.

 @module
 */

import type { FileText, } from './daily-update-file-absence.ts';
import { oneAfterAnother, } from './daily-update-one-after-another.ts';
import type { UpdateGroup, } from './daily-update-plan.ts';
import type {
  DailyUpdateEffects,
  HeldTools,
} from './daily-update-run-types.ts';
import type { HeldPackage, } from './daily-update-catalog-hold.ts';
import {
  absoluteOf,
  restoreFiles,
} from './daily-update-restore-files.ts';
import { runStep, } from './daily-update-run-one-step.ts';
import {
  NO_HOLD_RECORD,
  NO_HOLDS,
  holdRecordOf,
  recordText,
  withHolds,
} from './daily-update-hold-record.ts';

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
    return [
      entry.name,
      entry,
    ] as const;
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

 @returns the problems found, whether a hard step ended the group, and the tools the steps held apart

 @example
 ```ts
 const { problems, ended, heldTools, } = await runSteps({ effects, group, snapshot, },);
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
  readonly ended: boolean;
  readonly heldTools: readonly HeldTools[];
}> {
  /**
   Problems found so far.
   */
  const problems: string[] = [];
  /**
   The tools the steps held apart, one entry per command that held any.
   */
  const heldTools: HeldTools[] = [];
  /**
   The record as the machine left it, which says when a hold this run meets first started.
   */
  const record = (group.peerHold === undefined)
    ? NO_HOLDS
    : holdRecordOf(
      await effects.readText(absoluteOf({
        repository: effects.repository,
        repositoryPath: group.peerHold
          .record,
      },),),
    );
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
        && (run.hold
          .held
          .length
          > 0)
        && run.hold
          .held
          .every(function wasSaid(entry,) {
            return reported.has(entry.name,);
          },);
      if (run.hold !== undefined) {
        held.push(...run.hold
          .held,);
        for (const entry of run.hold
          .held) {
          reported.add(entry.name,);
        }
      }
      // What a step held apart is told and kept whatever the rest of the step does: a held tool is news on the night the
      // group fails for another reason too.
      if (run.held !== undefined)
        heldTools.push(...run.held,);
      // A sentence a command told fails nothing, so it is said whatever the rest of the step does. A family this run has
      // already named is not named again: its sentence is the one a command that holds a family tells.
      if (run.told !== undefined) {
        /**
         The family's sentence, which an earlier command of this run may have said already; the empty string when this
         step held no family.
         */
        const familySentence = (run.hold === undefined)
          ? ''
          : run.hold
            .sentence;
        problems.push(...run.told
          .filter(function notSaidYet(line,) {
            return !(alreadySaid && (line === familySentence));
          },),);
      }
      if (run.problem === '') {
        // A step whose commands all went through keeps every file it wrote: the hold put the family back for one retry of
        // a command that then went through, so no file of the step is undone and the night's word about it is the hold's
        // own sentence, which the loop above has already collected.
        return {
          problem: '',
          ended: false,
        };
      }
      if (step.soft) {
        await restoreFiles({
          effects,
          snapshot,
          selector: step.touches,
        },);
        return {
          problem: alreadySaid
            ? ''
            : `${group.name}: "${step.name}" failed and its files were put back; the rest of the group went on. ${run.problem}`,
          ended: false,
        };
      }
      await restoreFiles({
        effects,
        snapshot,
      },);
      return {
        problem: alreadySaid
          ? ''
          : `${group.name}: "${step.name}" failed, so nothing from this group was landed and its files were put back. ${run.problem}`,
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
        heldTools,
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
    heldTools,
  };
}

//endregion A group's steps
