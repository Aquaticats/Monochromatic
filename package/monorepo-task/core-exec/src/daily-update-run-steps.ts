/**
 The daily update's steps: one step's commands in order, and a group's steps with each failure's restore.

 Kept beside `daily-update-run.ts` so the runner that decides a group's fate stays inside the file's line budget; the
 runner re-exports both functions.

 @module
 */

import type { FileText, } from './daily-update-file-absence.ts';
import { oneAfterAnother, } from './daily-update-one-after-another.ts';
import type {
  UpdateGroup,
  UpdateStep,
} from './daily-update-plan.ts';
import { restoreFiles, } from './daily-update-restore-files.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 Runs one step's commands in order.

 @param effects - the outside world

 @param step - the step

 @returns a problem text when a command failed, empty when every command succeeded

 @example
 ```ts
 const problem = await runStep({ effects, step, },);
 ```
 */
export async function runStep({
  effects,
  step,
}: {
  readonly effects: DailyUpdateEffects;
  readonly step: UpdateStep;
},): Promise<string> {
  // Commands of one step depend on each other, so they run one after another and the first failure stops the rest.
  for await (const {
    command,
    outcome,
  } of oneAfterAnother({
    items: step.commands,
    run: async function runLogged(toRun,) {
      effects.log(`running: ${toRun.label}`,);
      return {
        command: toRun,
        outcome: await effects.runCommand(toRun,),
      };
    },
  },)) {
    if (outcome.exitCode !== 0) {
      /**
       Why the command ended, in words the owner can act on.
       */
      const reason = outcome.timedOut
        ? 'ran past its time bound and was stopped'
        : `exited with status ${outcome.exitCode}`;
      return `\`${command.label}\` ${reason}. Last output:\n${outcome.outputTail}`;
    }
  }
  return '';
}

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
  // Steps depend on each other and a hard failure ends the group, so they run one after another, each with its own restore.
  for await (const result of oneAfterAnother({
    items: group.steps,
    run: async function runAndRestore(step,): Promise<{
      readonly problem: string;
      readonly ended: boolean
    }> {
      /**
       Problem text of the step, empty when it succeeded.
       */
      const problem = await runStep({
        effects,
        step,
      },);
      if (problem === '') {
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
          problem: `${group.name}: "${step.name}" failed and its files were put back; the rest of the group went on. ${problem}`,
          ended: false,
        };
      }
      await restoreFiles({
        effects,
        snapshot,
      },);
      return {
        problem: `${group.name}: "${step.name}" failed, so nothing from this group was landed and its files were put back. ${problem}`,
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
  return {
    problems,
    ended: false,
  };
}
