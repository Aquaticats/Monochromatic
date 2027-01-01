/**
 The packed release file's layout and the nested compositor's `chromapm.lock.json` row, read before the desktop
 end-to-end step brings anything up.

 @module
 */

import {
  join,
} from 'node:path';

import {
  jsonAt,
  rawJsonTextOrEmpty,
} from './github-actions-step-support.ts';

/**
 Folder inside the packed file that holds the program, as the Linux packaging step lays it out.
 */
const PROGRAM_FOLDER = 'bin';

/**
 Program name inside the packed file.
 */
const PROGRAM_NAME = 'music-player';

/**
 The nested compositor's tool row in `chromapm.lock.json`, which the workflow's tool step installs from.
 */
const COMPOSITOR_TOOL = 'cargo:monochromatic-nested-wayland-session';

/**
 The lock platform of the compositor archive a Linux x64 runner downloads.
 */
const LOCK_PLATFORM = 'linux-x64';

/**
 The packed release file's name for one version.

 @param version - Product version the release publishes

 @returns The archive name the packaging step wrote

 @example
 ```ts
 const name = archiveNameOf('0.1.21',); // 'music-player-0.1.21-linux-x64.tar.gz'
 ```
 */
export function archiveNameOf(version: string,): string {
  return `music-player-${version}-linux-x64.tar.gz`;
}

/**
 Path of the program inside the folder the packed file was unpacked into.

 @param extracted - Folder the archive was unpacked into

 @param version - Product version the release publishes

 @returns The program's path in the unpacked tree

 @example
 ```ts
 const path = programPathOf({ extracted: '/tmp/out', version: '0.1.21', },);
 ```
 */
export function programPathOf(
  {
    extracted,
    version,
  }: {
    readonly extracted: string;
    readonly version: string;
  },
): string {
  return join(
    extracted,
    `music-player-${version}-linux-x64`,
    PROGRAM_FOLDER,
    PROGRAM_NAME,
  );
}

/**
 What the compositor's lock row promises: its version and the checked archive of this platform.

 The version is read from the row, never typed here, so a lock update moves what this step accepts with it.
 */
export type CompositorLockRow = {
  /**
   The version `chromapm.lock.json` records for the compositor.
   */
  readonly version: string;
  /**
   The download address of the Linux x64 archive the row records.
   */
  readonly url: string;
  /**
   The SHA-256 the row records for that archive.
   */
  readonly sha256: string;
};

/**
 Reads the compositor's row out of a parsed `chromapm.lock.json`.

 @param lock - The parsed lock file

 @returns The row's version and this platform's archive address and checksum

 @throws {@link Error} When the row, its version or this platform's archive is absent, naming what to run

 @example
 ```ts
 const row = compositorRowOf(lock,);
 ```
 */
export function compositorRowOf(lock: unknown,): CompositorLockRow {
  /**
   The compositor's tool entry.
   */
  const row = jsonAt({
    value: lock,
    keys: [
      'tools',
      COMPOSITOR_TOOL,
    ],
  },);
  /**
   This platform's archive entry inside it.
   */
  const archive = jsonAt({
    value: row,
    keys: [
      'artifacts',
      LOCK_PLATFORM,
    ],
  },);
  /**
   The three values the step holds the installed compositor against.
   */
  const promised = {
    version: rawJsonTextOrEmpty(jsonAt({
      value: row,
      keys: ['version',],
    },),),
    url: rawJsonTextOrEmpty(jsonAt({
      value: archive,
      keys: ['url',],
    },),),
    sha256: rawJsonTextOrEmpty(jsonAt({
      value: archive,
      keys: ['sha256',],
    },),),
  };
  if ((promised.version === '') || (promised.url === '')
    || (promised.sha256 === '')) {
    throw new Error(
      `chromapm.lock.json holds no complete ${COMPOSITOR_TOOL} row for ${LOCK_PLATFORM} (version, url and sha256 are required), so the compositor this step runs cannot be the locked one. Run 'chromapm update ${COMPOSITOR_TOOL}' and commit the lock.`,
    );
  }
  return promised;
}
