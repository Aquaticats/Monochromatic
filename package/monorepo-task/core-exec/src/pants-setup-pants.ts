/**
 The step of `.github/actions/pants-setup` that installs the Pants binary `chromapm.lock.json` records, for Linux and macOS,
 and puts the `pants` command guard in front of it.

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
  lockedArchives,
  requireSha256,
} from './pants-setup-download.ts';
import {
  addToPath,
  exactVersion,
  LOCK_PATH,
  lockText,
  runnerPlatform,
  withPathFirst,
} from './pants-setup-values.ts';
import { GUARD_FOLDER_NAME, } from './pants-program-on-search-path.ts';

/**
 Permission bits of the installed binary: the owner reads, writes and runs it, everyone else reads and runs it.
 */
const EXECUTABLE_MODE = 0o755;

/**
 The folder holding only the `pants` command guard, beside this program, so a checkout that has one has the other.
 */
const GUARD_FOLDER = join(
  import.meta.dirname,
  GUARD_FOLDER_NAME,
);

/**
 Downloads the locked Pants binary, checks it, and puts it, the workspace's `node_modules/.bin` and the command guard
 on `PATH`. The guard is searched first and starts this binary for every command it does not refuse.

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
  const runner = requiredEnvironment('RUNNER_PLATFORM',);
  /**
   Names of this platform.
   */
  const platform = runnerPlatform(runner,);
  if (platform.lockPlatform === undefined)
    failWith({
      message: `::error::pants-setup: unsupported runner ${runner}. Pants publishes no binary this action installs there.`,
      status: 1,
    },);
  /**
   Pinned version.
   */
  const pinned = lockText({
    lock: await readJsonFile(LOCK_PATH,),
    keys: [
      'tools',
      'pants',
      'version',
    ],
  },);
  if (pinned === '')
    failWith({
      message: `::error::pants-setup: ${LOCK_PATH} has no Pants version; run 'chromapm update'.`,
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
   The binary of that version for this platform. The version asked for is the pinned one, so the lock answers or ends the
   step.
   */
  const [source,] = await lockedArchives({
    tool: 'pants',
    version,
    platform,
  },);
  /* v8 ignore next 2 -- @preserve: the lock is asked for its own version on a platform that has an id */
  if (source === undefined)
    throw new Error('the lock gave no archive for its own version',);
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
    url: source.url,
    output: program,
  },);
  await requireSha256({
    path: program,
    expected: source.sha256,
    recordedBy: source.recordedBy,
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
  // The last is searched first: the guard, then the workspace's own programs, then Pants' folder, then what was there.
  await addToPath([
    installed,
    join(
      requiredEnvironment('GITHUB_WORKSPACE',),
      'node_modules',
      '.bin',
    ),
    GUARD_FOLDER,
  ],);
}
