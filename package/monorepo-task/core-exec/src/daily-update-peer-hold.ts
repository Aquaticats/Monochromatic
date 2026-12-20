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
import type { UpdateCommand, } from './daily-update-plan.ts';
import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import { absoluteOf, } from './daily-update-restore-files.ts';
import {
  type HeldAtVersion,
  type HeldPackage,
  NOT_REWRITTEN,
  withCatalogValue,
} from './daily-update-catalog-hold.ts';
import type { PeerConflict, } from './daily-update-peer-conflict.ts';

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
   The command and outcome that failed, absent when the command succeeded.
   */
  readonly failure?: {
    readonly command: UpdateCommand;
    readonly outcome: CommandOutcome;
  };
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
    readonly held: readonly HeldAtVersion[];
    /**
     The sentence the owner reads, which the journal, the notification and the commit all carry.
     */
    readonly sentence: string;
    /**
     What pnpm printed, which the record keeps so a person can read the whole of it later; absent for a hold a patch
     entry's exact version made before pnpm ran.
     */
    readonly conflict?: PeerConflict;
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
 Reads one of the group's files as it stands just before a hold writes one, so an entry a merge added since the group
 began is carried into the hold's text and not written over.

 @param effects - the outside world

 @param repositoryPath - the repository-relative path

 @returns the text, or `FILE_NOT_THERE` when nothing is at that path

 @example
 ```ts
 await currentTextOf({ effects, repositoryPath: 'pnpm-workspace.yaml', },);
 ```
 */
export async function currentTextOf({
  effects,
  repositoryPath,
}: {
  readonly effects: DailyUpdateEffects;
  readonly repositoryPath: string;
},): Promise<FileText> {
  return await effects.readText(absoluteOf({
    repository: effects.repository,
    repositoryPath,
  },),);
}

/**
 Reads one of the group's files as the group found it.

 @param effects - the outside world

 @param snapshot - the text each of the group's files had before it began

 @param repositoryPath - the repository-relative path

 @returns the text, or `FILE_NOT_THERE` when nothing was at that path

 @throws Error when the group's snapshot holds no entry for the path, which is a plan the run cannot honour

 @example
 ```ts
 snapshotTextOf({ effects, snapshot, repositoryPath: 'pnpm-workspace.yaml', });
 ```
 */
export function snapshotTextOf({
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

 @example
 ```ts
 await writeGroupFile({ effects, repositoryPath: 'pnpm-workspace.yaml', text, },);
 ```
 */
export async function writeGroupFile({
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

 @example
 ```ts
 await liftHold({ effects, repositoryPath: 'pnpm-workspace.yaml', held, },);
 ```
 */
export async function liftHold({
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
