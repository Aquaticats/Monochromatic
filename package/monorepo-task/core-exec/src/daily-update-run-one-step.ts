/**
 One step's commands, in order, and what a failed one says: the problem the owner reads, and whether the step goes on.

 Kept beside `daily-update-run-steps.ts`, which runs a group's steps through {@link runStep}, so each file stays inside
 the line budget; a command that can hold a tool is in `daily-update-run-held.ts`, which this file calls.

 @module
 */

import type { FileText, } from './daily-update-file-absence.ts';
import { oneAfterAnother, } from './daily-update-one-after-another.ts';
import {
  atStepStart,
  type UpdateGroup,
  type UpdateStep,
} from './daily-update-plan.ts';
import type {
  CommandRun,
  DailyUpdateEffects,
  HeldTools,
} from './daily-update-run-types.ts';
import { commandFailureText, } from './daily-update-peer-hold.ts';
import { runWithHold, } from './daily-update-run-with-hold.ts';
import type { holdRecordOf, } from './daily-update-hold-record.ts';
import {
  runHoldingFailedTools,
  runHoldingTools,
  runSettlingTheHold,
} from './daily-update-run-held.ts';

//region One step

/**
 Runs one step's commands in order, and reads what a command that can hold tools says about the ones it held.

 @param effects - the outside world

 @param step - the step to run

 @param group - the group it belongs to

 @param record - what the record says the machine already held back

 @param snapshot - the text each file had before the group began

 @returns a problem text when a command failed, empty when every command succeeded, the family a hold put back, the
   sentences the owner reads about what a command held, and the tools this step held

 @example
 ```ts
 const run = await runStep({ effects, step, group, record, snapshot, },);
 ```
 */
export async function runStep({
  effects,
  step,
  group,
  record,
  snapshot,
}: {
  readonly effects: DailyUpdateEffects;
  readonly step: UpdateStep;
  readonly group: UpdateGroup;
  readonly record: ReturnType<typeof holdRecordOf>;
  readonly snapshot: ReadonlyMap<string, FileText>;
},): Promise<CommandRun> {
  /**
   The tools this step's commands held, one entry per command that held any.
   */
  const held: HeldTools[] = [];
  /**
   Sentences the owner reads about a hold, which fail nothing.
   */
  const told: string[] = [];
  /**
   The family the step's commands held back and then went through with, in the order the commands met them.
   */
  const families: NonNullable<CommandRun['hold']>[] = [];
  /**
   Whether a command that lays the dependency tree down has started, which is what a restore afterwards leaves ahead of
   the files it writes back. Kept in one field the loop below sets and the answers below read.
   */
  const install = { hasRun: false, };
  /**
   When this step starts, which is after everything the steps before it resolved.
   */
  const stepStart = new Date();
  // Commands of one step depend on each other, so they run one after another and the first failure stops the rest.
  for await (const run of oneAfterAnother({
    items: step.commands
      .map(function givenItsInstant(command,) {
        return atStepStart({
          command,
          stepStart,
        },);
      },),
    run: async function runOne(command,): Promise<CommandRun> {
      if (command.installsDependencies === true)
        install.hasRun = true;
      if (command.holdsTools === true) {
        return await runHoldingTools({
          effects,
          group,
          command,
          held,
          told,
        },);
      }
      // The install of a toolchain reads each failed row from the command's own machine-readable answer and puts that
      // row back alone; a plan-ahead refusal inside it is still the earlier hold's echo.
      if (command.putsFailedToolsBackIn !== undefined) {
        return await runHoldingFailedTools({
          effects,
          group,
          command,
          held,
          told,
          snapshot,
        },);
      }
      // The command that settles the toolchain refuses a plan a hold left ahead of the lock, and that refusal is the
      // hold's echo rather than a second failure.
      if ((command.refusesAPlanAheadOfTheLock === true) && (held.length > 0)) {
        return await runSettlingTheHold({
          effects,
          group,
          command,
          held,
          told,
        },);
      }
      // A group that names no hold runs its commands as they are: no reader, no retry, no catalog edit.
      return (group.peerHold === undefined)
        ? runPlain({
          effects,
          command,
        },)
        : runWithHold({
          effects,
          group,
          command,
          record,
        },);
    },
  },)) {
    // What a command tells that fails nothing is kept whatever the rest of the step does: a held family is news on the
    // night a later command of the same step fails for another reason too.
    if (run.told !== undefined)
      told.push(...run.told,);
    if (run.hold !== undefined)
      families.push(run.hold,);
    if (run.problem !== '') {
      /**
       The family the step held back last, which the failing command does not take away.
       */
      const heldFamily = families.at(-1,);
      return {
        ...run,
        ...(told.length === 0 ? {} : { told, }),
        ...(held.length === 0 ? {} : { held, }),
        ...(heldFamily === undefined ? {} : { hold: heldFamily }),
        ...(install.hasRun ? { installed: true, } : {}),
      };
    }
  }
  /**
   The family the step's last holding command put back.
   */
  const heldFamily = families.at(-1,);
  return {
    problem: '',
    ...(told.length === 0 ? {} : { told, }),
    ...(held.length === 0 ? {} : { held, }),
    ...(heldFamily === undefined ? {} : { hold: heldFamily }),
    ...(install.hasRun ? { installed: true, } : {}),
  };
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
  return {
    problem: commandFailureText({
      command,
      outcome,
    },),
    failure: {
      command,
      outcome,
    },
  };
}

//endregion One step
