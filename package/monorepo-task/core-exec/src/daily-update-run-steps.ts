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
import type {
  CommandRun,
  DailyUpdateEffects,
  HeldTools,
} from './daily-update-run-types.ts';
import type { HeldPackage, } from './daily-update-catalog-hold.ts';
import { commandFailureText, runWithHold, } from './daily-update-peer-hold.ts';
import {
  heldToolsSentence,
  installEchoOfTheHold,
  noHeldToolNamed,
  nothingWasLookedUp,
} from './daily-update-held-tool-words.ts';
import {
  readUpdateReport,
  type HeldTool,
} from './daily-update-update-report.ts';
import { absoluteOf, restoreFiles, } from './daily-update-restore-files.ts';
import {
  NO_HOLD_RECORD,
  NO_HOLDS,
  holdRecordOf,
  recordText,
  withHolds,
} from './daily-update-hold-record.ts';

//region One step

/**
 Runs one step's commands in order, and reads what a command that can hold tools says about the ones it held.

 @param effects - the outside world

 @param step - the step to run

 @param group - the group it belongs to

 @param snapshot - the text each of the group's files had before it began

 @param record - what the record says the machine already held back

 @returns a problem text when a command failed, empty when every command succeeded, the family a hold put back, the
   sentences the owner reads about a held tool, and the tools this step held

 @example
 ```ts
 const run = await runStep({ effects, step, group, snapshot, record, },);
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
  /**
   The tools this step's commands held, one entry per command that held any.
   */
  const held: HeldTools[] = [];
  /**
   Sentences the owner reads about a hold, which fail nothing.
   */
  const told: string[] = [];
  // Commands of one step depend on each other, so they run one after another and the first failure stops the rest.
  for await (const run of oneAfterAnother({
    items: step.commands,
    run: async function runOne(command,): Promise<CommandRun> {
      if (command.holdsTools === true) {
        return await runHoldingTools({
          effects,
          group,
          command,
          held,
          told,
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
    if (run.problem !== '') {
      return {
        ...run,
        told: [...told, ...(run.told ?? []),],
        ...(held.length === 0 ? {} : { held, }),
      };
    }
  }
  return {
    problem: '',
    ...(told.length === 0 ? {} : { told, }),
    ...(held.length === 0 ? {} : { held, }),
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
  return { problem: commandFailureText({
    command,
    outcome,
  },), };
}

/**
 Runs a command that can hold the tools whose lookups fail, and reads which ones it held.

 A status that is not the command's held status is a failure as before. Its held status names the tools it held, and the
 lock keeps the row it already held for each, so the step lands and the owner reads which tools are held. A status that
 is the held one with every tool line saying `held` or `pinned` is one night's lookups all failing, which is told as the
 step's failure with why no tool is named for it.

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
async function runHoldingTools({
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
   */
  const reading = readUpdateReport({
    exitCode: outcome.exitCode,
    outputScan: outcome.outputScan,
  },);
  if (reading.kind === 'not-held') {
    return (outcome.exitCode === 0)
      ? { problem: '', }
      : { problem: commandFailureText({
        command,
        outcome,
      },), };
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
    };
  }
  held.push({
    commandLabel: command.label,
    tools: reading.tools,
    unread: reading.unread,
  },);
  told.push(
    (reading.tools.length === 0)
      ? noHeldToolNamed({
        groupName: group.name,
        commandLabel: command.label,
        unread: reading.unread,
      },)
      : heldToolsSentence({
        groupName: group.name,
        commandLabel: command.label,
        tools: reading.tools,
        unread: reading.unread,
      },),
  );
  return { problem: '', };
}

/**
 The words the install step prints when it stops because the plan is ahead of the lock for entries it could not resolve.

 Quoted from `package/mpm-shadow/cli/src/toolchain/sync/preparing_the_lock.rs`: the message begins with this sentence and
 names each entry it could not resolve as `  <tool id>: <why the lookup failed>`.
 */
const PLAN_AHEAD_REFUSAL = 'mpm-shadow install could not resolve the plan entries the lock lacks';

/**
 One entry the install step's refusal names, as `preparing_the_lock.rs` writes it: two spaces, the tool id and a colon,
 after a line end that the program prints as a newline or as an escaped one.
 */
const NAMED_ENTRY = /(?:^|\n|\\n) +(?<id>[^\s:]+): /gu;

/**
 The held tools an install step's refusal names, when the refusal is the echo of this step's hold.

 @param output - what the install step printed

 @param held - the tools this step held

 @returns the held tools the refusal names, or `undefined` when it names none of them or is another failure

 @example
 ```ts
 const tools = installSaysThePlanIsAhead({ output, held, },);
 ```
 */
export function installSaysThePlanIsAhead({
  output,
  held,
}: {
  readonly output: string;
  readonly held: readonly HeldTool[];
},): readonly HeldTool[] | undefined {
  if (!output.includes(PLAN_AHEAD_REFUSAL,))
    return undefined;
  /**
   The tool ids the refusal names.
   */
  const named = new Set([...output.matchAll(NAMED_ENTRY,)].map(function idOf(match,) {
    return match.groups?.id ?? '';
  },),);
  /**
   The held tools among them, in the order this step held them.
   */
  const echoed = held.filter(function isNamed(tool,) {
    return named.has(tool.id,);
  },);
  // A refusal that names no tool this step held is a failure of its own, and the step says so as it did before.
  if ((echoed.length === 0) || (named.size !== echoed.length))
    return undefined;
  return echoed;
}

/**
 Runs the command that settles the toolchain, and reads its refusal of a plan this step's hold left ahead of the lock as
 the echo of that hold rather than a second failure.

 @param effects - the outside world

 @param group - the group the step belongs to

 @param command - the command to run

 @param held - the tools this step held

 @param told - where the sentences the owner reads are collected

 @returns the problem text, empty when the command succeeded or its refusal is the hold's echo

 @example
 ```ts
 await runSettlingTheHold({ effects, group, command, held, told, },);
 ```
 */
async function runSettlingTheHold({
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
  if (named === undefined) {
    return { problem: commandFailureText({
      command,
      outcome,
    },), };
  }
  told.push(installEchoOfTheHold({
    groupName: group.name,
    commandLabel: command.label,
    tools: named,
  },),);
  return { problem: '', };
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
      // What a step held apart is told and kept whatever the rest of the step does: a held tool is news on the night the
      // group fails for another reason too.
      if (run.held !== undefined)
        heldTools.push(...run.held,);
      if (run.told !== undefined)
        problems.push(...run.told,);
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
