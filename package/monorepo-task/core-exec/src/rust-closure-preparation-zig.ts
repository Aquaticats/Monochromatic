/**
 Installs the Zig version `chromapm.lock.json` pins and puts a `zig` link on `PATH`.

 `package/terminal/app` names `zig` in its prerequisite manifest, and the lock's archive row gives both its address and
 its SHA-256. The archive is downloaded, verified, unpacked under the user's local share directory and linked into a
 writable directory already on `PATH`, so later linter runs find it without the preparation process's environment.

 @module
 */

import { constants as fileConstants, } from 'node:fs';
import {
  access,
  lstat,
  mkdir,
  readFile,
  rm,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  isNotFound,
  pathExists,
  sha256Hex,
} from './chromapm-lock-fetch.ts';
import {
  requirePreparationCommand,
  type PreparationCommandRunner,
} from './rust-closure-preparation-command.ts';
import type { ZigPin, } from './rust-closure-preparation-repository.ts';

//region Names and shared directories

/**
 File inside the Zig install directory that records the pin the extraction satisfied.
 */
const ZIG_READY_FILE = 'zig-ready';

/**
 Directory below the user's home where the pinned Zig archive is unpacked.
 */
const INSTALL_PARENT_PARTS = [
  '.local',
  'share',
  'monochromatic-closure-preparation',
] as const;

/**
 Fallback directory on `PATH` when no existing `PATH` directory is writable.
 */
const FALLBACK_BIN_PARTS = [
  '.local',
  'bin',
] as const;

//endregion Names and shared directories

//region Choosing where the link lands

/**
 Whether an error is a directory lookup or permission error that means this `PATH` entry cannot hold a link.

 @param error - caught value

 @returns true for a missing, non-directory, read-only or forbidden path entry
 */
function isUnusablePathEntry(error: unknown,): boolean {
  if (!Error.isError(error,)) return false;
  if (!('code' in error)) return false;
  return (error.code === 'ENOENT')
    || (error.code === 'ENOTDIR')
    || (error.code === 'EACCES')
    || (error.code === 'EPERM')
    || (error.code === 'EROFS');
}

/**
 Whether a `PATH` entry is an existing writable directory, treating missing or forbidden entries as unusable.

 @param entry - One `PATH` entry

 @returns true when links can be written inside the directory
 */
async function pathEntryIsUsable(entry: string,): Promise<boolean> {
  try {
    if (!(await stat(entry,)).isDirectory()) return false;
    await access(
      entry,
      fileConstants.W_OK,
    );
    return true;
  }
  catch (error) {
    if (isUnusablePathEntry(error,)) return false;
    throw error;
  }
}

/**
 Finds the first existing writable directory on `PATH`, or creates `~/.local/bin` when there is none.

 @param pathValue - Current `PATH` value

 @param home - User's home directory

 @returns Absolute directory that receives the `zig` link

 @example
 ```ts
 const directory = await writablePathDirectory({ pathValue: '/home/user/.cargo/bin:/usr/bin', home: '/home/user', });
 ```
 */
export async function writablePathDirectory({
  pathValue,
  home,
}: {
  readonly pathValue: string;
  readonly home: string;
}): Promise<string> {
  for (const entry of pathValue.split(delimiter,)) {
    if (entry === '') continue;
    // oxlint-disable-next-line eslint/no-await-in-loop -- PATH entries are checked in order so the first writable one wins
    if (await pathEntryIsUsable(entry,)) return entry;
  }
  /**
   The fallback binary directory under the user's home.
   */
  const fallback = join(
    home,
    ...FALLBACK_BIN_PARTS,
  );
  await mkdir(
    fallback,
    { recursive: true, },
  );
  return fallback;
}

/**
 Prepends one directory to a `PATH` value.

 @param pathValue - Existing `PATH` value

 @param directory - Directory to prepend

 @returns The new `PATH` value

 @example
 ```ts
 const value = pathWithDirectory({ pathValue: '/usr/bin', directory: '/home/user/.local/bin', });
 ```
 */
export function pathWithDirectory({
  pathValue,
  directory,
}: {
  readonly pathValue: string;
  readonly directory: string;
}): string {
  return pathValue === '' ? directory : `${directory}${delimiter}${pathValue}`;
}

/**
 Puts the `zig` link in `linkPath`, replacing only an earlier symbolic link and refusing another file.

 @param linkPath - Path of the `zig` link

 @param binaryPath - Path of the Zig binary the link should name

 @throws When `linkPath` is a regular file or another non-symbolic-link entry

 @example
 ```ts
 await linkZig({ linkPath: '/home/user/.cargo/bin/zig', binaryPath: '/home/user/.local/share/zig/zig', });
 ```
 */
async function linkZig({
  linkPath,
  binaryPath,
}: {
  readonly linkPath: string;
  readonly binaryPath: string;
}): Promise<void> {
  try {
    /**
     Existing entry at the link path.
     */
    const existing = await lstat(linkPath,);
    if (!existing.isSymbolicLink()) {
      throw new Error(`Refusing to replace ${linkPath}, which is not a symbolic link, with the pinned zig link.`,);
    }
    await rm(linkPath,);
  }
  catch (error) {
    if (!isNotFound(error,)) throw error;
  }
  await symlink(
    binaryPath,
    linkPath,
  );
}

//endregion Choosing where the link lands

//region Installing and verifying Zig

/**
 What the Zig preparation installed and where.

 @example
 ```ts
 const zig: ZigInstallation = { linkDirectory: '/home/user/.cargo/bin', linkPath: '/home/user/.cargo/bin/zig', };
 ```
 */
export type ZigInstallation = {
  /**
   Directory holding the `zig` link, which is on `PATH`.
   */
  readonly linkDirectory: string;
  /**
   Absolute path of the `zig` link.
   */
  readonly linkPath: string;
};

/**
 Downloads and unpacks the locked Zig when needed, links it on `PATH`, and verifies its version.

 @param folder - Package folder relative to the repository root

 @param pin - Locked Zig version, archive address and digest

 @param home - User's home directory

 @param pathValue - Current `PATH` value

 @param run - Command runner

 @param download - Downloads the archive address to bytes

 @returns Where the `zig` link was put

 @throws When the version is not a plain directory name, the download digest disagrees with the lock, tar or
   `zig version` fails, or another program is reported

 @example
 ```ts
 const zig = await ensureLockedZig({ folder: 'package/terminal/app', pin, home, pathValue, run, download, });
 ```
 */
export async function ensureLockedZig({
  folder,
  pin,
  home,
  pathValue,
  run,
  download,
}: {
  readonly folder: string;
  readonly pin: ZigPin;
  readonly home: string;
  readonly pathValue: string;
  readonly run: PreparationCommandRunner;
  readonly download: (url: string,) => Promise<Uint8Array>;
},): Promise<ZigInstallation> {
  /**
   The Zig version the lock pins.
   */
  const { version: zigVersion, } = pin;
  if (
    (zigVersion === '')
      || zigVersion.includes('/',)
      || zigVersion.includes('\\',)
  ) {
    throw new Error(`${folder}: the locked Zig version ${JSON.stringify(zigVersion,)} is not a plain directory name.`,);
  }
  /**
   Last path segment of the locked archive address.
   */
  const archiveName = pin.url
    .split('/',)
    .at(-1,);
  if ((archiveName === undefined) || (archiveName === '')) {
    throw new Error(`${folder}: the locked Zig archive address ${pin.url} names no archive file.`,);
  }
  /**
   Directory holding the unpacked Zig and its ready marker.
   */
  const installDirectory = join(
    home,
    ...INSTALL_PARENT_PARTS,
    `zig-${zigVersion}`,
  );
  /**
   The Zig binary inside the unpacked archive.
   */
  const binaryPath = join(
    installDirectory,
    'zig',
  );
  /**
   Marker path recording the version and digest this directory was unpacked from.
   */
  const readyPath = join(
    installDirectory,
    ZIG_READY_FILE,
  );
  /**
   Marker text the current pins expect.
   */
  const expectedReady = `${pin.version}\n${pin.sha256}\n`;
  /**
   Whether the marker and binary already match this pin.
   */
  const current = (await pathExists(binaryPath,)) && (await pathExists(readyPath,))
    && ((await readFile(
      readyPath,
      'utf8',
    )) === expectedReady);
  if (!current) {
    await mkdir(
      installDirectory,
      { recursive: true, },
    );
    /**
     Downloaded archive bytes.
     */
    const bytes = await download(pin.url,);
    /**
     SHA-256 of the downloaded bytes.
     */
    const digest = sha256Hex(bytes,);
    if (digest !== pin.sha256) {
      throw new Error(`${folder}: ${pin.url} has sha256 ${digest}, but chromapm.lock.json pins ${pin.sha256}; nothing was installed from it.`,);
    }
    /**
     Cached archive path inside the install directory.
     */
    const archivePath = join(
      installDirectory,
      archiveName,
    );
    await writeFile(
      archivePath,
      bytes,
    );
    await requirePreparationCommand({
      folder,
      run,
      command: {
        file: 'tar',
        args: [
          '--extract',
          '--xz',
          '--strip-components=1',
          '--file',
          archivePath,
          '--directory',
          installDirectory,
        ],
        cwd: installDirectory,
      },
    },);
    await rm(
      archivePath,
      { force: true, },
    );
  }
  /**
   Directory that receives the `zig` link and stays on `PATH` for later steps.
   */
  const linkDirectory = await writablePathDirectory({
    pathValue,
    home,
  },);
  /**
   Absolute path of the `zig` link.
   */
  const linkPath = join(
    linkDirectory,
    'zig',
  );
  await linkZig({
    linkPath,
    binaryPath,
  },);
  /**
   What `zig version` printed.
   */
  const versionAnswer = await requirePreparationCommand({
    folder,
    run,
    command: {
      file: linkPath,
      args: ['version',],
      cwd: home,
    },
  },);
  /**
   Standard output of `zig version`.
   */
  const { stdout: versionStdout, } = versionAnswer;
  /**
   The printed version after trimming the line break.
   */
  const printedVersion = versionStdout.trim();
  if (printedVersion !== zigVersion) {
    throw new Error(`${folder}: ${linkPath} reports Zig ${printedVersion === '' ? '(nothing)' : printedVersion}, but chromapm.lock.json pins ${zigVersion}.`,);
  }
  if (!current) {
    await writeFile(
      readyPath,
      expectedReady,
      'utf8',
    );
  }
  return {
    linkDirectory,
    linkPath,
  };
}

//endregion Installing and verifying Zig
