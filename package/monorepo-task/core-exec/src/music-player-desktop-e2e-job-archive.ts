/**
 Unpacking the packed Linux x64 release file and the locked nested compositor for the desktop end-to-end release
 step, and the setup failure line every stage of that step reports.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  chmod,
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  basename,
  join,
  resolve,
} from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import {
  curlDownloadRetryFlags,
} from '@monochromatic-dev/download-retry-core/ts';

import {
  isExecutable,
  pathFacts,
  readJsonFile,
  runProgram,
  say,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  archiveNameOf,
  type CompositorLockRow,
  compositorRowOf,
  programPathOf,
} from './music-player-desktop-e2e-job-lock.ts';

/**
 Program name of the nested compositor on `PATH`.
 */
export const COMPOSITOR_PROGRAM = 'monochromatic-nested-wayland-session';

/**
 Suffix of the compositor's release archive name.
 */
const COMPOSITOR_ARCHIVE_SUFFIX = '.tar.gz';

/**
 Permission bits of the compositor program after unpacking.
 */
const COMPOSITOR_PROGRAM_MODE = 0o755;

/**
 How many leading digits of the compositor checksum a message quotes.
 */
const CHECKSUM_PREVIEW_LENGTH = 12;

/**
 Reads the compositor row, turning a missing row into the setup failure line.

 @returns The lock row's version, URL and SHA-256

 @throws {@link SetupFailedError} When the lock row is incomplete

 @example
 ```ts
 const row = await readCompositorRow();
 ```
 */
async function readCompositorRow(): Promise<CompositorLockRow> {
  try {
    return compositorRowOf(await readJsonFile('chromapm.lock.json',),);
  }
  catch (error) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the nested compositor lock row',
      reason: caughtValueText(error,),
    },),);
  }
}

/**
 A setup stage that did not come up, told as such.

 The step catches it, prints its line last and ends red: a setup failure is never a green step that skipped the suite.
 */
export class SetupFailedError extends Error {
  /**
   The stage that did not come up and why, as one line.

   @param message - `SETUP FAILED: <stage>: <reason>`
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'SetupFailedError';
  }
}

/**
 The line of one setup failure.

 @param stage - What was being brought up

 @param reason - Why it did not come up

 @returns The `SETUP FAILED:` line

 @example
 ```ts
 const line = setupLineOf({ stage: 'PipeWire', reason: 'pactl info failed', },);
 ```
 */
export function setupLineOf(
  {
    stage,
    reason,
  }: {
    readonly reason: string;
    readonly stage: string;
  },
): string {
  return `SETUP FAILED: ${stage}: ${reason}`;
}

/**
 Finds the packed Linux x64 file. The step asks for it before it installs anything, so a missing file ends it at once.

 @param version - Product version the release publishes

 @returns The packed file's absolute path

 @throws {@link SetupFailedError} When the packed file is absent

 @example
 ```ts
 const archive = await packedArchiveOf({ version, },);
 ```
 */
export async function packedArchiveOf({ version, }: { readonly version: string; },): Promise<string> {
  /**
   The packed file the packaging step wrote.
   */
  const archive = resolve(
    'dist',
    archiveNameOf(version,),
  );
  if (!(await pathFacts(archive,)).isFile) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the packed Linux x64 file',
      reason: `${archive} is not there, so the bytes about to be published cannot be the ones under test. The build-linux-x64 job's packaging step wrote it and uploaded it as asset-linux-x64, which this job downloads into dist/.`,
    },),);
  }
  return archive;
}

/**
 Unpacks the packed Linux x64 file and checks the program it holds prints this version.

 @param archive - The packed file

 @param version - Product version the release publishes

 @param extracted - Folder to unpack into

 @returns The unpacked program's path

 @throws {@link SetupFailedError} When the packed file does not unpack, or its program prints another version

 @example
 ```ts
 const program = await unpackPackedProgram({ archive, version, extracted, },);
 ```
 */
export async function unpackPackedProgram(
  {
    archive,
    version,
    extracted,
  }: {
    readonly archive: string;
    readonly extracted: string;
    readonly version: string;
  },
): Promise<string> {
  await mkdir(
    extracted,
    { recursive: true, },
  );
  /**
   What unpacking left.
   */
  const unpacked = await runProgram({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      extracted,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if (unpacked.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'unpacking the packed Linux x64 file',
      reason: `tar ended with status ${String(unpacked.status,)}: ${unpacked.stderr
        .trim()}`,
    },),);
  }
  /**
   The program inside the unpacked tree.
   */
  const program = programPathOf({
    extracted,
    version,
  },);
  if (!(await isExecutable(program,))) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the packed Linux x64 file',
      reason: `${archive} holds no runnable program at ${program}, so the packed file this job built is not the file the release publishes.`,
    },),);
  }
  /**
   What the unpacked program prints for `--version`.
   */
  const printed = await runProgram({
    file: program,
    args: ['--version',],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if ((printed.status !== 0) || (withoutTrailingLineBreaks(printed.stdout,) !== `music-player ${version}`)) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the unpacked program',
      reason: `${program} printed "${withoutTrailingLineBreaks(printed.stdout,)}" for --version (exit ${String(printed.status,)}${printed.stderr
        .trim()
        === '' ? '' : `: ${printed.stderr
          .trim()}`}), not "music-player ${version}"; the packed file does not hold this release's program.`,
    },),);
  }
  return program;
}

/**
 Downloads the nested compositor from the archive row of `chromapm.lock.json` for Linux x64, checks its SHA-256 and
 unpacks it: the lock entry is the only source of its version and address.

 @param folder - Folder the archive and the unpacked tree go into

 @returns The compositor's absolute path

 @throws {@link SetupFailedError} When the lock row is incomplete, the download or checksum fails, or it prints another version

 @example
 ```ts
 const compositor = await compositorPathOf({ folder: '/tmp/compositor', },);
 ```
 */
export async function compositorPathOf({ folder, }: { readonly folder: string; },): Promise<string> {
  /**
   The version and archive the lock promises.
   */
  const promised = await readCompositorRow();
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The checked archive's path.
   */
  const archive = join(
    folder,
    basename(new URL(promised.url,).pathname),
  );
  /**
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   What downloading it left.
   */
  const downloaded = await runProgram({
    file: 'curl',
    args: [
      '--fail',
      '--location',
      ...curlDownloadRetryFlags(),
      '--max-time',
      '180',
      '--output',
      archive,
      promised.url,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if (downloaded.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the nested compositor download',
      reason: `curl ended with status ${String(downloaded.status,)} fetching ${promised.url}: ${downloaded.stderr
        .trim()}`,
    },),);
  }
  /**
   The SHA-256 of the bytes fetched.
   */
  const actual = createHash('sha256',)
    .update(await readFile(archive,),)
    .digest('hex',);
  if (actual !== promised.sha256) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the nested compositor checksum',
      reason: `${promised.url} has SHA-256 ${actual}, not the ${promised.sha256} that chromapm.lock.json records for cargo:monochromatic-nested-wayland-session ${promised.version}.`,
    },),);
  }
  /**
   Folder the archive is unpacked into.
   */
  const extracted = join(
    folder,
    'unpacked',
  );
  await mkdir(
    extracted,
    { recursive: true, },
  );
  /**
   What unpacking left.
   */
  const unpacked = await runProgram({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      extracted,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if (unpacked.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the nested compositor archive',
      reason: `tar ended with status ${String(unpacked.status,)} unpacking ${archive}: ${unpacked.stderr
        .trim()}`,
    },),);
  }
  /**
   The downloaded archive's file name.
   */
  const archiveName = basename(promised.url,);
  /**
   The archive's top folder, without the suffix.
   */
  const topFolder = archiveName.endsWith(COMPOSITOR_ARCHIVE_SUFFIX,)
    ? archiveName.slice(
      0,
      archiveName.length - COMPOSITOR_ARCHIVE_SUFFIX.length,
    )
    : archiveName;
  /**
   The compositor program inside the unpacked tree.
   */
  const program = join(
    extracted,
    topFolder,
    COMPOSITOR_PROGRAM,
  );
  if (!(await isExecutable(program,))) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the nested compositor archive',
      reason: `${promised.url} holds no runnable ${COMPOSITOR_PROGRAM} at ${program}.`,
    },),);
  }
  await chmod(
    program,
    COMPOSITOR_PROGRAM_MODE,
  );
  /**
   What the unpacked compositor prints for `--version`.
   */
  const printed = await runProgram({
    file: program,
    args: ['--version',],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
    reportStartFailure: false,
  },);
  if ((printed.status !== 0) || (!printed.stdout
    .includes(promised.version,))) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the nested compositor',
      reason: `${program} printed "${printed.stdout
        .trim()}" for --version (exit ${String(printed.status,)}), not the ${promised.version} its chromapm.lock.json row (${promised.url}, sha256 ${promised.sha256
          .slice(
            0,
            CHECKSUM_PREVIEW_LENGTH,
          )}...) names.`,
    },),);
  }
  say(`compositor ${program} is the locked ${promised.version} from chromapm.lock.json`);
  return program;
}
