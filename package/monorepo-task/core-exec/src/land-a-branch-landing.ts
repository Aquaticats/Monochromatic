/**
 Lands a finished branch on main: checks the worktree, merges origin/main into the branch, runs the quick checks before
 main, takes the repository landing lock, fetches again and repeats the checks when main moved code, then merges into main
 and waits for origin/main to hold the branch head.

 @module
 */

import {
  mkdir,
  writeFile,
} from "node:fs/promises";
import {
  join,
  resolve,
} from "node:path";

import { takeLandingLock, } from "./land-a-branch-landing-lock.ts";
import { waitUntilOriginHolds, } from "./land-a-branch-origin-wait.ts";
import {
  conflictedPaths,
  gitLine,
  mainCheckoutOf,
  mergeOriginMain,
} from "./land-a-branch-questions-to-git.ts";
import { run, } from "./land-a-branch-running-a-program.ts";

/**
 What one quick-checks run answered.
 */
export type QuickChecksOutcome = {
  readonly exitStatus: number;
  readonly output: string
};

/**
 Runs the quick checks in a worktree; a unit test injects its stand-in here.
 */
export type QuickChecksRunner = (request: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv
}) => Promise<QuickChecksOutcome>;

/**
 What lands one branch.
 */
export type Landing = {
  readonly worktree: string;
  readonly message: string;
  readonly beforeLanding?: string;
  readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv;
  readonly report: (line: string) => void;
  readonly deadlineSeconds?: number
};

/**
 The quick-checks program run in the worktree.
 */
const QUICK_CHECKS_SCRIPT = 'package/monorepo-task/core-exec/src/quick-checks-before-main.ts';

/**
 The lock file inside the repository's common Git folder.
 */
const LOCK_FILE_NAME = 'land-a-branch-on-main.lock';

/**
 How long a landing waits for `origin/main` to hold the merge, as the landing script did.
 */
const ORIGIN_WAIT_SECONDS = 300;

/**
 Folder under the worktree that holds the landing's output logs.
 */
const LOG_FOLDER = '.cache/land-a-branch-on-main';

/**
 Log of the quick checks inside {@link LOG_FOLDER}.
 */
const QUICK_CHECKS_LOG = 'quick-checks.log';

/**
 Log of the before-landing command inside {@link LOG_FOLDER}.
 */
const BEFORE_LANDING_LOG = 'before-landing.log';

/**
 Prefix of every path under the documentation folder.
 */
const DOC_PREFIX = 'doc/';

/**
 Runs the quick checks before `main` in the worktree.

 @param worktree - absolute path of the worktree

 @param environment - the environment the program gets

 @returns the exit status and both output streams

 @example
 ```ts
 await runQuickChecksBeforeMain({ worktree: '/r', environment: process.env });
 ```
 */
export async function runQuickChecksBeforeMain({
  worktree,
  environment,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<QuickChecksOutcome> {
  /**
   What the quick-checks program answered.
   */
  const answer = await run({
    program: 'node',
    args: [QUICK_CHECKS_SCRIPT,],
    cwd: worktree,
    environment,
  },);
  return {
    exitStatus: answer.exitStatus,
    output: `${answer.stdout}${answer.stderr}`,
  };
}

/**
 Runs the quick checks and the before-landing command, keeping both outputs in the worktree's log folder.

 @param worktree - absolute path of the worktree

 @param beforeLanding - the caller's command line, when one was given

 @param quickChecks - the quick-checks runner

 @param environment - the environment the programs get

 @param logFolder - folder holding the logs

 @throws Error naming the log when a check is red

 @example
 ```ts
 await runChecks({ worktree: '/r', quickChecks, environment, logFolder: '/r/.cache/logs' });
 ```
 */
async function runChecks({
  worktree,
  beforeLanding,
  quickChecks,
  environment,
  logFolder,
}: {
  readonly worktree: string;
  readonly beforeLanding?: string;
  readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv;
  readonly logFolder: string
},): Promise<void> {
  /**
   What the quick checks answered.
   */
  const quick = await quickChecks({
    worktree,
    environment,
  },);
  /**
   Log holding the quick checks' output.
   */
  const quickLog = join(
    logFolder,
    QUICK_CHECKS_LOG,
  );
  await writeFile(
    quickLog,
    quick.output,
  );
  if (quick.exitStatus !== 0) throw new Error(`the quick checks are red; output is ${quickLog}`,);
  if (beforeLanding === undefined) return;
  /**
   What the before-landing command answered.
   */
  const before = await run({
    program: beforeLanding,
    args: [],
    cwd: worktree,
    environment,
    shell: true,
  },);
  /**
   Log holding the before-landing command's output.
   */
  const beforeLog = join(
    logFolder,
    BEFORE_LANDING_LOG,
  );
  await writeFile(
    beforeLog,
    `${before.stdout}${before.stderr}`,
  );
  if (before.exitStatus !== 0) throw new Error(`--before-landing failed; output is ${beforeLog}`,);
}

/**
 Lands a finished branch on `main`, printing one line per step through the report callback.

 @param worktree - absolute path of the worktree holding the branch

 @param message - the merge commit's message

 @param beforeLanding - the caller's command line to run after the quick checks, when one was given

 @param quickChecks - the quick-checks runner

 @param environment - the environment every program gets

 @param report - receives each step's line

 @param deadlineSeconds - how long to wait for `origin/main` to hold the merge

 @returns the landed commit

 @throws Error naming what blocks the landing

 @example
 ```ts
 await landBranch({ worktree: '/r', message: 'Land it', quickChecks, environment: process.env, report: console.log });
 ```
 */
export async function landBranch({
  worktree,
  message,
  beforeLanding,
  quickChecks,
  environment,
  report,
  deadlineSeconds = ORIGIN_WAIT_SECONDS,
}: Landing,): Promise<string> {
  //region 1. The worktree is clean and on a branch other than main
  /**
   What `git status --porcelain` printed.
   */
  const status = await gitLine({
    cwd: worktree,
    args: [
      'status',
      '--porcelain',
    ],
    environment,
  },);
  if (status !== '') throw new Error(`the worktree is not clean: ${status.split('\n',)
    .join(', ',)}`,);
  /**
   The checked-out branch's name.
   */
  const branch = await gitLine({
    cwd: worktree,
    args: [
      'rev-parse',
      '--abbrev-ref',
      'HEAD',
    ],
    environment,
  },);
  if (branch === 'main') throw new Error('the worktree is on main, not on a branch to land',);
  if (branch === 'HEAD') throw new Error('the worktree has a detached HEAD, not a branch to land',);
  report(`worktree clean on ${branch}`,);
  //endregion
  //region 2. Fetch and merge origin/main into the branch
  /**
   What fetching the origin answered.
   */
  const fetched = await run({
    program: 'git',
    args: [
      'fetch',
      'origin',
    ],
    cwd: worktree,
    environment,
  },);
  if (fetched.exitStatus !== 0) throw new Error(`fetching origin failed: ${`${fetched.stdout}${fetched.stderr}`.trim()}`,);
  /**
   The commit of `origin/main` the checks will have seen.
   */
  const checkedMain = await gitLine({
    cwd: worktree,
    args: [
      'rev-parse',
      'origin/main',
    ],
    environment,
  },);
  await mergeOriginMain({
    worktree,
    branch,
    environment,
  },);
  report(`origin/main merged into ${branch}`,);
  //endregion
  //region 3. Run the quick checks and the caller's before-landing command
  /**
   Folder holding this landing's output logs.
   */
  const logFolder = join(
    worktree,
    LOG_FOLDER,
  );
  await mkdir(
    logFolder,
    { recursive: true, },
  );
  /**
   The before-landing option spread into the check run when one was given.
   */
  const beforeOption = beforeLanding === undefined ? {} : { beforeLanding, };
  await runChecks({
    worktree,
    ...beforeOption,
    quickChecks,
    environment,
    logFolder,
  },);
  report(beforeLanding === undefined ? 'quick checks passed' : 'quick checks and --before-landing passed',);
  //endregion
  //region 4. Take the landing lock
  /**
   The repository's common Git folder.
   */
  const commonDirectory = await gitLine({
    cwd: worktree,
    args: [
      'rev-parse',
      '--git-common-dir',
    ],
    environment,
  },);
  /**
   The lock file's path in the common Git folder.
   */
  const lockPath = join(
    resolve(
      worktree,
      commonDirectory,
    ),
    LOCK_FILE_NAME,
  );
  /**
   The held landing lock, released when this scope ends.
   */
  await using _lock = await takeLandingLock({
    lockPath,
    environment,
  },);
  report('landing lock taken',);
  //endregion
  //region 5. Fetch again and rerun the checks when main moved code
  /**
   What the second fetch answered.
   */
  const fetchedAgain = await run({
    program: 'git',
    args: [
      'fetch',
      'origin',
    ],
    cwd: worktree,
    environment,
  },);
  if (fetchedAgain.exitStatus !== 0) throw new Error(`fetching origin failed: ${`${fetchedAgain.stdout}${fetchedAgain.stderr}`.trim()}`,);
  /**
   The commit of `origin/main` after the second fetch.
   */
  const mainNow = await gitLine({
    cwd: worktree,
    args: [
      'rev-parse',
      'origin/main',
    ],
    environment,
  },);
  if (mainNow === checkedMain) report('main stood still',);
  else {
    /**
     Paths `main` brought since the checks.
     */
    const moved = await gitLine({
      cwd: worktree,
      args: [
        'diff',
        '--name-only',
        checkedMain,
        mainNow,
      ],
      environment,
    },);
    /**
     Whether `main` brought anything outside `doc/`.
     */
    const broughtCode = moved.split('\n',)
      .some(function isCodePath(path: string,): boolean {
        return (path !== '') && (!path.startsWith(DOC_PREFIX,));
      },);
    await mergeOriginMain({
      worktree,
      branch,
      environment,
    },);
    if (broughtCode) {
      await runChecks({
        worktree,
        ...beforeOption,
        quickChecks,
        environment,
        logFolder,
      },);
      report('main moved with code; checks passed again',);
    }
    else report('main moved with doc pages only; checks not run again',);
  }
  //endregion
  //region 6. Merge into main and wait for origin/main
  /**
   Absolute path of the main checkout.
   */
  const mainCheckout = await mainCheckoutOf({
    worktree,
    environment,
  },);
  /**
   The branch's checked-out branch name in the main checkout.
   */
  const mainBranch = await gitLine({
    cwd: mainCheckout,
    args: [
      'rev-parse',
      '--abbrev-ref',
      'HEAD',
    ],
    environment,
  },);
  if (mainBranch !== 'main') throw new Error(`the main checkout is on ${mainBranch}, not main`,);
  /**
   The commit of the branch tip the worktree holds.
   */
  const branchHead = await gitLine({
    cwd: worktree,
    args: [
      'rev-parse',
      'HEAD',
    ],
    environment,
  },);
  /**
   What merging the branch into the main checkout answered.
   */
  const merged = await run({
    program: 'git',
    args: [
      'merge',
      '--no-ff',
      '--no-edit',
      '--message',
      message,
      branchHead,
    ],
    cwd: mainCheckout,
    environment,
  },);
  if (merged.exitStatus !== 0) {
    /**
     Paths Git left unmerged in the main checkout.
     */
    const conflicts = await conflictedPaths({
      cwd: mainCheckout,
      environment,
    },);
    if (conflicts.length > 0) throw new Error(`merge into main conflict in ${conflicts.join(', ',)}; the merge is left in ${mainCheckout}`,);
    throw new Error(`merging into main failed: ${`${merged.stdout}${merged.stderr}`.trim()}`,);
  }
  /**
   The merge commit on `origin/main` that brought the branch head.
   */
  const landedCommit = await waitUntilOriginHolds({
    mainCheckout,
    branchHead,
    environment,
    deadlineSeconds,
  },);
  report(`landed ${landedCommit}`,);
  return landedCommit;
  //endregion
}
