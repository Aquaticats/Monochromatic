/**
 Fetching one tool's archive for the repository tools action, checking it and unpacking its program.

 The archive of every tool in {@link LOCKED_ARCHIVE_ROWS} is the row of that tool in `chromapm.lock.json`, checked against
 the SHA-256 recorded there; `sops` is published as the program itself, so its row names no archive but the file; the archives of `file-enforcer` and `cargo-shadow` are
 release assets of the version the lock names, checked against the checksums file of that release. The installer route of
 `cargo nextest`, whose lock row names no archive, lives in `repo-tools-setup-cargo-installs.ts`. `curl`, `sha256sum` and
 `tar` run as they did in the shell step, so their output and statuses are unchanged. Imports only `node:` modules and
 sibling files that do, because the action runs on a runner that has no dependencies installed.

 @module
 */

import {
  chmod,
  copyFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  jsonAt,
  rawJsonTextOrEmpty,
  runProgram,
  runProgramOrEnd,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  checkSha256,
  download,
  fetchReleaseArchive,
} from './repo-tools-setup-release-archive.ts';

//region The names a runner platform has

/**
 The names a runner platform has in the lock and in release archives.
 */
export type PlatformNames = {
  /**
   Platform id of the artifact rows in `chromapm.lock.json`.
   */
  readonly lockPlatform: string;
  /**
   Rust target triple in the release archive names.
   */
  readonly target: string;
};

/**
 The programs the action installs.
 */
export const KNOWN_TOOLS: ReadonlySet<string> = new Set([
  'chromapm',
  'file-enforcer',
  'cargo-shadow',
  'git-policy-cli',
  'monochromatic-lint',
  'cargo-dylint',
  'dylint-link',
  'nextest',
  'caddy',
  'pagefind',
  'agent-browser',
  'uv',
  'zig',
  'zizmor',
  'age',
  'sops',
]);

/**
 The lock row of each tool whose own row names what to download.

 Caddy's release archive keeps its program at the root beside the license and the readme, age's keeps `age-keygen` beside
 `age` in one folder, and sops's row names the program itself.
 */
const LOCKED_ARCHIVE_ROWS: ReadonlyMap<string, string> = new Map([
  [
    'chromapm',
    'chromapm',
  ],
  [
    'git-policy-cli',
    'cargo:monochromatic-git-policy-cli',
  ],
  [
    'monochromatic-lint',
    'cargo:monochromatic-lint',
  ],
  [
    'caddy',
    'caddy',
  ],
  [
    'uv',
    'uv',
  ],
  [
    'zig',
    'zig',
  ],
  [
    'zizmor',
    'zizmor',
  ],
  [
    'age',
    'age',
  ],
  [
    'sops',
    'sops',
  ],
],);

/**
 The tools whose lock row names the program itself instead of an archive that holds it, each with the words that make it
 print its version.

 `sops --version` alone asks GitHub whether a newer version exists. An install must reach nothing but the lock's addresses,
 and on a developer's machine that question opens a firewall dialog.
 */
export const BARE_PROGRAM_TOOLS: ReadonlyMap<string, readonly string[]> = new Map([
  [
    'sops',
    [
      '--version',
      '--disable-version-check',
    ],
  ],
],);

/**
 The mode a downloaded program gets, which every user may start.
 */
const PROGRAM_MODE = 0o755;

/**
 The program a tool's archive holds, for the tools whose program is not named like the tool.

 @param tool - A name from {@link KNOWN_TOOLS}

 @returns The name of the program inside the archive, which is also its name on `PATH`

 @example
 ```ts
 const program = programOf('git-policy-cli',); // 'monochromatic-git-policy-cli'
 ```
 */
export function programOf(tool: string,): string {
  if (tool === 'git-policy-cli')
    return 'monochromatic-git-policy-cli';
  if (tool === 'nextest')
    return 'cargo-nextest';
  return tool;
}

//endregion The names a runner platform has



//region Unpacking and fetching a tool

/**
 Extracts the program from a checked archive into the folder that goes on `PATH`, then prints its version.

 The archive may hold the program at its root, as Caddy's release archive does (`LICENSE`, `README.md` and `caddy`),
 or inside one folder of its own, as this repository's Rust tools publish it. The member is found wherever it is, and the
 number of folders above it is what `tar --strip-components` is given, so both layouts land the program in
 `binDirectory`. An archive whose program needs a sibling directory, as Zig's needs its `lib`, extracts its whole top
 folder instead of that member alone.

 @param archive - Checked archive

 @param binDirectory - Folder that receives the program

 @param program - Program name, the last path segment of the archive member to extract

 @param archiveLabel - How the archive is named in a message: the tool it was fetched for

 @param versionArguments - Words the installed program takes to print its version; `--version` unless a tool has a
   `version` subcommand instead, as Zig does

 @param extractWholeFolder - Extract every member below the program's top folder, keeping its sibling directory beside it

 @throws {@link StepExitError} With status 1 and a message when the archive has no such member, or with the failing `tar` or
   program's own status

 @example
 ```ts
 unpack({ archive, binDirectory, program: 'file-enforcer', archiveLabel: 'file-enforcer', },);
 ```
 */
export async function unpack(
  {
    archive,
    binDirectory,
    program,
    archiveLabel,
    versionArguments = ['--version',],
    extractWholeFolder = false,
  }: {
    readonly archive: string;
    readonly binDirectory: string;
    readonly program: string;
    readonly archiveLabel: string;
    readonly versionArguments?: readonly string[];
    readonly extractWholeFolder?: boolean;
  },
): Promise<void> {
  /**
   The compression flag `tar` reads this archive with, chosen by its file name.
   */
  const compression = archive.endsWith('.tar.xz',) ? '--xz' : '--gzip';
  /**
   The archive's member names, one per line.
   */
  const listing = await runProgram({
    file: 'tar',
    args: [
      '--list',
      compression,
      '--file',
      archive,
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  /**
   The first member whose whole name is the program or whose last path segment is it, whichever layout the archive has.
   */
  const member = listing.stdout
    .split('\n',)
    .find(function namesTool(line: string,) {
      return (line === program) || line.endsWith(`/${program}`,);
    },);
  if (member === undefined) {
    sayOnStandardError(
      `::error::repo-tools-setup: the archive of ${archiveLabel} holds no file named ${program}, so nothing was installed. Either the archive could not be read (tar says why above) or the release lays its files out differently from what this action expects; open the release named in chromapm.lock.json and check the file names in it.`,
    );
    throw new StepExitError(1,);
  }
  if (listing.status !== 0)
    throw new StepExitError(listing.status,);
  /**
   The member's path segments, whose count tells how deep the program sits.
   */
  const segments = member.split('/',);
  /**
   How many folders stand above the member, which is how many `tar` must strip for the program to land in
   `binDirectory`.
   */
  const stripComponents = segments.length - 1;
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      compression,
      '--file',
      archive,
      `--strip-components=${String(stripComponents,)}`,
      '--directory',
      binDirectory,
      ...(extractWholeFolder ? [] : [member,]),
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: join(
      binDirectory,
      program,
    ),
    args: versionArguments,
    cwd: process.cwd(),
  },);
}

/**
 Puts a checked download that is the program itself into the folder that goes on `PATH`, then prints its version.

 @param downloaded - Checked download

 @param binDirectory - Folder that receives the program

 @param program - Name the program gets there

 @param versionArguments - Words that make the program print its version

 @throws {@link StepExitError} With the program's own status when it cannot print its version

 @example
 ```ts
 await placeProgram({ downloaded, binDirectory, program: 'sops', versionArguments: ['--version',], },);
 ```
 */
export async function placeProgram(
  {
    downloaded,
    binDirectory,
    program,
    versionArguments,
  }: {
    readonly downloaded: string;
    readonly binDirectory: string;
    readonly program: string;
    readonly versionArguments: readonly string[];
  },
): Promise<void> {
  /**
   Where the program stands from now on.
   */
  const placed = join(
    binDirectory,
    program,
  );
  await copyFile(
    downloaded,
    placed,
  );
  await chmod(
    placed,
    PROGRAM_MODE,
  );
  await runProgramOrEnd({
    file: placed,
    args: versionArguments,
    cwd: process.cwd(),
  },);
}

/**
 Fetches the archive a lock row names for this platform, and checks it against the SHA-256 recorded beside it.

 @param lock - Parsed `chromapm.lock.json`

 @param rowId - Id of the tool's row in the lock

 @param tool - Name of the tool, for the file the archive is saved as

 @param platform - Names this runner platform has in the lock

 @param work - Empty folder to download into

 @returns Path of the checked archive

 @throws {@link StepExitError} With status 1 and a message when the row has no address or SHA-256 for the platform, or with
   the status of the failing download or check

 @example
 ```ts
 const archive = await fetchLockedArchive({ lock, rowId: 'chromapm', tool: 'chromapm', platform, work, },);
 ```
 */
export async function fetchLockedArchive(
  {
    lock,
    rowId,
    tool,
    platform,
    work,
  }: {
    readonly lock: unknown;
    readonly rowId: string;
    readonly tool: string;
    readonly platform: PlatformNames;
    readonly work: string;
  },
): Promise<string> {
  /**
   Where the lock says to download it.
   */
  const url = rawJsonTextOrEmpty(jsonAt({
    value: lock,
    keys: [
      'tools',
      rowId,
      'artifacts',
      platform.lockPlatform,
      'url',
    ],
  },),);
  /**
   The SHA-256 the lock records for it.
   */
  const sum = rawJsonTextOrEmpty(jsonAt({
    value: lock,
    keys: [
      'tools',
      rowId,
      'artifacts',
      platform.lockPlatform,
      'sha256',
    ],
  },),);
  if ((url === '') || (sum === '')) {
    sayOnStandardError(
      `::error::repo-tools-setup: chromapm.lock.json has no ${rowId} archive row for ${platform.lockPlatform}; run 'chromapm update'`,
    );
    throw new StepExitError(1,);
  }
  /**
   Where the archive lands, keeping an xz archive's own extension so `unpack` passes `tar` its compression flag.
   */
  const archive = join(
    work,
    `${tool}${url.endsWith('.tar.xz',) ? '.tar.xz' : '.tar.gz'}`,
  );
  await download({
    url,
    output: archive,
  },);
  await checkSha256({
    lines: [`${sum}  ${archive}`,],
    cwd: process.cwd(),
  },);
  return archive;
}

/**
 Fetches and checks the archive of one tool.

 @param lock - Parsed `chromapm.lock.json`

 @param tool - A name from {@link LOCKED_ARCHIVE_ROWS}, `file-enforcer` or `cargo-shadow`

 @param platform - Names this runner platform has in the lock and in archives

 @param work - Empty folder to download into

 @returns Path of the checked archive

 @throws {@link StepExitError} With status 1 for a lock without the tool's row, or with the status of the failing download or
   check

 @example
 ```ts
 const archive = fetchTool({ lock, tool: 'chromapm', platform, work, },);
 ```
 */
export async function fetchTool(
  {
    lock,
    tool,
    platform,
    work,
  }: {
    readonly lock: unknown;
    readonly tool: string;
    readonly platform: PlatformNames;
    readonly work: string;
  },
): Promise<string> {
  /**
   The lock row that names this tool's archive, when the tool has one of its own.
   */
  const rowId = LOCKED_ARCHIVE_ROWS.get(tool,);
  if (rowId !== undefined)
    return await fetchLockedArchive({
      lock,
      rowId,
      tool,
      platform,
      work,
    },);
  if (tool === 'file-enforcer')
    return await fetchReleaseArchive({
      lock,
      crate: 'monochromatic-file-enforcer-cli',
      work,
      target: platform.target,
    },);
  if (tool === 'cargo-shadow')
    return await fetchReleaseArchive({
      lock,
      crate: 'monochromatic-cargo-shadow',
      work,
      target: platform.target,
    },);
  throw new Error(`repo-tools-setup: tool '${tool}' has no download and was not rejected as unknown`,);
}
