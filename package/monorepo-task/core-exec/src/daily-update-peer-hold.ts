/**
 The dependency group's answer to a resolution pnpm refused over peer dependencies: put the family the conflict names back
 to the version the lock already held, try the command again, take the hold out, and hand the family's sentence back so the
 owner reads it once.

 The hold is not a declaration the run lands. It is written for the length of one retry and lifted before the group's files
 are read for the commit, because the lock keeps the held version while the catalog keeps saying what the repository means;
 that is also what lets the next night move the family again by itself, with nothing to delete.

 A conflict the run cannot trace to a catalog entry fails the command that met it: the owner reads pnpm's own words and the
 reason no family could be put back, and the group then does what its remaining steps decide. Since the daily update installs
 again from the lock a failed step put back (`daily-update-run-steps.ts`), the tail of that night reads the version the lock
 names rather than the one the failed resolution left installed, so such a night can land where it once failed whole.

 @module
 */

import type {
  DailyUpdateEffects,
  CommandOutcome,
} from './daily-update-run-types.ts';
import type {
  UpdateCommand,
  UpdateGroup,
} from './daily-update-plan.ts';
import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import { absoluteOf, } from './daily-update-restore-files.ts';
import {
  type HeldPackage,
  NOT_REWRITTEN,
  planHold,
  withCatalogValue,
} from './daily-update-catalog-hold.ts';
import {
  NO_PEER_CONFLICT,
  PEER_ISSUES_CODE,
  type PeerConflict,
  peerConflictOf,
} from './daily-update-peer-conflict.ts';
import { holdSentence, } from './daily-update-hold-words.ts';
import {
  firstHeldAtOf,
  type HoldRecord,
  NO_FIRST_HELD_AT,
} from './daily-update-hold-record.ts';

//region Types

/**
 What one command of a group's step did, and what it held back when a conflict named a family it could put back.
 */
export type CommandRun = {
  /**
   The problem the owner reads, empty when the command succeeded and nothing failed.
   */
  readonly problem: string;
  /**
   Sentences the owner reads about a family this command held, which fail nothing.
   */
  readonly told?: readonly string[];
  /**
   The family this command held back, when a conflict named one it could put back and the command then went through.
   */
  readonly hold?: {
    /**
     The packages put back, with the version each was kept at.
     */
    readonly held: readonly HeldPackage[];
    /**
     The sentence the owner reads, which the journal, the notification and the commit all carry.
     */
    readonly sentence: string;
    /**
     What pnpm printed, which the record keeps so a person can read the whole of it later.
     */
    readonly conflict: PeerConflict;
  };
};

//endregion Types

//region The words a failed command is reported in

/**
 How one failed command reads in the journal, the notification and the commit.

 @param command - the command that failed

 @param outcome - what it answered

 @returns the sentence, with the end of its output

 @example
 ```ts
 commandFailureText(command, outcome); // '`pants --no-pantsd export-codegen //:deps.update` exited with status 1. Last output: ...'
 ```
 */
export function commandFailureText({
  command,
  outcome,
}: {
  readonly command: UpdateCommand;
  readonly outcome: CommandOutcome;
},): string {
  /**
   Why the command ended, in words the owner can act on.
   */
  const reason = outcome.timedOut
    ? 'ran past its time bound and was stopped'
    : `exited with status ${outcome.exitCode}`;
  return `\`${command.label}\` ${reason}. Last output:\n${outcome.outputTail}`;
}

//endregion The words a failed command is reported in

//region Writing and lifting the hold

/**
 Reads one of the group's files as the group found it.

 @param effects - the outside world

 @param snapshot - the text each of the group's files had before it began

 @param repositoryPath - the repository-relative path

 @returns the text, or `FILE_NOT_THERE` when nothing was at that path

 @throws Error when the group's snapshot holds no entry for the path, which is a plan the run cannot honour
 */
function snapshotTextOf({
  effects,
  snapshot,
  repositoryPath,
}: {
  readonly effects: DailyUpdateEffects;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly repositoryPath: string;
},): FileText {
  /**
   The absolute path the group's snapshot keys.
   */
  const absolutePath = absoluteOf({
    repository: effects.repository,
    repositoryPath,
  },);
  /**
   What the file held, or the absence it held.
   */
  const text = snapshot.get(absolutePath,);
  if (text === undefined) {
    throw new Error(
      `the group's snapshot holds no text for ${repositoryPath}, which a hold reads before it writes one`,
    );
  }
  return text;
}

/**
 Writes a text into one of the group's files.

 @param effects - the outside world

 @param repositoryPath - the repository-relative path

 @param text - the text to write
 */
async function writeGroupFile({
  effects,
  repositoryPath,
  text,
}: {
  readonly effects: DailyUpdateEffects;
  readonly repositoryPath: string;
  readonly text: string;
},): Promise<void> {
  await effects.writeText({
    absolutePath: absoluteOf({
      repository: effects.repository,
      repositoryPath,
    },),
    text,
  },);
}

/**
 Puts every held package's catalog value back to what the workspace declared before the hold, on the file as it stands,
 so a rewrite another command made to the same file in between is kept.

 @param effects - the outside world

 @param repositoryPath - the workspace file

 @param held - the packages whose entries to put back
 */
async function liftHold({
  effects,
  repositoryPath,
  held,
}: {
  readonly effects: DailyUpdateEffects;
  readonly repositoryPath: string;
  readonly held: readonly HeldPackage[];
},): Promise<void> {
  /**
   The absolute path of the workspace file.
   */
  const absolutePath = absoluteOf({
    repository: effects.repository,
    repositoryPath,
  },);
  /**
   The file as it stands after the retry, which another command may have rewritten.
   */
  const text = await effects.readText(absolutePath,);
  if (text === FILE_NOT_THERE)
    return;
  await effects.writeText({
    absolutePath,
    text: held.reduce(
      function declareOne(
        acc,
        entry,
      ) {
      /**
       The text with this entry's declared value back, or the text unchanged when the entry is no longer there.
       */
        const restored = withCatalogValue({
          workspaceText: acc,
          name: entry.name,
          value: entry.declared,
        },);
        return (restored === NOT_REWRITTEN) ? acc : restored;
      },
      text,
    ),
  },);
}

//endregion Writing and lifting the hold

//region Running one command with a hold behind it

/**
 Runs one command of a group's step, and answers with the family it held back when pnpm refused a resolution over peers.

 @param effects - the outside world

 @param group - the group that names its hold

 @param command - the command to run

 @param snapshot - the text each of the group's files had before it began

 @param record - what the machine held back on earlier nights

 @returns the problem to report, empty when the command went through, the sentence about the family it held back, which
   fails nothing, and that family

 @example
 ```ts
 const run = await runWithHold({ effects, group, command, snapshot, record, },);
 ```
 */
export async function runWithHold({
  effects,
  group,
  command,
  snapshot,
  record,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly command: UpdateCommand;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly record: HoldRecord;
},): Promise<CommandRun> {
  effects.log(`running: ${command.label}`,);
  /**
   What the command answered the first time.
   */
  const first = await effects.runCommand(command,);
  if (first.exitCode === 0)
    return { problem: '', };
  /**
   The family a hold could name, when the command's output carries pnpm's block.
   */
  const conflict = peerConflictOf(first.outputScan,);
  if (conflict === NO_PEER_CONFLICT)
    return { problem: commandFailureText({
      command,
      outcome: first,
    },), };
  /**
   The workspace file, the lock file and the command that re-records the declarations, all named by the group.
   */
  const {peerHold} = group;
  if (peerHold === undefined)
    return { problem: commandFailureText({
      command,
      outcome: first,
    },), };
  /**
   What the conflict became, read from the lock and the workspace as the group found them.
   */
  /**
   The lock as the group found it, which says which version the family last resolved to.
   */
  const lockText = snapshotTextOf({
    effects,
    snapshot,
    repositoryPath: peerHold.lock,
  },);
  /**
   The declarations as the group found them, which say what the family's floor is.
   */
  const workspaceText = snapshotTextOf({
    effects,
    snapshot,
    repositoryPath: peerHold.declarations,
  },);
  if ((lockText === FILE_NOT_THERE) || (workspaceText === FILE_NOT_THERE)) {
    return {
      problem: `${commandFailureText({
        command,
        outcome: first,
      },)}\n${
        PEER_ISSUES_CODE
      }: the family this conflict names could not be held: ${
        (lockText === FILE_NOT_THERE) ? peerHold.lock : peerHold.declarations
      } was not there when the group began, so nothing says which version to put back or where to say it. Nothing was `
        + 'held back, so the group fails as it did before any run held anything.',
    };
  }
  /**
   What the conflict became: the family to put back, or the reason none can be.
   */
  const plan = planHold({
    conflict,
    lockText,
    workspaceText,
  },);
  if ('cannot' in plan) {
    return {
      problem: `${commandFailureText({
        command,
        outcome: first,
      },)}\n${
        PEER_ISSUES_CODE
      }: the family this conflict names could not be held: ${plan.cannot}. Nothing was held back, so the group fails as it `
        + 'did before any run held anything.',
    };
  }

  await writeGroupFile({
    effects,
    repositoryPath: peerHold.declarations,
    text: plan.pinnedText,
  },);
  effects.log(
    `holding ${plan.held
      .map(function names(entry,) {
      return `${entry.name} at ${entry.kept}`;
    },)
      .join(', ',)} for one retry of ${command.label}`,
  );
  /**
   What the command answered with the family put back.
   */
  const retry = await effects.runCommand(command,);
  await liftHold({
    effects,
    repositoryPath: peerHold.declarations,
    held: plan.held,
  },);
  if (retry.exitCode !== 0) {
    return {
      problem: `${commandFailureText({
        command,
        outcome: first,
      },)}\nPutting ${
        plan.held
          .map(function names(entry,) {
          return `\`${entry.name}\` back to ${entry.kept}`;
        },)
          .join(', ',)
      } did not let it through either: ${commandFailureText({
        command,
        outcome: retry,
      },)}`,
    };
  }
  /**
   Whether the retried command was a stricter form of the group's own re-recording command, such as the frozen install
   whose proof the hold's catalog value would otherwise make hollow.
   */
  const stricterThanRefresh = (command.argv
    .length
    > peerHold.refresh
      .argv
      .length)
    && peerHold.refresh
      .argv
      .every(function sameWord(
        word,
        position,
      ) {
        return command.argv[position] === word;
      },);
  if (stricterThanRefresh) {
    effects.log(`re-recording the declarations with: ${peerHold.refresh
      .label}`,);
    /**
     The re-recording as it answers with the hold lifted.
     */
    const refresh = await effects.runCommand(peerHold.refresh,);
    if (refresh.exitCode !== 0) {
      return {
        problem: `The hold let \`${command.label}\` through, and re-recording the declarations did not: ${
          commandFailureText({
            command: peerHold.refresh,
            outcome: refresh,
          },)
        }`,
      };
    }
    /**
     The command run once more, now that the lock records the declarations the commit carries.
     */
    const proof = await effects.runCommand(command,);
    if (proof.exitCode !== 0) {
      return {
        problem: `The hold let \`${command.label}\` through once, and it refused the tree again after the declarations `
          + `were re-recorded: ${commandFailureText({
            command,
            outcome: proof,
          },)}`,
      };
    }
  }
  /**
   The night an earlier record gave this family, when one did.
   */
  const recordedFirstHeldAt = firstHeldAtOf({
    record,
    names: plan.held
      .map(function names(entry,) {
        return entry.name;
      },),
  },);
  /**
   The sentence the owner reads, which keeps the night an earlier record gave this family.
   */
  const sentence = holdSentence({
    groupName: group.name,
    commandLabel: command.label,
    held: plan.held,
    conflict,
    ...(recordedFirstHeldAt === NO_FIRST_HELD_AT ? {} : { firstHeldAt: recordedFirstHeldAt, }),
  },);
  effects.log(sentence,);
  // The retry went through, so this command failed nothing: the family's sentence is news the owner reads, and a step
  // that failed nothing has no file put back for it.
  return {
    problem: '',
    told: [sentence,],
    hold: {
      held: plan.held,
      sentence,
      conflict,
    },
  };
}

//endregion Running one command with a hold behind it
