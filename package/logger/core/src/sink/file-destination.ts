/**
 Project-first default destination selection, with strict explicit destinations. @module
 */
import { stat, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { reportLoggerFallback, } from '../error-format.ts';
import { probeLogDirectory, } from './file-open.ts';
import {
  findNodeModulesUp,
  NO_NODE_MODULES_FOUND,
} from './file-project.ts';
import { userLogDirectory, } from './file-state.ts';

//region A failed project directory is reported, and nothing redirects a caller-selected destination.
/**
 Probe user state before records are written there.

 The directory is verified,
 not a log file,
 because the sink creates its file only on first record.

 @returns Verified user state directory.
 */
async function probeUserState(): Promise<string> {
  /**
   User state is resolved only when no project directory takes the records.
   */
  const directory = userLogDirectory();
  await probeLogDirectory(directory,);
  return directory;
}

/**
 Select a default project directory or fall back to verified user state.

 A program started outside every project keeps its records in user state without a word,
 because that is their ordinary place then.
 A project directory that cannot take records is reported with its reason.

 The returned directory receives the sink's day directories;
 the log file itself appears only with the first record.

 @returns Verified directory owned by this sink's process tree.

 @example
 ```ts
 const directory = await resolveDefaultLogDirectory();
 ```
 */
export async function resolveDefaultLogDirectory(): Promise<string> {
  /**
   Nearest project dependency directory or the explicit missing-project sentinel.
   */
  const nodeModules = await findNodeModulesUp({
    cwd: process.cwd(),
    stat,
    dirname,
    join,
  },);
  if (nodeModules === NO_NODE_MODULES_FOUND)
    return await probeUserState();
  /**
   Existing default project location remains first choice.
   */
  const projectDirectory = join(
    nodeModules,
    '.monochromatic',
  );
  try {
    await probeLogDirectory(projectDirectory,);
    return projectDirectory;
  }
  catch (error: unknown) {
    /**
     Verified place the records go to in the failed project directory's stead.
     */
    const directory = await probeUserState();
    reportLoggerFallback({
      directory,
      reason: `Project directory ${JSON.stringify(projectDirectory,)}: ${caughtValueText(error,)}`,
    },);
    return directory;
  }
}
//endregion
