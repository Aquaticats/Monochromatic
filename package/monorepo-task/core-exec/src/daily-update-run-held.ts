/**
 The commands of a step that can hold a tool: the update that holds the tools whose lookups failed and goes on, and the
 install that refuses a plan those holds left ahead of the lock.

 Kept beside `daily-update-run-one-step.ts`, which dispatches to them, so each file stays inside the line budget; the
 report reading is `daily-update-update-report.ts` and the words a hold is left in are
 `daily-update-held-tool-words.ts`.

 @module
 */

import type {
  UpdateGroup,
  UpdateStep,
} from './daily-update-plan.ts';
import type {
  CommandRun,
  DailyUpdateEffects,
  HeldTools,
} from './daily-update-run-types.ts';
import { commandFailureText, } from './daily-update-peer-hold.ts';
import {
  heldToolsSentence,
  installEchoOfTheHold,
  noHeldToolNamed,
  notCleanNight,
  nothingWasLookedUp,
} from './daily-update-held-tool-words.ts';
import {
  installSaysThePlanIsAhead,
  NOT_THE_HOLDS_ECHO,
  readUpdateReport,
} from './daily-update-update-report.ts';

//region The update that holds

/**
 Runs a command that can hold the tools whose lookups fail, and reads which ones it held.

 A status that is not the command's held status is a failure as before. Its held status names the tools it held, and the
 lock keeps the row it already held for each, so the step lands and the owner reads which tools are held. A held status
 whose every tool line says `held` or `pinned` is one night's lookups all failing, which is told as the step's failure
 with why no tool is named for it.

 @param effects - the outside world

 @param group - the group the step belongs to

 @param command - the command to run

 @param held - where the tools it held are collected

 @param told - where the sentences the owner reads are collected

 @returns the problem text, empty when the command held tools and every other tool went on

 @example
 ```ts
 await runHoldingTools({ effects, group, command, held, told, },);
 ```
 */
export async function runHoldingTools({
  effects,
  group,
  command,
  held,
  told,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly command: UpdateStep['commands'][number];
  readonly held: HeldTools[];
  readonly told: string[];
},): Promise<CommandRun> {
  effects.log(`running: ${command.label}`,);
  /**
   What the command answered.
   */
  const outcome = await effects.runCommand(command,);
  /**
   What its status and its `held` lines say.

   The report is read from the command's recovered standard output alone: the task runner writes its lifecycle lines
   around it to standard error, and those are no lines of the report.
   */
  const reading = readUpdateReport({
    exitCode: outcome.exitCode,
    outputScan: outcome.outputScanStandardOutput,
  },);
  if (reading.kind === 'not-held') {
    return (outcome.exitCode === 0)
      ? { problem: '', }
      : {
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
  if (reading.kind === 'nothing-was-looked-up') {
    // One event, told as the step's failure with why no tool is named as held for it.
    return {
      problem: `${commandFailureText({
        command,
        outcome,
      },)}\n${
        nothingWasLookedUp({
          groupName: group.name,
          commandLabel: command.label,
          tools: reading.tools,
        },)
      }`,
      failure: {
        command,
        outcome,
      },
    };
  }
  held.push({
    commandLabel: command.label,
    tools: reading.tools,
    unread: reading.unread,
  },);
  // The journal keeps the night whole: which tools were held, the reason each was given and every line the run could not
  // read. The desktop hears of a held tool once, when its first issue is opened, so a hold that lasts a week does not
  // stand on it every morning.
  effects.log(heldToolsSentence({
    groupName: group.name,
    commandLabel: command.label,
    tools: reading.tools,
    unread: reading.unread,
  },),);
  /**
   Whether the report named no held tool this run could read.
   */
  const namedNone = reading.tools
    .length
    === 0;
  /**
   Whether it held a line this run could not read.
   */
  const heldUnread = reading.unread
    .length
    > 0;
  if (namedNone) {
    told.push(noHeldToolNamed({
      groupName: group.name,
      commandLabel: command.label,
      unread: reading.unread,
    },),);
  }
  else if (heldUnread) {
    told.push(notCleanNight({
      groupName: group.name,
      commandLabel: command.label,
      unread: reading.unread,
    },),);
  }
  return { problem: '', };
}

//endregion The update that holds

//region The install that echoes the hold

/**
 Runs the command that settles the toolchain, and reads its refusal of a plan this step's hold left ahead of the lock as
 the echo of that hold rather than a second failure.

 `chromapm install` never holds a tool: an entry the lock has no row for is resolved by the install itself, so a lookup
 that fails there stops it before anything is written or installed (`package/chromapm/cli/README.md`, "Installing a
 plan that is ahead of the lock"). That is the same hold showing, and it costs nothing: the lock the update wrote lands,
 and the tools that moved are installed on the next night whose lookup of the held tool succeeds.

 @param effects - the outside world

 @param group - the group the step belongs to

 @param command - the command to run

 @param held - the tools this step held, one entry per command that held any

 @param told - where the sentences the owner reads are collected

 @returns the problem text, empty when the command succeeded or its refusal is the hold's echo

 @example
 ```ts
 await runSettlingTheHold({ effects, group, command, held, told, },);
 ```
 */
export async function runSettlingTheHold({
  effects,
  group,
  command,
  held,
  told,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly command: UpdateStep['commands'][number];
  readonly held: readonly HeldTools[];
  readonly told: string[];
},): Promise<CommandRun> {
  effects.log(`running: ${command.label}`,);
  /**
   What the command answered.
   */
  const outcome = await effects.runCommand(command,);
  if (outcome.exitCode === 0)
    return { problem: '', };
  /**
   The held tools its refusal names, when the refusal is this step's hold showing.
   */
  const named = installSaysThePlanIsAhead({
    output: outcome.outputScan,
    held: held.flatMap(function toolsOf(entry,) {
      return entry.tools;
    },),
  },);
  if (named === NOT_THE_HOLDS_ECHO) {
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
  told.push(installEchoOfTheHold({
    groupName: group.name,
    commandLabel: command.label,
    tools: named,
  },),);
  return { problem: '', };
}

//endregion The install that echoes the hold
