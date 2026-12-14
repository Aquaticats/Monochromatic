/**
 Making an install visible, the way the program's installer does for an archive-route tool that this repository publishes
 (`archive_staging.rs`, `publish_staged`; `published_archive.rs`): a staged folder takes the version's name with one rename
 and a copy that was there is kept only when it is finished and prints the version; `current` is pointed at the newest
 finished version; and every older version folder is removed ("No older repo-maintained tools should ever exist when newer
 is present"), which is the store's prune rule the tool also states as its own `prune` command.

 Imports only `node:` modules, so it runs from source on a checkout without `node_modules`.

 @module
 */

import {
  rename,
  rm,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  VERSION_TIMEOUT_MS,
  versionOf,
} from './mpm-shadow-lock-fetch.ts';
import {
  findProgramUnder,
  isFinishedVersion,
  listVersionNames,
  SEARCH_DEPTH,
} from './mpm-shadow-lock-folder.ts';
import {
  CURRENT_LINK_NAME,
  statsAt,
  type ToolchainLayout,
} from './mpm-shadow-lock-layout.ts';
import {
  ChromapmLockError,
  compareVersions,
} from './mpm-shadow-lock-read.ts';

/**
 Points the `current` link at a version, replacing the link in one step (a new link is made beside it and renamed over it).

 @param toolDirectory - The store folder of a toolchain root

 @param version - Name of the version folder, which is the link's relative target

 @example
 ```ts
 await pointCurrentAt({ toolDirectory, version: '0.3.0', },);
 ```
 */
async function pointCurrentAt(
  {
    toolDirectory,
    version,
  }: {
    readonly toolDirectory: string;
    readonly version: string;
  },
): Promise<void> {
  /**
   The new link, beside the old one.
   */
  const fresh = join(
    toolDirectory,
    `.${CURRENT_LINK_NAME}.link.${String(process.pid,)}`,
  );
  await rm(
    fresh,
    { force: true, },
  );
  await symlink(
    version,
    fresh,
  );
  await rename(
    fresh,
    join(
      toolDirectory,
      CURRENT_LINK_NAME,
    ),
  );
}

/**
 Whether a version folder holds a finished install whose program prints the version.

 @param directory - A version folder of a store

 @param version - The version the program must print

 @param layout - The tree's layout, which names the marker and the program

 @returns True when the install finished and the program says it is that version

 @example
 ```ts
 await isGoodCopy({ directory: final, version: '0.3.0', layout: PRIMARY_LAYOUT, },); // true
 ```
 */
async function isGoodCopy(
  {
    directory,
    version,
    layout,
  }: {
    readonly directory: string;
    readonly version: string;
    readonly layout: ToolchainLayout;
  },
): Promise<boolean> {
  if (!(await isFinishedVersion({
    versionDirectory: directory,
    layout,
  },)))
    return false;
  /**
   What the folder's program says it is.
   */
  const answer = await versionOf({
    binary: await findProgramUnder({
      directory,
      depth: SEARCH_DEPTH,
      programName: layout.programName,
    },),
    programName: layout.programName,
    timeoutMs: VERSION_TIMEOUT_MS,
  },);
  return answer.usable && (answer.version === version);
}

/**
 Puts a copy that was moved aside back at the version's name after the rename onto it failed.

 @param aside - Where the copy was moved to

 @param final - The version folder the install ends in

 @param move - Renames a folder

 @param cause - The error of the failed rename

 @throws ChromapmLockError when the copy cannot be put back; the message says where it is

 @example
 ```ts
 await putBack({ aside, final, move: rename, cause: error, },);
 ```
 */
async function putBack(
  {
    aside,
    final,
    move,
    cause,
  }: {
    readonly aside: string;
    readonly final: string;
    readonly move: (
      from: string,
      to: string,
    ) => Promise<void>;
    readonly cause: unknown;
  },
): Promise<void> {
  // Whatever appeared at the name meanwhile failed the test for a good copy, so it makes room for the one put back.
  await rm(
    final,
    {
      recursive: true,
      force: true,
    },
  );
  try {
    await move(
      aside,
      final,
    );
  }
  catch (restoreError) {
    throw new ChromapmLockError(
      `could not move the finished install to ${final} (${String(cause,)}), and the copy that was there is at ${aside} and could not be put back (${String(restoreError,)})`,
      { cause: restoreError, },
    );
  }
}

/**
 Makes a staged install the version folder.

 A folder at the version's name that is finished and whose program prints the version is kept, because another task installed
 the same checked release meanwhile; any other folder there (an unfinished one, a fake, a different program) is moved aside
 first, so a failed rename puts it back, and removed once the new one is in place. When the rename fails, the folder at the
 version's name is looked at again: another task can rename its own staging to the name between the first look and the rename,
 and then the folder that is there is good and is used.

 @param staging - The staged folder, with the marker written

 @param final - The version folder the install ends in

 @param version - The version that the program in the folder must print

 @param aside - Name for the moved-aside copy

 @param layout - The tree's layout, which names the marker and the program

 @param move - Renames a folder; `rename` unless a test injects a failure

 @throws ChromapmLockError when the staged folder cannot take the version's name and no good copy is there

 @example
 ```ts
 await publishStaged({ staging, final, version: '0.3.0', aside, layout: PRIMARY_LAYOUT, move: rename, },);
 ```
 */
export async function publishStaged(
  {
    staging,
    final,
    version,
    aside,
    layout,
    move,
  }: {
    readonly staging: string;
    readonly final: string;
    readonly version: string;
    readonly aside: string;
    readonly layout: ToolchainLayout;
    readonly move: (
      from: string,
      to: string,
    ) => Promise<void>;
  },
): Promise<void> {
  if (await isGoodCopy({
    directory: final,
    version,
    layout,
  },)) {
    await rm(
      staging,
      {
        recursive: true,
        force: true,
      },
    );
    return;
  }
  /**
   Whether anything is at the version's name, the link itself and not what it names.
   */
  const hadCopy = (await statsAt({
    path: final,
    followLinks: false,
  },)).found;
  await rm(
    aside,
    {
      recursive: true,
      force: true,
    },
  );
  if (hadCopy)
    await move(
      final,
      aside,
    );
  try {
    await move(
      staging,
      final,
    );
  }
  catch (error) {
    await rm(
      staging,
      {
        recursive: true,
        force: true,
      },
    );
    if (await isGoodCopy({
      directory: final,
      version,
      layout,
    },)) {
      // Another task renamed its own checked staging to the name first; what is there is good.
      await rm(
        aside,
        {
          recursive: true,
          force: true,
        },
      );
      return;
    }
    if (hadCopy)
      await putBack({
        aside,
        final,
        move,
        cause: error,
      },);
    throw new ChromapmLockError(
      `could not move the finished install to ${final} (${String(error,)})`,
      { cause: error, },
    );
  }
  await rm(
    aside,
    {
      recursive: true,
      force: true,
    },
  );
}

/**
 Points `current` at the newest finished version and removes every older version folder, as the program's installer does after
 an archive install of a tool this repository publishes.

 @param toolDirectory - The store folder of a toolchain root

 @param layout - The tree's layout, which names the marker, the program and the note about a removed copy

 @param log - Prints one note for the person running the task

 @example
 ```ts
 await finishLayout({ toolDirectory, layout: PRIMARY_LAYOUT, log, },);
 ```
 */
export async function finishLayout(
  {
    toolDirectory,
    layout,
    log,
  }: {
    readonly toolDirectory: string;
    readonly layout: ToolchainLayout;
    readonly log: (line: string,) => void;
  },
): Promise<void> {
  /**
   Version folders, newest first, and which of them finished.
   */
  const names = await listVersionNames(toolDirectory,);
  /**
   For each version folder, whether its install finished.
   */
  const finished = await Promise.all(names.map(function check(name,) {
    return isFinishedVersion({
      versionDirectory: join(
        toolDirectory,
        name,
      ),
      layout,
    },);
  },),);
  /**
   The newest finished version, when there is one.
   */
  const newest = names.find(function isFinishedName(
    _name,
    index,
  ) {
    return finished[index] === true;
  },);
  if (newest === undefined)
    return;
  await pointCurrentAt({
    toolDirectory,
    version: newest,
  },);
  await Promise.all(names.filter(function isOlder(name,) {
    return compareVersions({
      left: name,
      right: newest,
    },) < 0;
  },)
    .map(async function removeOlder(name,) {
      await rm(
        join(
          toolDirectory,
          name,
        ),
        {
          recursive: true,
          force: true,
        },
      );
      log(`removed the older ${layout.programName} ${name}; only the newest is kept`,);
    },),);
}
