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
import {
  INSTALL_AGAIN_FROM_THE_RESTORED_LOCK,
  type UpdateGroup,
} from './daily-update-plan.ts';
import type {
  DailyUpdateEffects,
  FailedStep,
  HeldTools,
} from './daily-update-run-types.ts';
import type { HeldAtVersion, } from './daily-update-catalog-hold.ts';
import { commandFailureText, } from './daily-update-peer-hold.ts';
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
 Reads what this run held back from the record at its current file name.

 @param effects - the outside world

 @param recordPath - the repository-relative path of the record

 @returns the record, empty when the file does not exist or cannot be read

 @example
 ```ts
 const record = await readTheHoldRecord({ effects, recordPath: '.cache/chromapm-daily-update-holds.json', },);
 ```
 */
async function readTheHoldRecord({
  effects,
  recordPath,
}: {
  readonly effects: DailyUpdateEffects;
  readonly recordPath: string;
},): Promise<ReturnType<typeof holdRecordOf>> {
  /**
   The record file's text, as the effects read it.
   */
  const text = await effects.readText(absoluteOf({
    repository: effects.repository,
    repositoryPath: recordPath,
  },),);
  return holdRecordOf(text,);
}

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
  readonly held: readonly HeldAtVersion[];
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

//region The install a failed step leaves

/**
 The sentence the owner reads when the install was made from the lock the failed step's files were put back from.
 */
const INSTALL_BACK_IN_STEP = 'The dependencies were installed again from the lock as it was put back, so `node_modules` '
  + 'holds what `pnpm-lock.yaml` names again.';

/**
 Puts the machine's install back in step with the lock a failed step's files were put back from, and says how that went.

 A command that lays the dependency tree down and then fails leaves `node_modules` installed from a lock the restore no
 longer holds: pnpm writes the lock it installed into `node_modules/.pnpm/lock.yaml`, and putting a tracked file back
 writes the tracked file alone (`doc/troubleshooting/pnpm-frozen-install-validation-drift.md`, "An install ahead of the
 lock after a failed daily update, 2026-11-30"). So the install runs from the restored lock before the step's problem is
 reported. An install that fails says the tree is not known to be in step, because a pnpm failure can come before it lays
 anything down, as a resolution refused over peers does.

 @param effects - the outside world

 @param group - the group whose step failed, for the words the owner reads

 @returns the sentence the owner reads about the install: the one saying it is back in step, or the one naming an install
   that failed too and the state the machine is left in

 @example
 ```ts
 const said = await installAgainFromTheRestoredLock({ effects, group, },);
 ```
 */
async function installAgainFromTheRestoredLock({
  effects,
  group,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
},): Promise<string> {
  effects.log(`installing again from the lock as it was put back: ${INSTALL_AGAIN_FROM_THE_RESTORED_LOCK.label}`,);
  /**
   What the install answered.
   */
  const outcome = await effects.runCommand(INSTALL_AGAIN_FROM_THE_RESTORED_LOCK,);
  if (outcome.exitCode === 0)
    return INSTALL_BACK_IN_STEP;
  return `${group.name}: installing again from the lock it just put back failed too, so the install stands as that `
    + `command left it and is not known to match \`pnpm-lock.yaml\`: ${
      commandFailureText({
        command: INSTALL_AGAIN_FROM_THE_RESTORED_LOCK,
        outcome,
      },)
    }`;
}

/**
 Joins what the night says about a failed step: the sentence about the step and its files, then what became of the
 install.

 @param failure - the sentence about the step and its files, empty when an earlier command of this run said it already

 @param install - what became of the install, empty when the group laid nothing down before the restore

 @returns the problem text, empty when there is nothing to report

 @example
 ```ts
 problemText({ failure: 'the step failed', install: INSTALL_BACK_IN_STEP, },);
 ```
 */
function problemText({
  failure,
  install,
}: {
  readonly failure: string;
  readonly install: string;
},): string {
  return [
    failure,
    install,
  ]
    .filter(function said(line,) {
      return line !== '';
    },)
    .join(' ',);
}

//endregion The install a failed step leaves

//region A group's steps

/**
 Runs the steps of a group in order, putting files back as each failure requires.

 @param effects - the outside world

 @param group - the group

 @param snapshot - the text each file had before the group began, or `FILE_NOT_THERE` where nothing was

 @param baseHead - the branch head the snapshot was taken at

 @returns the problems found, whether a hard step ended the group, the tools the steps held apart and the failed steps

 @example
 ```ts
 const { problems, ended, heldTools, failedSteps, } = await runSteps({ effects, group, snapshot, baseHead, },);
 ```
 */
export async function runSteps({
  effects,
  group,
  snapshot,
  baseHead,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly baseHead: string;
},): Promise<{
  readonly problems: readonly string[];
  readonly ended: boolean;
  readonly heldTools: readonly HeldTools[];
  readonly failedSteps: readonly FailedStep[];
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
   The steps that failed on a command, in the order they ran.
   */
  const failedSteps: FailedStep[] = [];
  /**
   The record as the machine left it, which says when a hold this run meets first started.
   */
  const record = (group.peerHold === undefined)
    ? NO_HOLDS
    : await readTheHoldRecord({
      effects,
      recordPath: group.peerHold
        .record,
    },);
  /**
   Every family this run put back, in the order the commands met them.
   */
  const held: HeldAtVersion[] = [];
  /**
   Names already reported, so a family met twice is still said once.
   */
  const reported = new Set<string>();
  /**
   Whether a command that lays the dependency tree down has run since the group began: every restore after one leaves the
   install the machine holds ahead of the files it writes back. Kept in one field the loop below sets and every restore
   reads.
   */
  const install = { hasRun: false, };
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
        record,
        snapshot,
      },);
      if ((run.problem !== '') && (run.failure !== undefined)) {
        /**
         The command and outcome that failed.
         */
        const failed = run.failure;
        /**
         The failed command, as the run logs it.
         */
        const failedCommand = failed.command;
        /**
         What the failed command answered.
         */
        const failedOutcome = failed.outcome;
        failedSteps.push({
          groupName: group.name,
          stepName: step.name,
          commandLabel: failedCommand.label,
          exitCode: failedOutcome.exitCode,
          timedOut: failedOutcome.timedOut,
          outputTail: failedOutcome.outputTail,
        },);
      }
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
      // A command that lays the dependency tree down and then fails leaves an install the restore below does not put
      // back: pnpm's record of the lock it installed is no tracked file anyone writes. The group keeps that state from
      // the first such command on, so a later failure that lays nothing down still meets it.
      if (run.installed === true)
        install.hasRun = true;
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
          baseHead,
        },);
        /**
         What the night says about the install: the sentence about the install that ran, or about one that failed too.
         */
        const said = install.hasRun ? await installAgainFromTheRestoredLock({
          effects,
          group,
        },) : '';
        return {
          problem: problemText({
            failure: alreadySaid
              ? ''
              : `${group.name}: "${step.name}" failed and its files were put back; the rest of the group went on. ${run.problem}`,
            install: said,
          },),
          ended: false,
        };
      }
      await restoreFiles({
        effects,
        snapshot,
        baseHead,
      },);
      /**
       What the night says about the install: the sentence about the install that ran, or about one that failed too.
       */
      const said = install.hasRun ? await installAgainFromTheRestoredLock({
        effects,
        group,
      },) : '';
      return {
        problem: problemText({
          failure: alreadySaid
            ? ''
            : `${group.name}: "${step.name}" failed, so nothing from this group was landed and its files were put back. ${run.problem}`,
          install: said,
        },),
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
        failedSteps,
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
    failedSteps,
  };
}

//endregion A group's steps
