/**
 Making one run's scratch folder before its unit starts, and the answer a start refuses when it cannot: the folder a run writes in is
 the folder its launcher clears, so a start that cannot make it starts nothing else.

 The naming and the clearing are `./scratch-folder-of-a-run.ts`: this module makes what that one names, and the clearing it names is
 what makes a link under the folder's name a start's stop rather than a folder to write through.

 @module
 */

import {
  lstat,
  mkdir,
} from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { StartRefusedError, } from './pi-start-check.ts';
import {
  MISSING_PATH_CODE,
  namedScratchFolderOfARun,
  ScratchFolderNotNamedError,
} from './scratch-folder-of-a-run.ts';

/**
 What became of one run's scratch folder as its start made it, and the line the launcher prints about it.

 A folder that was already there is the run's own folder and is left as it is, which is what a resumed run and a run of a name whose
 earlier attempt left a `keep/` meet.
 */
export type ScratchFolderMade = {
  /**
   The folder the run writes in.
   */
  readonly folder: string;

  /**
   Whether this start made the folder or found it there.
   */
  readonly action: 'made' | 'already-there';

  /**
   The line that says what this start did with the folder.
   */
  readonly line: string;
};

/**
 A start whose run was given no folder it could write in.

 The launcher starts no unit when this is thrown, and it makes nothing else either: a run told a folder it cannot write in would write
 its build folders and checkouts where its launcher's clearing never looks.
 */
export class ScratchFolderNotMadeError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ScratchFolderNotMadeError';

  /**
   The folder the run was to write in, named for a reader.
   */
  readonly folder: string;

  /**
   Builds the failure.

   @param folder - the folder the run was to write in

   @param reason - what is in the way, or what the operating system answered

   @param cause - the caught value, so a caller can read its `code` rather than parse the message

   @example
   ```ts
   throw new ScratchFolderNotMadeError({ folder: '/home/a/temp/agent/a-scratch', reason: 'it is a symbolic link, and a run writes through no link', },);
   ```
   */
  constructor({
    folder,
    reason,
    cause,
  }: {
    readonly folder: string;
    readonly reason: string;
    readonly cause?: unknown
  },) {
    super(
      `the scratch folder ${folder} for this run could not be made, so no run was started: ${reason}`,
      (cause === undefined) ? undefined : { cause, },
    );
    this.folder = folder;
  }
}

/**
 Makes the folder one run's scratch lives in, the way the launcher makes the run's own folder in the runs folder.

 The folder is made before the unit starts and named to the run in the run's first prompt, so the folder a run writes in is the folder
 its launcher clears. An entry already under the folder's name is left exactly as it is: a resumed run, and a run of a name whose
 earlier attempt left a `keep/`, each find the folder of that name there, and making it would replace nothing worth replacing.

 That entry is read without following anything first: a link under the folder's name is refused rather than written through, because
 the clearing never follows a link either, so a run writing through one writes where its folder is never cleared.

 The mode is whatever the umask gives, as the run folder's is: nothing private is written here by the launcher, and a run that wants
 a folder of its own mode makes it.

 @param agentScratchFolder - the folder every run's scratch lives in, which is absolute

 @param runName - the run's name, which names its scratch folder

 @returns the folder, whether this start made it, and the line that says so

 @throws ScratchFolderNotNamedError when no folder may be named: a home that is not absolute, an empty name, or a name holding a
 path separator

 @throws ScratchFolderNotMadeError when the folder cannot be made, or when what stands under its name is a link or is not a folder

 @example
 ```ts
 const made = await makeScratchFolderOfARun({ agentScratchFolder: '/home/a/temp/agent', runName: 'copy-route', },);
 ```
 */
export async function makeScratchFolderOfARun({
  agentScratchFolder,
  runName,
}: {
  readonly agentScratchFolder: string;
  readonly runName: string;
},): Promise<ScratchFolderMade> {
  /**
   The folder this run's agent writes in.
   */
  const folder = namedScratchFolderOfARun({
    agentScratchFolder,
    runName,
  },);
  try {
    // Read without following anything first, so a folder that is there is reported as one rather than made again: `mkdir` with
    // `recursive` answers nothing about whether it made the folder, and a run reading a line about a folder this start did not make
    // would be told the wrong thing.
    /**
     What stands under the folder's name, read without following it, when anything does.
     */
    const there = await lstat(folder,);
    if (there.isSymbolicLink()) {
      throw new ScratchFolderNotMadeError({
        folder,
        reason: 'it is a symbolic link, and this run writes through no link: the clearing that follows this run never follows one either',
      },);
    }
    if (!there.isDirectory()) {
      throw new ScratchFolderNotMadeError({
        folder,
        reason: 'the path is not a folder, so the run has nowhere of its own to write: what is there belongs to somebody else',
      },);
    }
    return {
      folder,
      action: 'already-there',
      line: `scratch folder: ${folder} was already there, and is left as it is`,
    };
  }
  catch (error) {
    if (error instanceof ScratchFolderNotMadeError) {
      throw error;
    }
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw new ScratchFolderNotMadeError({
        folder,
        // The caught value's own text, which for a failure of the operating system names the call and the path it was about.
        reason: caughtValueText(error,),
        cause: error,
      },);
    }
  }
  try {
    await mkdir(
      folder,
      { recursive: true, },
    );
  }
  catch (error) {
    throw new ScratchFolderNotMadeError({
      folder,
      reason: caughtValueText(error,),
      cause: error,
    },);
  }
  return {
    folder,
    action: 'made',
    line: `scratch folder: ${folder} was made, and the run reads its path in its first prompt`,
  };
}

/**
 The step of a start that makes the run's scratch folder, or refuses the start with the message every other refusal uses.

 A start has no run folder and no unit when the folder cannot be made, which is what every other refusal of a start leaves behind.

 @param agentScratchFolder - the folder every run's scratch lives in, which is absolute

 @param runName - the run's name, which names its scratch folder

 @returns the folder, whether this start made it, and the line that says so

 @throws StartRefusedError when no folder may be named, or when the folder cannot be made, carrying the reason in the shape a
 refused start prints

 @example
 ```ts
 const made = await makeScratchFolderOfAStart({ agentScratchFolder: '/home/a/temp/agent', runName: 'copy-route', },);
 ```
 */
export async function makeScratchFolderOfAStart({
  agentScratchFolder,
  runName,
}: {
  readonly agentScratchFolder: string;
  readonly runName: string;
},): Promise<ScratchFolderMade> {
  try {
    return await makeScratchFolderOfARun({
      agentScratchFolder,
      runName,
    },);
  }
  catch (error) {
    // A name no folder may be named from, and a folder that cannot be made, are both a start that made nothing: the checks refuse
    // the first before this step runs, so this is the same sentence a step later, and the second is the folder itself.
    if (!((error instanceof ScratchFolderNotMadeError) || (error instanceof ScratchFolderNotNamedError))) {
      throw error;
    }
    throw new StartRefusedError(`${runName} was not started:\n${error.message}`,);
  }
}
