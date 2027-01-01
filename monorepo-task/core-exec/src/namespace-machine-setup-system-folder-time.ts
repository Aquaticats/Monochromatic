/**
 Time of the system library folder Cargo's fontconfig build script watches: its content is the sorted entries and sizes of
 the folder, and the same content keeps the listed time while changed content gets the present time, touched through
 `sudo`.

 Cargo takes the newest time of everything below a watched folder, not the folder's own, and a package install writes
 small caches of its own into folders below it. So nothing below the folder stays newer than the time it gets.

 Imports only `node:` modules and sibling files that do, because the step runs right after checkout with the runner's Node
 and no installed dependencies.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  lstat,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';
import {
  readFileTimes,
  writeFileTimes,
} from './namespace-machine-setup-file-times-list.ts';

//region The watched system library folder

/**
 System library folder Cargo's fontconfig build script watches, which every job's package install touches.
 */
const WATCHED_SYSTEM_FOLDER = '/usr/lib/x86_64-linux-gnu';

/**
 Environment variable a test sets to point the watched system folder at a disposable directory.
 */
const WATCHED_SYSTEM_FOLDER_VARIABLE = 'NAMESPACE_WATCHED_SYSTEM_FOLDER';

/**
 Milliseconds in one second, for converting stored times to seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Decimal places kept in a timestamp handed to `sudo touch --date=@...`.
 */
const TOUCH_TIME_DECIMAL_PLACES = 3;

/**
 One folder entry's name and size.
 */
type FolderEntry = {
  /**
   Entry name.
   */
  readonly name: string;
  /**
   Entry size in bytes.
   */
  readonly size: number;
};

/**
 Content id of a folder: the sorted list of its entries with their sizes, hashed. Changing an entry's name or size
 changes the id, while a new job's package install that rewrites the folder's time leaves it unchanged.

 @param folder - The folder to describe

 @returns A hash of the folder's entries and their sizes

 @example
 ```ts
 const id = await systemFolderContentIdOf('/usr/lib/x86_64-linux-gnu');
 ```
 */
export async function systemFolderContentIdOf(folder: string,): Promise<string> {
  /**
   The folder's entry names.
   */
  const entries = await readdir(folder,);
  /**
   The entry names in sorted order.
   */
  const names = entries.toSorted();
  /**
   Each entry's name and size.
   */
  const described = await Promise.all(names.map(async function describe(name: string,): Promise<FolderEntry> {
    /**
     The entry's own metadata, so a symbolic link's size is the link's.
     */
    const stats = await lstat(join(
      folder,
      name,
    ),);
    return {
      name,
      size: stats.size,
    };
  },),);
  /**
   The hash over the sorted entries.
   */
  const hash = createHash('sha256',);
  for (const entry of described) {
    hash.update(`${entry.name}\0${String(entry.size,)}\n`,);
  }
  return `sha256:${hash.digest('hex',)}`;
}

/**
 Gives the watched system library folder the time its current content was first seen beside the cache's builds, or the
 present time when its content changed, and touches it there through `sudo` so Cargo's build-script mtime check sees the
 same answer in every job of unchanged packages.

 Does nothing when the cache holds no usable list, as on a machine without the cache volume.

 @param home - The runner's home folder

 @param cwd - The checkout the step runs in

 @param folder - Folder to sync; the watched system library folder unless a test names another

 @param now - The moment changed content is first seen

 @throws {@link StepExitError} When `sudo touch` fails

 @example
 ```ts
 await syncWatchedSystemFolderTime({ home: '/home/runner', cwd: process.cwd() });
 ```
 */
export async function syncWatchedSystemFolderTime({
  home,
  cwd,
  folder = process.env[WATCHED_SYSTEM_FOLDER_VARIABLE] ?? WATCHED_SYSTEM_FOLDER,
  now = new Date(),
}: {
  readonly home: string;
  readonly cwd: string;
  readonly folder?: string;
  readonly now?: Date;
},): Promise<void> {
  /**
   The list, absent when this job has no cache volume list.
   */
  const state = await readFileTimes({ home, },);
  if (state.kind !== 'ok') return;
  /**
   The folder's current content id.
   */
  const id = await systemFolderContentIdOf(folder,);
  /**
   The entries with room for the folder's new time.
   */
  const entries = new Map(state.entries,);
  /**
   The entry the list holds for the folder.
   */
  const listed = entries.get(folder,);
  /**
   Whether the folder's content is already in the list.
   */
  const same = (listed !== undefined) && (listed.id === id);
  /**
   The time this content gets.
   */
  const time = same ? listed.time : now.getTime();
  entries.set(
    folder,
    {
      id,
      time,
    },
  );
  await writeFileTimes({
    home,
    entries,
  },);
  /**
   The time as seconds with milliseconds, as GNU touch's `@` form reads it.
   */
  const seconds = (time / MILLISECONDS_PER_SECOND).toFixed(TOUCH_TIME_DECIMAL_PLACES,);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'touch',
      '--no-dereference',
      `--date=@${seconds}`,
      folder,
    ],
    cwd,
  },);
  if (same) await runProgramOrEnd({
    file: 'sudo',
    args: [
      'find',
      folder,
      '-newermt',
      `@${seconds}`,
      '-exec',
      'touch',
      '--no-dereference',
      `--date=@${seconds}`,
      '{}',
      '+',
    ],
    cwd,
  },);
  say(`namespace-machine-setup: gave ${folder} ${same ? 'its listed' : 'the present'} content time ${seconds}`,);
}

//endregion
