/**
 Fetching one tool's archive for the repository tools action, checking it and unpacking its program.

 The archive of `chromapm`, `git-policy-cli` and `monochromatic-lint` is the row of that tool in the checkout's toolchain
 lock (`chromapm.lock.json`, or `toolchain.lock.json` in a checkout of the era before the rename), checked against the
 SHA-256 recorded there; the archives of `file-enforcer` and `cargo-shadow` are release assets of the version the lock names,
 checked against the checksums file of that release. The installer route of `cargo nextest`, whose lock row names no archive,
 lives in `repo-tools-setup-cargo-installs.ts`. `curl`, `sha256sum` and `tar` run as they did in the shell step, so their
 output and statuses are unchanged. Imports only `node:` modules and sibling files that do, because the action runs on a
 runner that has no dependencies installed.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  jsonAt,
  rawJsonTextOrEmpty,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import type {
  LockFile,
  LockLayout,
} from './repo-tools-setup-lock-layout.ts';
import { missingRowLine, } from './repo-tools-setup-lock-rows.ts';

//region The names a runner platform has

/**
 The names a runner platform has in the lock and in release archives.
 */
export type PlatformNames = {
  /**
   Platform id of the artifact rows in `toolchain.lock.json`.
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
  'mpm-shadow',
  'file-enforcer',
  'cargo-shadow',
  'git-policy-cli',
  'monochromatic-lint',
  'nextest',
  'caddy',
  'pagefind',
  'agent-browser',
]);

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

//region Fetching one archive

/**
 The download flags every fetch uses: fail on an HTTP error, print nothing but errors, follow redirects.
 */
const CURL_FLAGS = [
  '--fail',
  '--silent',
  '--show-error',
  '--location',
] as const;

/**
 Downloads a file with `curl`.

 @param url - Address to fetch

 @param output - File to write

 @throws {@link StepExitError} With curl's status when the download fails

 @example
 ```ts
 download({ url: 'https://example.invalid/a.tar.gz', output: '/path/a.tar.gz', },);
 ```
 */
async function download(
  {
    url,
    output,
  }: {
    readonly url: string;
    readonly output: string;
  },
): Promise<void> {
  await runProgramOrEnd({
    file: 'curl',
    args: [
      ...CURL_FLAGS,
      '--output',
      output,
      url,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Checks lines of `<sha256>  <file>` with `sha256sum --check`, which prints one `<file>: OK` line per file.

 @param lines - Lines to check; none gives `sha256sum`'s own "no properly formatted checksum lines" failure

 @param cwd - Directory the file names in the lines are relative to

 @throws {@link StepExitError} With status 1 when `sha256sum` rejects a line

 @example
 ```ts
 checkSha256({ lines: [`${sum}  ${archive}`,], },);
 ```
 */
async function checkSha256(
  {
    lines,
    cwd,
  }: {
    readonly lines: readonly string[];
    readonly cwd: string;
  },
): Promise<void> {
  await runProgramOrEnd({
    file: 'sha256sum',
    args: ['--check',],
    input: lines.map(function lineWithBreak(line: string,) {
      return `${line}\n`;
    },)
      .join('',),
    cwd,
  },);
}

/**
 Fetches the release archive of a crate version and checks it against the checksums file of that release.

 @param lockFile - The checkout's lock and the era whose file it is, which the message names

 @param crate - Crate name, whose lock row is `cargo:<crate>`

 @param work - Empty folder to download into

 @param target - Rust target triple of this runner

 @returns Path of the checked archive

 @throws {@link StepExitError} With status 1 when the lock has no row for the crate, or with the status of the failing `curl`
   or `sha256sum`

 @example
 ```ts
 const archive = fetchReleaseArchive({ lock, crate: 'monochromatic-file-enforcer-cli', work, target, },);
 ```
 */
async function fetchReleaseArchive(
  {
    lockFile,
    crate,
    work,
    target,
  }: {
    readonly lockFile: LockFile;
    readonly crate: string;
    readonly work: string;
    readonly target: string;
  },
): Promise<string> {
  /**
   Version the lock records for the crate.
   */
  const version = rawJsonTextOrEmpty(jsonAt({
    value: lockFile.lock,
    keys: [
      'tools',
      `cargo:${crate}`,
      'version',
    ],
  },),);
  if (version === '') {
    sayOnStandardError(missingRowLine({
      lockFile,
      missing: `cargo:${crate} row`,
    },),);
    throw new StepExitError(1,);
  }
  /**
   File name of the archive in the release.
   */
  const name = `${crate}-${version}-${target}.tar.gz`;
  /**
   File name of the release's checksums file.
   */
  const sums = `${crate}-${version}-sha256sums.txt`;
  /**
   Where the release's files are.
   */
  const base = `https://github.com/${requiredEnvironment('GITHUB_REPOSITORY',)}/releases/download/${crate}-v${version}`;
  /**
   Where the archive lands.
   */
  const archive = join(
    work,
    name,
  );
  await download({
    url: `${base}/${name}`,
    output: archive,
  },);
  await download({
    url: `${base}/${sums}`,
    output: join(
      work,
      sums,
    ),
  },);
  /**
   Lines of the checksums file; the shell step read them with `grep`.
   */
  const matching = await checksumLinesFor({
    path: join(
      work,
      sums,
    ),
    name,
  },);
  await checkSha256({
    lines: matching,
    cwd: work,
  },);
  return archive;
}

/**
 Reads the lines of a checksums file that end with an archive's file name, as `grep " <name>$"` selects them.

 @param path - Checksums file

 @param name - Archive file name

 @returns The matching lines, none when no line names the archive

 @example
 ```ts
 const lines = checksumLinesFor({ path: sums, name: 'a.tar.gz', },);
 ```
 */
async function checksumLinesFor(
  {
    path,
    name,
  }: {
    readonly path: string;
    readonly name: string;
  },
): Promise<readonly string[]> {
  return (await readFile(
    path,
    'utf8',
  ))
    .split('\n',)
    .filter(function namesArchive(line: string,) {
      return line.endsWith(` ${name}`,);
    },);
}

//endregion Fetching one archive

//region Unpacking and fetching a tool

/**
 Extracts the program from a checked archive into the folder that goes on `PATH`, then prints its version.

 The archive may hold the program at its root, as Caddy's release archive does (`LICENSE`, `README.md` and `caddy`),
 or inside one folder of its own, as this repository's Rust tools publish it. The member is found wherever it is, and the
 number of folders above it is what `tar --strip-components` is given, so both layouts land the program in
 `binDirectory`.

 @param archive - Checked archive

 @param binDirectory - Folder that receives the program

 @param program - Program name, the last path segment of the archive member to extract

 @param archiveLabel - How the archive is named in a message: the tool it was fetched for

 @param layout - The era whose lock named the archive, which the message names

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
    layout,
  }: {
    readonly archive: string;
    readonly binDirectory: string;
    readonly program: string;
    readonly archiveLabel: string;
    readonly layout: LockLayout;
  },
): Promise<void> {
  /**
   The archive's member names, one per line.
   */
  const listing = await runProgram({
    file: 'tar',
    args: [
      '--list',
      '--gzip',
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
      `::error::repo-tools-setup: the archive of ${archiveLabel} holds no file named ${program}, so nothing was installed. Either the archive could not be read (tar says why above) or the release lays its files out differently from what this action expects; open the release named in ${layout.lockFileName} and check the file names in it.`,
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
      '--gzip',
      '--file',
      archive,
      `--strip-components=${String(stripComponents,)}`,
      '--directory',
      binDirectory,
      member,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: join(
      binDirectory,
      program,
    ),
    args: ['--version',],
    cwd: process.cwd(),
  },);
}

/**
 Fetches the archive a lock row names for this platform, and checks it against the SHA-256 recorded beside it.

 @param lockFile - The checkout's lock and the era whose file it is, which the message names

 @param rowId - Id of the tool's row in the lock

 @param tool - Name of the tool, for the file the archive is saved as

 @param platform - Names this runner platform has in the lock

 @param work - Empty folder to download into

 @returns Path of the checked archive

 @throws {@link StepExitError} With status 1 and a message when the row has no address or SHA-256 for the platform, or with
   the status of the failing download or check

 @example
 ```ts
 const archive = await fetchLockedArchive({ lock, rowId: 'mpm-shadow', tool: 'mpm-shadow', platform, work, },);
 ```
 */
export async function fetchLockedArchive(
  {
    lockFile,
    rowId,
    tool,
    platform,
    work,
  }: {
    readonly lockFile: LockFile;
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
    value: lockFile.lock,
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
    value: lockFile.lock,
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
      missingRowLine({
        lockFile,
        missing: `${rowId} archive row for ${platform.lockPlatform}`,
      },),
    );
    throw new StepExitError(1,);
  }
  /**
   Where the archive lands.
   */
  const archive = join(
    work,
    `${tool}.tar.gz`,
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

 @param lockFile - The lock the tool's row is in, and the era whose file it is

 @param tool - One of `chromapm`, `mpm-shadow`, `file-enforcer`, `cargo-shadow`, `git-policy-cli`, `monochromatic-lint`,
   `caddy`

 @param platform - Names this runner platform has in the lock and in archives

 @param work - Empty folder to download into

 @returns Path of the checked archive

 @throws {@link StepExitError} With status 1 for a lock without the tool's row, or with the status of the failing download or
   check

 @example
 ```ts
 const archive = fetchTool({ lockFile, tool: 'mpm-shadow', platform, work, },);
 ```
 */
export async function fetchTool(
  {
    lockFile,
    tool,
    platform,
    work,
  }: {
    readonly lockFile: LockFile;
    readonly tool: string;
    readonly platform: PlatformNames;
    readonly work: string;
  },
): Promise<string> {
  // The toolchain tool's row is its own name in both eras, `chromapm` since the rename and `mpm-shadow` before it, and
  // the lock this route was given belongs to the era the name belongs to, so neither name ever installs the other era's
  // archive.
  if ((tool === 'chromapm') || (tool === 'mpm-shadow'))
    return await fetchLockedArchive({
      lockFile,
      rowId: tool,
      tool,
      platform,
      work,
    },);
  if (tool === 'git-policy-cli')
    return await fetchLockedArchive({
      lockFile,
      rowId: 'cargo:monochromatic-git-policy-cli',
      tool,
      platform,
      work,
    },);
  if (tool === 'monochromatic-lint')
    return await fetchLockedArchive({
      lockFile,
      rowId: 'cargo:monochromatic-lint',
      tool,
      platform,
      work,
    },);
  // Caddy's row names a release archive of its own (`bin-sourced` in the plan), whose program sits at the archive root
  // beside the license and the readme; `unpack` reads that layout.
  if (tool === 'caddy')
    return await fetchLockedArchive({
      lockFile,
      rowId: 'caddy',
      tool,
      platform,
      work,
    },);
  if (tool === 'file-enforcer')
    return await fetchReleaseArchive({
      lockFile,
      crate: 'monochromatic-file-enforcer-cli',
      work,
      target: platform.target,
    },);
  if (tool === 'cargo-shadow')
    return await fetchReleaseArchive({
      lockFile,
      crate: 'monochromatic-cargo-shadow',
      work,
      target: platform.target,
    },);
  throw new Error(`repo-tools-setup: tool '${tool}' has no download and was not rejected as unknown`,);
}
