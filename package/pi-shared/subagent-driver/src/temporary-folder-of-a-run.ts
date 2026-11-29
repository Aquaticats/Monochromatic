/**
 The folder one run's Pi writes its temporary files in, made inside the run folder before the first start, and the short path the
 programs that run is started with are handed for it.

 Pi keeps a tool output too long for a result in a file under the folder `os.tmpdir()` names
 (`dist/utils/output-files.js:16` in `@earendil-works/pi-coding-agent` 1.5.2), which is `/tmp` unless an environment variable
 names another folder. This machine keeps scratch out of `/tmp`: a reboot wipes it, and every brief sends scratch to
 `${HOME}/temp/agent`. So a run's Pi is given a folder of its own inside the run folder, with mode `0700`, and the variables that
 name it, so no caller passes `TMPDIR` by hand and one run's files live in one folder.

 The variables name a link to that folder rather than the folder itself, because a program that binds a unix socket under its
 temporary folder fails when the path reaches the hundred and eight bytes a socket path holds, and the folder's own path inside the
 run folder is longer than that for every round of this machine whose name is long: Chrome keeps its singleton socket there, so a
 round could not start `agent-browser` at all (`short-path-to-the-temporary-folder-of-a-run.ts`). The files a program writes still
 land in the run folder, and the folder keeps its name and its place there.

 The folder is made, then read without following anything: a link or anything else that is not a folder under the name is refused
 before any mode is set through it. An entry traded for a link between that reading and the mode set is followed by the mode set,
 because the call that would act on an opened folder (`FileHandle.chmod`) is refused by this machine's Node, which runs with the
 permission model; a link planted before the reading never reaches Pi.

 The folder is kept when its run ends: the run's session transcript names the files Pi wrote there, so a reader of that transcript
 follows those paths to what Pi kept.

 @module
 */

import {
  chmod,
  lstat,
  mkdir,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { PiRecord, } from './driver-types.ts';
import { SCRATCH_ROOT_VARIABLE, } from './driver-constants.ts';
import { AGENT_SCRATCH_FOLDER_PARTS, } from './scratch-folder-of-a-run.ts';
import {
  noteTheShortPathThatCannotBeMade,
  noteTheTemporaryFolderThatCannotBeMade,
} from './a-start-that-ended-before-pi.ts';
import {
  ShortPathNotMadeError,
  shortPathToTheTemporaryFolderOfARun,
} from './short-path-to-the-temporary-folder-of-a-run.ts';

//region The folder

/**
 The name the folder carries inside the run folder, which says what it holds to a reader who only lists the folder.
 */
export const TEMPORARY_FOLDER_NAME = 'temporary-files-pi-wrote';

/**
 The mode the folder is given, which rule `ATH` states: its own account reads it, and no other does.
 */
export const TEMPORARY_FOLDER_MODE = 0o700;

/**
 A run that could not give its Pi a folder of its own for the files Pi's tools keep.

 The driver makes the folder after it has checked the run folder, and starts no Pi when it cannot: a Pi with no folder of its own
 would keep a tool's whole output under `/tmp`, which rule `ATH` keeps scratch out of.
 */
export class TemporaryFolderNotMadeError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'TemporaryFolderNotMadeError';

  /**
   The folder the run was to give its Pi, named for a reader.
   */
  readonly folder: string;

  /**
   Builds the failure.

   @param folder - the folder the run was to give its Pi

   @param reason - what the operating system answered, in words that name no value

   @param cause - the caught value, so a caller can read its `code` rather than parse the message

   @example
   ```ts
   throw new TemporaryFolderNotMadeError({ folder: '/runs/a-1/temporary-files-pi-wrote', reason: 'EEXIST: file already exists', },);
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
      `the folder ${folder} for the files this run's Pi writes its temporary files in could not be made, so no Pi was started: ${
        reason
      }`,
      (cause === undefined) ? undefined : { cause, },
    );
    this.folder = folder;
  }
}

/**
 Makes the folder one run's Pi writes its temporary files in.

 The driver calls this after it has checked that the run folder holds nothing of an earlier attempt, because that check refuses a
 run folder holding any entry at all: a folder made before the check would refuse every run of its own.

 The folder is read after it is made and before anything is set through it: a link or anything else that is not a folder under
 the name is refused. An entry traded for a link between that reading and the mode set is not covered, because the call that would
 cover it, `FileHandle.chmod`, is refused by this machine's Node (the permission model forbids `fchmod`).

 @param runFolder - the folder this run writes into

 @param setTheMode - what sets the folder's mode, which a test takes over to make that step fail

 @returns the folder, made and given `TEMPORARY_FOLDER_MODE`

 @throws TemporaryFolderNotMadeError when the folder cannot be made, is a link or something else that is not a folder, or its
 mode cannot be set

 @example
 ```ts
 const { folder } = await makeTemporaryFolderOfARun({ runFolder: '/runs/copy-route-4', },);
 ```
 */
export async function makeTemporaryFolderOfARun({
  runFolder,
  setTheMode = chmod,
}: {
  readonly runFolder: string;

  /**
   What sets the folder's mode, which a test takes over to make that step fail: this machine has no way to make `chmod` refuse a
   folder this account owns, so the failure arm would otherwise have no test.
   */
  readonly setTheMode?: (
    path: string,
    mode: number,
  ) => Promise<void>;
},): Promise<{
  readonly folder: string
}> {
  /**
   Where this run's temporary files go.
   */
  const folder = join(
    runFolder,
    TEMPORARY_FOLDER_NAME,
  );
  try {
    await mkdir(
      folder,
      {
        recursive: true,
        mode: TEMPORARY_FOLDER_MODE,
      },
    );
    /**
     What the path is now, read without following it: a link under the name fails this, before anything is set through it.
     */
    const made = await lstat(folder,);
    if (made.isSymbolicLink() || (!made.isDirectory())) {
      throw new TemporaryFolderNotMadeError({
        folder,
        reason: 'the path is not a folder of its own: it is a link, or something else that is not a folder, so this run refuses to '
          + 'follow it',
      },);
    }
    // `mkdir` applies the mode through the umask, so a shell that starts the driver can still take bits away: the mode this package
    // states is set here rather than left to whatever started the run. The mode is set by path rather than through an open descriptor
    // because this machine's Node runs with the permission model, which forbids `fchmod` (`process.permission` is present).
    await setTheMode(
      folder,
      TEMPORARY_FOLDER_MODE,
    );
  }
  catch (error) {
    // A refusal made here says what it is; anything else is the operating system's answer, wrapped with the folder it is about.
    if (error instanceof TemporaryFolderNotMadeError) {
      throw error;
    }
    throw new TemporaryFolderNotMadeError({
      folder,
      // The caught value's own text, which for a failure of the operating system names the call and the path it was about.
      reason: caughtValueText(error,),
      // The value itself, so a caller reads `code` from the failure rather than out of its message.
      cause: error,
    },);
  }
  return { folder, };
}

//endregion The folder

//region The variables that name it

/**
 The variables a program reads its temporary folder from, in the order `os.tmpdir()` reads them here.

 Measured on 2026-11-19 with this machine's Node 26.13.1: with none of them set `os.tmpdir()` answered `/tmp`, with all three set it
 answered the `TMPDIR` value, with `TMPDIR` unset it answered the `TMP` value, and with only `TEMP` set it answered that. A command
 Pi's `bash` tool starts may read any of them, so all three name the one folder.
 */
export const TEMPORARY_FOLDER_VARIABLES = [
  'TMPDIR',
  'TMP',
  'TEMP',
] as const;

/**
 A value for every variable that names a temporary folder, so a reader sees all three named in one place.
 */
export type TemporaryFolderVariables = Readonly<Record<(typeof TEMPORARY_FOLDER_VARIABLES)[number], string>>;

/**
 Names one folder in every variable a program reads its temporary folder from.

 @param folder - the folder the variables name, which for a run is the short path that stands for its temporary folder

 @returns the value of each variable

 @example
 ```ts
 const variables = variablesNamingTemporaryFolder({ folder: '/home/user/temp/agent/temporary-folder-links/9f2c1ab3d4e5', },);
 ```
 */
export function variablesNamingTemporaryFolder({ folder, }: { readonly folder: string },): TemporaryFolderVariables {
  return {
    TMPDIR: folder,
    TMP: folder,
    TEMP: folder,
  };
}

//endregion The variables that name it


//region The folder every run's scratch lives in

/**
 The folder every run's scratch lives in, which rule `ATH` names as `${HOME}/temp/agent` unless a test names a folder of its own.

 The short path a program is handed for a run's temporary files is made inside this folder, so its own length is what a program's
 socket has to live with.

 @param environment - the driver's own environment, whose home and whose test seam name the folder

 @returns the folder, which is absolute when the home is

 @example
 ```ts
 const root = scratchRootOf({ environment: process.env });
 ```
 */
export function scratchRootOf({ environment, }: { readonly environment: Readonly<NodeJS.ProcessEnv> },): string {
  return environment[SCRATCH_ROOT_VARIABLE]
    ?? join(
      environment.HOME ?? homedir(),
      ...AGENT_SCRATCH_FOLDER_PARTS,
    );
}

//endregion The folder every run's scratch lives in

//region What the feed says about the folder

/**
 Notes on the feed that a program keeping a socket under this run's temporary folder will fail, which the run starts through.

 The note is written only when a socket could not be bound under the short path, so a run whose folder has room for one says nothing
 about it.

 @param note - where the run's feed takes a record

 @param temporary - what the folder and its short path are, and the problem a socket answered when there was one

 @example
 ```ts
 noteSocketProblemOfTheTemporaryFolder({ note, temporary: { folder: '/runs/a-1/temporary-files-pi-wrote', shortFolder: '/home/a/temp/agent/temporary-folder-links/9f2c', socketProblem: 'ENAMETOOLONG' } });
 ```
 */
export function noteSocketProblemOfTheTemporaryFolder({
  note,
  temporary,
}: {
  readonly note: (entry: PiRecord,) => void;
  readonly temporary: {
    readonly folder: string;
    readonly shortFolder: string;
    readonly socketProblem?: string
  };
},): void {
  if (temporary.socketProblem === undefined) {
    return;
  }
  note({
    kind: 'temporaryFolder',
    folder: temporary.folder,
    shortFolder: temporary.shortFolder,
    socketProblem: temporary.socketProblem,
  },);
}

//endregion What the feed says about the folder

/**
 Makes the folder this run's Pi writes its temporary files in, gives it the short path its programs are handed, and leaves the line
 that says how the start ended when either cannot be made.

 @param runFolder - the run's own folder

 @param scratchRoot - the folder every run's scratch lives in, which the short path's folder of links is made inside

 @returns the folder the files are written in, the short path a program started by the run is handed for it, and what a socket
 bound at a browser's depth under that path answered when it was refused

 @throws TemporaryFolderNotMadeError when the folder cannot be made, after the line is written

 @throws ShortPathNotMadeError when no short path can be made for it, after the line is written

 @example
 ```ts
 const made = await temporaryFolderOfTheRun({ runFolder: '/runs/a-1', scratchRoot: '/home/a/temp/agent' },);
 ```
 */
export async function temporaryFolderOfTheRun({
  runFolder,
  scratchRoot,
}: {
  readonly runFolder: string;
  readonly scratchRoot: string;
},): Promise<{
  readonly folder: string;
  readonly shortFolder: string;
  readonly socketProblem?: string
}> {
  try {
    /**
     What making the folder answered.
     */
    const made = await makeTemporaryFolderOfARun({ runFolder, },);
    /**
     The short path a program started by this run is handed for that folder.
     */
    const short = await shortPathToTheTemporaryFolderOfARun({
      temporaryFolder: made.folder,
      scratchRoot,
    },);
    return {
      folder: made.folder,
      shortFolder: short.path,
      // Absent when a socket was bound under the short path, so a caller reads a warning rather than a nullish member.
      ...((short.socketProblem === undefined) ? {} : { socketProblem: short.socketProblem, }),
    };
  }
  catch (error) {
    if (error instanceof TemporaryFolderNotMadeError) {
      await noteTheTemporaryFolderThatCannotBeMade({
        runFolder,
        detail: error.message,
      },);
    }
    if (error instanceof ShortPathNotMadeError) {
      await noteTheShortPathThatCannotBeMade({
        runFolder,
        detail: error.message,
      },);
    }
    throw error;
  }
}
