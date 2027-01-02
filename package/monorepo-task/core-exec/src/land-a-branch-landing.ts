/**
 Lands a finished branch on main: checks the worktree, merges origin/main into the branch, runs the quick checks before
 main, takes the repository landing lock, fetches again and repeats the checks only when main moved a path in a unit the branch
 changes too, then merges into main
 and waits for origin/main to hold the branch head.

 @module
 */

import { mkdir, } from "node:fs/promises";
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
import type { QuickChecksRunner, } from './land-a-branch-red-findings-on-main.ts';
import { runChecks, } from './land-a-branch-running-the-checks.ts';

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
 Prefix of every path under the documentation folder.
 */
const DOC_PREFIX = 'doc/';

/**
 How many path segments a package folder holds: `package`, its category and its name.
 */
const PACKAGE_UNIT_SEGMENTS = 3;

/**
 The unit a path belongs to: its package folder under `package/`, its first folder elsewhere, or `root` for a file at
 the root.

 @param path - repository-relative path

 @returns the unit's name
 */
function unitOf(path: string,): string {
  if (path.startsWith('package/',)) {
    return path.split('/',)
      .slice(
      0,
      PACKAGE_UNIT_SEGMENTS,
      )
      .join('/',);
  }
  if (!path.includes('/',)) return 'root';
  return path.slice(
    0,
    path.indexOf('/',),
  );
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
    // `main` alone: with 657 branches at the origin, fetching them all took 17 and 26 seconds longer in two rounds on
    // 2027-01-01, and the second fetch does it while the next landing waits for the lock.
    args: [
      'fetch',
      'origin',
      'main',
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
  /**
   Whether the first quick-checks run was red only with findings that stand on `origin/main` too.
   */
  const leftToMain = await runChecks({
    worktree,
    ...beforeOption,
    quickChecks,
    environment,
    logFolder,
    report,
  },);
  report(leftToMain
    ? 'quick checks red only with findings from main'
    : beforeLanding === undefined ? 'quick checks passed' : 'quick checks and --before-landing passed',);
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
  //region 5. Fetch again and rerun the checks when main moved a unit the branch changes too
  /**
   What the second fetch answered.
   */
  const fetchedAgain = await run({
    program: 'git',
    // `main` alone: with 657 branches at the origin, fetching them all took 17 and 26 seconds longer in two rounds on
    // 2027-01-01, and the second fetch does it while the next landing waits for the lock.
    args: [
      'fetch',
      'origin',
      'main',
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
     Units `main` brought outside `doc/`.
     */
    const movedUnits = new Set(moved.split('\n',)
      .filter(function isCodePath(path: string,): boolean {
        return (path !== '') && (!path.startsWith(DOC_PREFIX,));
      },)
      .map(unitOf,),);
    await mergeOriginMain({
      worktree,
      branch,
      environment,
    },);
    /**
     Units the branch changes, read against the main just merged into it.
     */
    const branchUnits = new Set((await gitLine({
      cwd: worktree,
      args: [
        'diff',
        '--name-only',
        mainNow,
        'HEAD',
      ],
      environment,
    },)).split('\n',)
      .filter(function hasPath(path: string,): boolean { return path !== ''; },)
      .map(unitOf,),);
    // doc/decision/a-change-goes-to-main-without-a-whole-github-run-first.md: step 3 (the whole run of the push checks at
    // GitHub) is gone and the run a push to main starts is the whole test, so a unit this branch does not change is not
    // checked again.
    if ([...movedUnits,].some(function isChangedByBranch(unit: string,): boolean {
      return branchUnits.has(unit,);
    },)) {
      /**
       Whether the repeated quick-checks run was red only with findings that stand on `origin/main` too.
       */
      const leftAgain = await runChecks({
        worktree,
        ...beforeOption,
        quickChecks,
        environment,
        logFolder,
        report,
      },);
      report(leftAgain
        ? 'main moved with code; findings stand on origin/main too'
        : 'main moved with code; checks passed again',);
    }
    else if (movedUnits.size === 0) report('main moved with doc pages only; checks not run again',);
    else report('main moved in other packages; checks not run again',);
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
