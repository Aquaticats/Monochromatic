/**
 The step of `.github/actions/pants-setup` that installs the Pants binary `chromapm.lock.json` records, for Linux and macOS.

 @module
 */

import {
  chmod,
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  readJsonFile,
  requiredEnvironment,
  runProgramOrEnd,
} from './github-actions-step-support.ts';
import {
  fetchFile,
  requireSha256,
} from './pants-setup-download.ts';
import {
  addToPath,
  exactVersion,
  LOCK_PATH,
  lockText,
  RUNNER_PLATFORMS,
  withPathFirst,
} from './pants-setup-values.ts';

/**
 Permission bits of the installed binary: the owner reads, writes and runs it, everyone else reads and runs it.
 */
const EXECUTABLE_MODE = 0o755;

/**
 Downloads the locked Pants binary, checks it, and puts it and the workspace's `node_modules/.bin` on `PATH`.

 Reads `RUNNER_PLATFORM`, `RUNNER_TEMP`, `GITHUB_WORKSPACE` and `GITHUB_PATH`.

 @throws {@link StepExitError} With status 1 for a runner the lock has no Pants for, a lock without its row or a wrong
   checksum, or with the status of the failing download or `pants`

 @example
 ```ts
 await installPants();
 ```
 */
export async function installPants(): Promise<void> {
  /**
   The runner platform, such as `Linux-X64`.
   */
  const runnerPlatform = requiredEnvironment('RUNNER_PLATFORM',);
  /**
   The platform's id in the lock.
   */
  const lockPlatform = RUNNER_PLATFORMS.get(runnerPlatform,)
    ?.lockPlatform;
  if (lockPlatform === undefined)
    failWith({
      message: `::error::pants-setup: unsupported runner ${runnerPlatform}. Pants publishes no binary this action installs there.`,
      status: 1,
    },);
  /**
   The lock.
   */
  const lock = await readJsonFile(LOCK_PATH,);
  /**
   Keys that lead to this platform's archive row.
   */
  const row = [
    'tools',
    'pants',
    'artifacts',
    lockPlatform,
  ];
  /**
   Pinned version.
   */
  const pinned = lockText({
    lock,
    keys: [
      'tools',
      'pants',
      'version',
    ],
  },);
  /**
   Address of the binary.
   */
  const url = lockText({
    lock,
    keys: [
      ...row,
      'url',
    ],
  },);
  /**
   Its SHA-256.
   */
  const sha256 = lockText({
    lock,
    keys: [
      ...row,
      'sha256',
    ],
  },);
  if ((pinned === '') || (url === '')
    || (sha256 === ''))
    failWith({
      message: `::error::pants-setup: ${LOCK_PATH} has no Pants version, url or sha256 for ${lockPlatform}; run 'chromapm update'.`,
      status: 1,
    },);
  /**
   The version, spelled as one, so it can name a folder.
   */
  const version = exactVersion({
    version: pinned,
    what: `the Pants version in ${LOCK_PATH}`,
  },);
  /**
   Folder the binary is installed into.
   */
  const installed = join(
    requiredEnvironment('RUNNER_TEMP',),
    `pants-${version}`,
  );
  await mkdir(
    installed,
    { recursive: true, },
  );
  /**
   The binary.
   */
  const program = join(
    installed,
    'pants',
  );
  await fetchFile({
    url,
    output: program,
  },);
  await requireSha256({
    path: program,
    expected: sha256,
    recordedBy: LOCK_PATH,
  },);
  await chmod(
    program,
    EXECUTABLE_MODE,
  );
  await runProgramOrEnd({
    file: program,
    args: ['--version',],
    cwd: process.cwd(),
    env: withPathFirst(installed,),
  },);
  // The workspace's own programs are searched before Pants' folder, which is searched before what was there.
  await addToPath([
    installed,
    join(
      requiredEnvironment('GITHUB_WORKSPACE',),
      'node_modules',
      '.bin',
    ),
  ],);
}
