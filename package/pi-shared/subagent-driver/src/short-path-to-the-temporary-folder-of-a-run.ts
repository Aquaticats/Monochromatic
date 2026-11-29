/**
 The short path a program is handed for one run's temporary files: a link in a folder of links, made before a run starts and kept
 beside the run's own folder.

 A unix socket's path holds about a hundred and eight bytes, and a program that keeps a socket under the temporary folder it is
 given fails when its path reaches that length. Chrome is such a program: it makes
 `<temporary folder>/org.chromium.Chromium.<six characters>/SingletonSocket` and refuses the path with `Socket path too long` when
 it does not fit (`SetupSockAddr` in `chrome/browser/process_singleton_posix.cc`). A run folder is named for its round, a round's
 name is long on purpose, so `<run folder>/temporary-files-pi-wrote` is longer than a socket path on this machine
 (`package/pi-shared/subagent-driver/README.md`, "Why a run is handed a short path to its temporary folder").

 So the folder Pi and every program it starts write their temporary files in keeps its place and its name inside the run folder, and
 a link of its own gives that folder a path short enough for a socket:
 `<the folder every run's scratch lives in>/temporary-folder-links/<key>`, where the key stands for the run folder and nothing else.
 The variables `TMPDIR`, `TMP` and `TEMP` name the link, so a program that binds a socket under its temporary folder binds it under
 the short path and its files still land in the run folder.

 The link stays once its run ends, so a path the run's session transcript names still leads to what Pi kept. A link whose run folder
 is gone is left in place: it names a folder this package never deletes, and a reader following it learns that the folder is gone
 rather than following a path into some other run.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  lstat,
  mkdir,
  readlink,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  bindsATemporaryFolderSocket,
  browserSocketPathUnder,
} from './socket-under-the-temporary-folder-of-a-run.ts';

//region The folder of links

/**
 The name the folder of links carries under the folder every run's scratch lives in, which says what it holds to a reader who only
 lists that folder: one link per run, each naming that run's temporary folder.
 */
export const TEMPORARY_FOLDER_LINKS_NAME = 'temporary-folder-links';

/**
 The mode the folder of links is given, so that only this account reads which runs have one and where they point.
 */
export const TEMPORARY_FOLDER_LINKS_MODE = 0o700;

/**
 How many hexadecimal characters name one run's link.

 Twelve characters are forty-eight bits: two runs of this machine sharing a key is a collision this code refuses by name rather than
 a link quietly pointing at another run's folder, and the length keeps the whole path short enough for a socket. Measured on
 2026-11-28 with `${HOME}` at `/home/user`: the folder every run's scratch lives in is 21 bytes, this folder's own name 22, the key
 12, and the separators 2, so the link's path is 57 bytes and a browser's socket under it 102, under the 108 bytes a socket path
 holds here (a bind at 108 bytes bound, one at 109 was refused).
 */
export const TEMPORARY_FOLDER_LINK_KEY_CHARACTERS = 12;

/**
 A run that could not be given a short path to its temporary folder.

 The driver starts no Pi when it cannot: a Pi whose temporary folder is a name another run holds, or a name that is no link at all,
 is a Pi writing into somebody else's folder, and a run that started anyway would spend its wall clock finding that out.
 */
export class ShortPathNotMadeError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ShortPathNotMadeError';

  /**
   The path the run's temporary folder was to be given, named for a reader.
   */
  readonly path: string;

  /**
   Builds the failure.

   @param path - the short path the run's temporary folder was to be given

   @param reason - what the operating system or this code answered, in words that name no value

   @param cause - the caught value, so a caller can read its `code` rather than parse the message

   @example
   ```ts
   throw new ShortPathNotMadeError({ path: '/home/a/temp/agent/temporary-folder-links/9f2c1ab3d4e5', reason: 'EEXIST: file already exists', });
   ```
   */
  constructor({
    path,
    reason,
    cause,
  }: {
    readonly path: string;
    readonly reason: string;
    readonly cause?: unknown
  },) {
    super(
      `this run could not be given a path that stands for its temporary folder, so no Pi was started: ${reason}`,
      (cause === undefined) ? undefined : { cause, },
    );
    this.path = path;
  }
}

/**
 The name of the link that stands for one run's temporary folder, which is the same name for the same folder every time.

 The name is taken from the folder's whole path, so two runs of this machine never share one unless their paths do, and a driver that
 starts the same run again asks for the link it already made rather than a second one.

 @param temporaryFolder - the folder the run's temporary files are written in, which is inside the run folder

 @returns the link's name, which is hexadecimal and carries no separator

 @example
 ```ts
 const name = temporaryFolderLinkNameOf({ temporaryFolder: '/home/a/temp/agent/pi-runs/a-1/temporary-files-pi-wrote' });
 ```
 */
export function temporaryFolderLinkNameOf({ temporaryFolder, }: { readonly temporaryFolder: string },): string {
  return createHash('sha256',)
    .update(
    temporaryFolder,
    'utf8',
    )
    .digest('hex',)
    .slice(
    0,
    TEMPORARY_FOLDER_LINK_KEY_CHARACTERS,
    );
}

/**
 Makes the folder the links live in, reads it without following anything, and gives it the mode this package states.

 @param linksFolder - the folder the links live in

 @throws ShortPathNotMadeError when the folder cannot be made, is a link, is not a folder, or its mode cannot be set

 @example
 ```ts
 await makeLinksFolder({ linksFolder: '/home/a/temp/agent/temporary-folder-links' });
 ```
 */
async function makeLinksFolder({ linksFolder, }: { readonly linksFolder: string },): Promise<void> {
  try {
    await mkdir(
      linksFolder,
      {
        recursive: true,
        mode: TEMPORARY_FOLDER_LINKS_MODE,
      },
    );
    /**
     What the path is now, read without following it: a link under the name fails this, before anything is set through it.
     */
    const made = await lstat(linksFolder,);
    if (made.isSymbolicLink() || (!made.isDirectory())) {
      throw new ShortPathNotMadeError({
        path: linksFolder,
        reason:
          `the folder the links to runs' temporary folders live in is not a folder of its own but a link, or something else that is not a folder: ${linksFolder}`,
      },);
    }
    await chmod(
      linksFolder,
      TEMPORARY_FOLDER_LINKS_MODE,
    );
  }
  catch (error) {
    if (error instanceof ShortPathNotMadeError) {
      throw error;
    }
    throw new ShortPathNotMadeError({
      path: linksFolder,
      reason: caughtValueText(error,),
      cause: error,
    },);
  }
}

//endregion The folder of links

//region The link

/**
 Refuses a name in the folder of links that does not already stand for this run's folder.

 A name already there is this run's own when it is a link to this run's folder, which is what a driver the operating system killed
 leaves behind for the next attempt at the same run folder. A name that is a file, or a link to another folder, is a run writing
 into somebody else's folder if it is handed over, so the start stops instead.

 @param path - the name this run's link would take

 @param temporaryFolder - this run's folder inside its run folder

 @throws ShortPathNotMadeError when the name is no link, or names another folder

 @example
 ```ts
 await refuseALinkThatIsNotThisRunsFolder({ path: '/home/a/temp/agent/temporary-folder-links/9f2c', temporaryFolder: '/home/a/temp/agent/pi-runs/a-1/temporary-files-pi-wrote' });
 ```
 */
async function refuseALinkThatIsNotThisRunsFolder({
  path,
  temporaryFolder,
}: {
  readonly path: string;
  readonly temporaryFolder: string;
},): Promise<void> {
  try {
    /**
     What the name already there points at.
     */
    const pointsAt = await readlink(path,);
    if (pointsAt !== temporaryFolder) {
      throw new ShortPathNotMadeError({
        path,
        reason:
          `the link ${path} already names another folder (${pointsAt}), so this run's temporary folder (${temporaryFolder}) would be read and written through a name another run holds`,
      },);
    }
  }
  catch (error) {
    if (error instanceof ShortPathNotMadeError) {
      throw error;
    }
    throw new ShortPathNotMadeError({
      path,
      reason: `the name ${path} is not a link this run may take over: ${caughtValueText(error,)}`,
      cause: error,
    },);
  }
}

/**
 Gives one run's temporary folder a path of its own that a program can bind a socket under.

 The link is made before Pi starts and points at the folder itself, so the files a program writes there land inside the run folder,
 where they are kept with the run and where a reader who lists the run folder finds them.

 The socket a browser binds under the link is bound once here, before Pi starts, and its refusal is answered rather than thrown: a
 home whose path is deep enough makes the link too long for a socket, and a run whose programs keep their sockets elsewhere still
 does its work, so such a run starts with the problem named on its feed rather than not starting at all.

 @param temporaryFolder - the folder the run's temporary files are written in, inside the run folder

 @param scratchRoot - the folder every run's scratch lives in, which the links folder is made inside

 @returns the short path, and what a socket bound at a browser's depth under it answered when it was refused

 @throws ShortPathNotMadeError when the links folder cannot be made, the name is taken by something that is no link, or the link
 names another folder

 @example
 ```ts
 const made = await shortPathToTheTemporaryFolderOfARun({ temporaryFolder: '/home/a/temp/agent/pi-runs/a-1/temporary-files-pi-wrote', scratchRoot: '/home/a/temp/agent' });
 ```
 */
export async function shortPathToTheTemporaryFolderOfARun({
  temporaryFolder,
  scratchRoot,
}: {
  readonly temporaryFolder: string;
  readonly scratchRoot: string;
},): Promise<{
  readonly path: string;
  readonly socketProblem?: string
}> {
  /**
   The folder the links live in, which is one entry of the folder every run's scratch lives in.
   */
  const linksFolder = join(
    scratchRoot,
    TEMPORARY_FOLDER_LINKS_NAME,
  );
  await makeLinksFolder({ linksFolder, },);
  /**
   The link that stands for this run's temporary folder.
   */
  const path = join(
    linksFolder,
    temporaryFolderLinkNameOf({ temporaryFolder, },),
  );
  try {
    await symlink(
      temporaryFolder,
      path,
      'dir',
    );
  }
  catch (error) {
    if (errorCodeOf(error,) !== 'EEXIST') {
      throw new ShortPathNotMadeError({
        path,
        reason: caughtValueText(error,),
        cause: error,
      },);
    }
    await refuseALinkThatIsNotThisRunsFolder({
      path,
      temporaryFolder,
    },);
  }
  /**
   What binding a socket at the depth a browser binds one under this path answered.
   */
  const answer = await bindsATemporaryFolderSocket({ folder: path, },);
  if (answer.bound) {
    return { path, };
  }
  return {
    path,
    socketProblem:
      `a unix socket cannot be bound at the depth a browser binds one under the folder this run's temporary files are given: ${
        browserSocketPathUnder({ temporaryFolder: path, },)
      } could not be bound (${answer.reason}), so a program that keeps a socket under its temporary folder will fail. The folder every run's scratch lives in (${scratchRoot}) decides this path's length: a shorter one makes room for the socket.`,
  };
}

//endregion The link
