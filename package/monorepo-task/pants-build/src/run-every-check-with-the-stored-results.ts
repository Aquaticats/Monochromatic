#!/usr/bin/env node

/**
 Runs every check of the repository with `pants test`, starting from the results other runs have stored, and packs the
 results that are left afterwards.

 It is what a rented machine does for `.github/workflows/checks-through-pants-test.yml`. The job hands the machine one
 packed file and takes one back, because the machine is signed in nowhere. Pants takes a stored result when everything a
 check reads is the same as when it passed, so nothing here chooses checks
 (`doc/decision/pants-decides-which-checks-run-and-remembers-what-passed.md`).

 With `THE_RUN_OF_THE_NIGHT=true` it runs everything and stores it anew. So a file which a check reads and no `BUILD` file
 names cannot hide a failure for longer than a day. Only this run starts the checks that are too long for a push
 (`at_night` in `what-a-check-is.py`).

 @example
 ```bash
 node package/monorepo-task/pants-build/src/run-every-check-with-the-stored-results.ts
 ```
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  mkdir,
} from 'node:fs/promises';
import {
  availableParallelism,
  homedir,
  userInfo,
} from 'node:os';
import {
  delimiter,
  join,
} from 'node:path';

/**
 The packed results, in the checkout's root, where `mvm run-commit` puts files and takes them from.
 */
const PACKED = 'check-results.tar.zst';

/**
 Folder Pants reads results from and writes them to. It is outside the checkout, so no check sees it change.
 */
const RESULTS = join(
  homedir(),
  'check-results',
);

/**
 How long a result is kept. The nightly run stores every result anew, so an older one belongs to a state of the
 repository that is gone.
 */
const KEPT_SINCE = '3 days ago';

/**
 How many checks run at once for each processor. Most of them start several processes themselves: 20 at once filled the
 64 processors of a rented machine on 2027-01-01.
 */
const CHECKS_PER_PROCESSOR = 0.3;

/**
 Folder of the stand-in for `cargo` on a rented machine. Pants asks each program for its version without a search path,
 and the stand-in refuses to answer then.
 */
const STAND_IN_FOR_CARGO = 'cargo-shadow-bin';

/**
 What this program reads from its surroundings.
 */
const {
  PATH = '',
  THE_RUN_OF_THE_NIGHT,
} = process.env;

/**
 Whether every check runs, also the long ones and those that passed before.
 */
const isNight = THE_RUN_OF_THE_NIGHT === 'true';

/**
 Number of the user, which names its runtime folder.
 */
const { uid, } = userInfo();

/**
 The search path without the stand-in.
 */
const searchPath = PATH
  .split(delimiter,)
  .filter(function isNoStandIn(folder,): boolean {
    return !folder.endsWith(STAND_IN_FOR_CARGO,);
  },)
  .join(delimiter,);

/**
 Variables the checks run with, beside the machine's own.
 */
const environment: Readonly<NodeJS.ProcessEnv> = {
  ...process.env,
  // One compile takes a share of the processors, because several run at once.
  CARGO_BUILD_JOBS: '8',
  CI: 'true',
  CONTAINER_LIMIT_DISK_WEIGHT: 'off',
  PATH: searchPath,
  // The machine is thrown away afterwards, so a task that isolates itself in a container elsewhere does without.
  RUN_WITHOUT_A_CONTAINER: 'true',
  XDG_RUNTIME_DIR: `/run/user/${String(uid,)}`,
};

/**
 Runs a program in the checkout with this program's own output.

 @param file - program's name

 @param args - its arguments

 @returns status it ended with, 1 when a signal ended it

 @throws Error when it could not be started
 */
async function run({
  file,
  args,
}: {
  readonly file: string;
  readonly args: readonly string[];
},): Promise<number> {
  /**
   The running program.
   */
  const child = spawn(
    file,
    args,
    {
      env: environment,
      stdio: 'inherit',
    },
  );
  await once(
    child,
    'exit',
  );
  return child.exitCode ?? 1;
}

/**
 Packs or unpacks the results.

 @param args - what `tar` is asked

 @throws Error when `tar` ends with another status than 0
 */
async function tar(args: readonly string[],): Promise<void> {
  /**
   How it ended.
   */
  const status = await run({
    file: 'tar',
    args: [
      // First, because `tar` takes each path from the folder named before it.
      `--directory=${RESULTS}`,
      '--zstd',
      `--file=${join(
        process.cwd(),
        PACKED,
      )}`,
      ...args,
    ],
  },);
  if (status !== 0)
    throw new Error(`tar ${args.join(' ',)} ended with status ${String(status,)}, so the stored results are not to be trusted.`,);
}

/**
 Whether an earlier run left results.

 @returns whether the packed file is there
 */
async function hasStoredResults(): Promise<boolean> {
  try {
    await access(PACKED,);
    return true;
  }
  catch (error) {
    console.log(`There are no stored results, so every check runs (${String(error,)}).`,);
    return false;
  }
}

await mkdir(
  RESULTS,
  { recursive: true, },
);

/**
 What the machine gets before the checks start. It is thrown away afterwards, so nothing here is taken back.
 */
const PREPARATION: readonly (readonly string[])[] = [
  // One user may hold 128 folder watches on Ubuntu. On 2027-01-02 eleven window tests failed because more tests than that
  // ran side by side on 64 processors.
  [
    'sudo',
    'sysctl',
    '--write',
    'fs.inotify.max_user_instances=8192',
  ],
  // The browser for the tests that look at a page.
  [
    'agent-browser',
    'install',
  ],
  // The tests of chromapm run below this checkout, whose own list asks for permission otherwise.
  [
    'chromapm',
    'allow',
    '--yes',
  ],
];
for (const [
  file = '',
  ...args
] of PREPARATION) {
  /**
   How this step ended.
   */
  // oxlint-disable-next-line no-await-in-loop -- steps print what they do, and mixed lines could not be told apart
  const ended = await run({
    file,
    args,
  },);
  if (ended !== 0)
    throw new Error(`${file} ${args.join(' ',)} ended with status ${String(ended,)}, so checks would fail for a reason that lies in the machine.`,);
}

/**
 Runs one Git LFS command.

 @param args - what it is asked

 @throws Error when it ends with another status than 0
 */
async function gitLfs(args: readonly string[],): Promise<void> {
  /**
   How it ended.
   */
  const ended = await run({
    file: 'git',
    args: [
      'lfs',
      ...args,
    ],
  },);
  if (ended !== 0)
    throw new Error(`git lfs ${args.join(' ',)} ended with status ${String(ended,)}, so tests would read the small texts that stand for large files.`,);
}

await gitLfs([
  'install',
  '--local',
],);
// A rented machine gets a small text in place of each picture, font and recording, and a test that opens one fails. All of
// them took 20 seconds on 2027-01-02, so no list says which package needs which.
await gitLfs([
  'pull',
  '--include=package/**',
],);
if (await hasStoredResults()) await tar(['--extract',],);
/**
 How the checks ended: 0 when all of them are green.
 */
const status = await run({
  file: 'systemd-run',
  args: [
    // Tests of our own tools move processes between groups, which the system allows only below a group of the user's own.
    // The machine starts this program in a group of the administrator.
    '--user',
    '--scope',
    '--quiet',
    '--collect',
    '--property=Delegate=yes',
    '--expand-environment=no',
    'pants',
    '--no-pantsd',
    // Tests write files into the checkout, and Pants would start every running check again for each of them. Nobody edits
    // files here.
    '--no-watch-filesystem',
    '--remote-provider=experimental-file',
    `--remote-store-address=file://${RESULTS}`,
    isNight ? '--no-remote-cache-read' : '--remote-cache-read',
    '--remote-cache-write',
    `--process-execution-local-parallelism=${String(Math.ceil(availableParallelism() * CHECKS_PER_PROCESSOR,),)}`,
    ...(isNight ? [] : ['--tag=-at-night',]),
    'test',
    '::',
  ],
},);
// Also after a red check, so the green ones do not run again.
await tar([
  '--create',
  // By the time a result was written. `--after-date` would also count the time it was unpacked here, which is always new.
  `--newer-mtime=${KEPT_SINCE}`,
  '.',
],);
process.exitCode = status;
