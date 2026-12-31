/**
 Lands a finished branch on `main`: check the worktree, merge `origin/main` into the branch, run the quick checks before
 `main`, take the repository's landing lock, fetch again and repeat the checks when `main` moved code, then merge into
 `main` and wait for `origin/main` to hold the merge.

 Each step prints one line through the report callback; a refusal throws an error whose text the CLI prints after
 `not landed: `. The lock is a kernel `flock` held by a child that exits when its standard input closes, so it ends with
 the landing process even when that process is killed.

 @module
 */

/* oxlint-disable stylistic/argument-per-line -- landing command helper keeps short calls compact beside their names. */
/* oxlint-disable stylistic/array-element-per-line -- landing command helper keeps short word lists compact beside their names. */
/* oxlint-disable stylistic/chain-per-line -- landing command helper keeps short member chains compact beside their names. */
/* oxlint-disable stylistic/destructure-per-line -- landing command helper keeps short destructuring compact beside its name. */
/* oxlint-disable stylistic/import-per-line -- landing command helper keeps its small named imports compact. */
/* oxlint-disable stylistic/max-statements-per-line -- landing command helper keeps one short guard statement per line. */
/* oxlint-disable stylistic/no-mixed-operators -- landing command helper keeps simple arithmetic beside its result. */
/* oxlint-disable stylistic/object-property-per-line -- landing command helper keeps short argument objects compact beside their calls. */
/* oxlint-disable stylistic/type-property-per-line -- landing command helper keeps short request types compact beside their names. */

import { spawn, type ChildProcess, } from 'node:child_process';
import { once, } from 'node:events';
import { mkdir, writeFile, } from 'node:fs/promises';
import { join, resolve, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { setTimeout as wait, } from 'node:timers/promises';

//region The shapes

/**
 What one quick-checks run answered.
 */
export type QuickChecksOutcome = { readonly exitStatus: number; readonly output: string; };

/**
 Runs the quick checks in a worktree; a unit test injects its stand-in here.
 */
export type QuickChecksRunner = (request: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv }) => Promise<QuickChecksOutcome>;

/**
 What lands one branch.
 */
export type Landing = { readonly worktree: string; readonly message: string; readonly beforeLanding?: string; readonly quickChecks: QuickChecksRunner; readonly environment: NodeJS.ProcessEnv; readonly report: (line: string) => void; readonly deadlineSeconds?: number; };

/**
 What one program wrote and ended with.
 */
type ProgramAnswer = { readonly exitStatus: number; readonly output: string; };

/**
 What one attempt at the landing lock found.
 */
type LockAttempt = { readonly holder: ChildProcess; } | { readonly busy: true; };

//endregion The shapes

//region The words and numbers the landing uses

/**
 The quick-checks program run in the worktree.
 */
const QUICK_CHECKS_SCRIPT = 'package/monorepo-task/core-exec/src/quick-checks-before-main.ts';

/**
 The lock file inside the repository's common Git folder.
 */
const LOCK_FILE_NAME = 'land-a-branch-on-main.lock';

/**
 How long one landing waits for another landing's lock, as the landing script did.
 */
const LOCK_TIMEOUT_SECONDS = 3_600;

/**
 How long one attempt waits between looking for the landing lock.
 */
const LOCK_POLL_MILLISECONDS = 100;

/**
 How long a landing waits for `origin/main` to hold the merge, as the landing script did.
 */
const ORIGIN_WAIT_SECONDS = 300;

/**
 How long between one look for the merge on `origin/main` and the next.
 */
const ORIGIN_POLL_MILLISECONDS = 1_000;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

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
 Exit status of a program the shell cannot find, as `bash` reports it.
 */
const NOT_FOUND_STATUS = 127;

/**
 Exit status of `flock --nonblocking` when another process holds the lock.
 */
const LOCK_BUSY_STATUS = 1;

/**
 Source of the child that holds the landing lock: it prints one line once the lock is held and exits when its standard
 input closes, which the kernel does when the landing process ends or is killed.
 */
const LOCK_HOLDER_SOURCE = String.raw`process.stdin.resume(); process.stdin.on('end', function finish() { process.exit(0); }); process.stdout.write('locked\n');`;

//endregion The words and numbers the landing uses

//region Running programs and Git

/**
 Runs one program to its end, capturing both output streams.

 @param program - program name or path

 @param args - arguments after the program's name

 @param cwd - folder the program runs in

 @param environment - the environment the program gets

 @param shell - whether a shell runs the program name as a command line

 @returns the exit status and both output streams

 @example
 ```ts
 await run({ program: 'git', args: ['status'], cwd: '/r', environment: process.env });
 ```
 */
async function run({ program, args, cwd, environment, shell = false, }: {
  readonly program: string; readonly args: readonly string[]; readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv; readonly shell?: boolean;
},): Promise<ProgramAnswer> {
  /**
   The started process.
   */
  const child = spawn(program, [...args,], { cwd, env: environment, shell, stdio: ['ignore', 'pipe', 'pipe',], },);
  try {
    /**
     Both output streams and the exit.
     */
    const [stdout, stderr,] = await Promise.all([text(child.stdout,), text(child.stderr,), once(child, 'close',),],);
    return { exitStatus: child.exitCode ?? NOT_FOUND_STATUS, output: `${stdout}${stderr}`, };
  }
  catch (error) {
    return { exitStatus: NOT_FOUND_STATUS, output: `could not start ${program}: ${String(error,)}`, };
  }
}

/**
 Runs one Git command that must succeed and answers its trimmed standard output.

 @param cwd - folder Git runs in

 @param args - arguments after `git`

 @param environment - the environment Git gets

 @returns what Git wrote to standard output, trimmed

 @throws Error when Git ends nonzero

 @example
 ```ts
 await gitLine({ cwd: '/r', args: ['rev-parse', 'HEAD'], environment: process.env });
 ```
 */
async function gitLine({ cwd, args, environment, }: { readonly cwd: string; readonly args: readonly string[]; readonly environment: NodeJS.ProcessEnv; },): Promise<string> {
  /**
   What Git answered.
   */
  const answer = await run({ program: 'git', args, cwd, environment, },);
  if (answer.exitStatus !== 0) throw new Error(`git ${args.join(' ',)} failed: ${answer.output.trim()}`,);
  return answer.output.trim();
}

/**
 Lists the paths Git left unmerged in a folder.

 @param cwd - folder the merge ran in

 @param environment - the environment Git gets

 @returns the unmerged repository-relative paths

 @example
 ```ts
 await conflictedPaths({ cwd: '/r', environment: process.env });
 ```
 */
async function conflictedPaths({ cwd, environment, }: { readonly cwd: string; readonly environment: NodeJS.ProcessEnv; },): Promise<readonly string[]> {
  /**
   What Git answered.
   */
  const answer = await run({ program: 'git', args: ['diff', '--name-only', '--diff-filter=U',], cwd, environment, },);
  if (answer.exitStatus !== 0) return [];
  return answer.output.split('\n',).filter(function hasText(path: string,): boolean { return path !== ''; },);
}

/**
 Merges `origin/main` into the worktree's branch, refusing and naming the files when Git leaves a conflict.

 @param worktree - absolute path of the worktree

 @param branch - the checked-out branch's name

 @param environment - the environment Git gets

 @throws Error naming the conflicted files or the failure when the merge does not succeed

 @example
 ```ts
 await mergeOriginMain({ worktree: '/r', branch: 'feature', environment: process.env });
 ```
 */
async function mergeOriginMain({ worktree, branch, environment, }: { readonly worktree: string; readonly branch: string; readonly environment: NodeJS.ProcessEnv; },): Promise<void> {
  /**
   What Git answered.
   */
  const answer = await run({ program: 'git', args: ['merge', '--no-edit', '--message', `Merge main into ${branch}`, 'origin/main',], cwd: worktree, environment, },);
  if (answer.exitStatus === 0) return;
  /**
   Paths Git left unmerged.
   */
  const conflicts = await conflictedPaths({ cwd: worktree, environment, },);
  if (conflicts.length > 0) throw new Error(`merge conflict in ${conflicts.join(', ',)}; the merge is left in ${worktree}`,);
  throw new Error(`merging origin/main into ${branch} failed: ${answer.output.trim()}`,);
}

//endregion Running programs and Git

//region Running the checks and taking the lock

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
export async function runQuickChecksBeforeMain({ worktree, environment, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; },): Promise<QuickChecksOutcome> {
  return await run({ program: 'node', args: [QUICK_CHECKS_SCRIPT,], cwd: worktree, environment, },);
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
async function runChecks({ worktree, beforeLanding, quickChecks, environment, logFolder, }: {
  readonly worktree: string; readonly beforeLanding?: string; readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv; readonly logFolder: string;
},): Promise<void> {
  /**
   What the quick checks answered.
   */
  const quick = await quickChecks({ worktree, environment, },);
  /**
   Log holding the quick checks' output.
   */
  const quickLog = join(logFolder, QUICK_CHECKS_LOG,);
  await writeFile(quickLog, quick.output,);
  if (quick.exitStatus !== 0) throw new Error(`the quick checks are red; output is ${quickLog}`,);
  if (beforeLanding === undefined) return;
  /**
   What the before-landing command answered.
   */
  const before = await run({ program: beforeLanding, args: [], cwd: worktree, environment, shell: true, },);
  /**
   Log holding the before-landing command's output.
   */
  const beforeLog = join(logFolder, BEFORE_LANDING_LOG,);
  await writeFile(beforeLog, before.output,);
  if (before.exitStatus !== 0) throw new Error(`--before-landing failed; output is ${beforeLog}`,);
}

/**
 Tries to take the landing lock once without waiting.

 @param lockPath - the lock file's path

 @param environment - the environment the holder gets

 @returns the holding child, or the busy sign when another process holds the lock

 @throws Error when `flock` could not run

 @example
 ```ts
 await tryTakeLandingLock({ lockPath: '/r/.git/land.lock', environment: process.env });
 ```
 */
async function tryTakeLandingLock({ lockPath, environment, }: { readonly lockPath: string; readonly environment: NodeJS.ProcessEnv; },): Promise<LockAttempt> {
  /**
   The answer of this one attempt.
   */
  const answer = Promise.withResolvers<LockAttempt>();
  /**
   The lock holder child.
   */
  const holder = spawn('flock', ['--exclusive', '--nonblocking', '--conflict-exit-code', String(LOCK_BUSY_STATUS,), lockPath, process.execPath, '-e', LOCK_HOLDER_SOURCE,], { env: environment, stdio: ['pipe', 'pipe', 'pipe',], },);
  /**
   What the holder wrote on standard error.
   */
  const stderr: string[] = [];
  holder.stdout?.setEncoding('utf8',).on('data', function gotLocked() { answer.resolve({ holder, },); },);
  holder.stderr?.setEncoding('utf8',).on('data', function collectError(chunk: string,): void { stderr.push(chunk,); },);
  holder.once('error', function failedToStart(error: Error,) { answer.reject(new Error(`flock could not start: ${String(error,)}`,),); },);
  holder.once('close', function ended(status: number,) {
    if (status === LOCK_BUSY_STATUS) answer.resolve({ busy: true, },);
    else answer.reject(new Error(`flock ended with status ${String(status,)}: ${stderr.join('',)}`,),);
  },);
  return await answer.promise;
}

/**
 Takes the repository's landing lock, waiting until another landing releases it.

 The lock covers only the fetch and merge into `main` because two landings merging at the same moment would race on the
 main checkout's index; the kernel releases it with the child when this process ends or is killed.

 @param lockPath - the lock file's path

 @param environment - the environment the lock holder gets

 @returns the held lock, released by disposal

 @throws Error when another landing holds the lock for the whole timeout

 @example
 ```ts
 await using lock = await takeLandingLock({ lockPath: '/r/.git/land.lock', environment: process.env });
 ```
 */
async function takeLandingLock({ lockPath, environment, }: { readonly lockPath: string; readonly environment: NodeJS.ProcessEnv; },): Promise<AsyncDisposable> {
  /**
   The instant after which the wait for another landing ends.
   */
  const deadline = Date.now() + (LOCK_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND);
  while (Date.now() < deadline) {
    /**
     What this attempt found.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look follows the wait between two attempts.
    const attempt = await tryTakeLandingLock({ lockPath, environment, },);
    if ('holder' in attempt) {
      /**
       The child that holds the kernel lock.
       */
      const { holder, } = attempt;
      return {
        async [Symbol.asyncDispose](): Promise<void> {
          if (holder.exitCode !== null) return;
          holder.stdin?.end();
          await once(holder, 'close',);
        },
      };
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the wait between two lock attempts is what lets the other landing end.
    await wait(LOCK_POLL_MILLISECONDS,);
  }
  throw new Error(`another landing held the lock for ${String(LOCK_TIMEOUT_SECONDS,)} seconds`,);
}

//endregion Running the checks and taking the lock

//region Landing the branch

/**
 Waits, bounded, until `origin/main` holds the landed commit.

 @param mainCheckout - absolute path of the main checkout

 @param commit - the commit that must be on `origin/main`

 @param environment - the environment Git gets

 @param deadlineSeconds - how long the wait may last

 @throws Error when the deadline passes before `origin/main` holds the commit

 @example
 ```ts
 await waitUntilOriginHolds({ mainCheckout: '/r', commit, environment: process.env, deadlineSeconds: 300 });
 ```
 */
async function waitUntilOriginHolds({ mainCheckout, commit, environment, deadlineSeconds, }: {
  readonly mainCheckout: string; readonly commit: string;
  readonly environment: NodeJS.ProcessEnv; readonly deadlineSeconds: number;
},): Promise<void> {
  /**
   The instant after which the origin is given up on.
   */
  const deadline = Date.now() + (deadlineSeconds * MILLISECONDS_PER_SECOND);
  while (Date.now() <= deadline) {
    /**
     What fetching the origin answered.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each fetch follows the previous look and its wait.
    const fetched = await run({ program: 'git', args: ['fetch', '--quiet', 'origin', 'main',], cwd: mainCheckout, environment, },);
    if (fetched.exitStatus === 0) {
      /**
       Whether `origin/main` already contains the commit.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- each ancestry question follows the fetch before it.
      const contains = await run({ program: 'git', args: ['merge-base', '--is-ancestor', commit, 'origin/main',], cwd: mainCheckout, environment, },);
      if (contains.exitStatus === 0) return;
    }
    /**
     What is left of the deadline.
     */
    const remaining = deadline - Date.now();
    if (remaining <= 0) break;
    // oxlint-disable-next-line eslint/no-await-in-loop -- the wait between two fetches is the point of the loop.
    await wait(Math.min(ORIGIN_POLL_MILLISECONDS, remaining,),);
  }
  throw new Error(`origin/main did not hold ${commit} within ${String(deadlineSeconds,)} seconds`,);
}

/**
 Finds the main checkout of the repository a worktree belongs to.

 @param worktree - absolute path of the worktree

 @param environment - the environment Git gets

 @returns the first worktree Git lists, which is the main checkout

 @throws Error when Git lists no worktree

 @example
 ```ts
 await mainCheckoutOf({ worktree: '/r', environment: process.env });
 ```
 */
async function mainCheckoutOf({ worktree, environment, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; },): Promise<string> {
  /**
   Git's worktree listing.
   */
  const listing = await gitLine({ cwd: worktree, args: ['worktree', 'list', '--porcelain',], environment, },);
  /**
   The listing's first line.
   */
  const first = listing.split('\n',)[0] ?? '';
  if (!first.startsWith('worktree ',)) throw new Error('cannot find the main checkout of this repository',);
  return first.slice('worktree '.length,);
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
export async function landBranch({ worktree, message, beforeLanding, quickChecks, environment, report, deadlineSeconds = ORIGIN_WAIT_SECONDS, }: Landing,): Promise<string> {
  //region 1. The worktree is clean and on a branch other than main
  /**
   What `git status --porcelain` printed.
   */
  const status = await gitLine({ cwd: worktree, args: ['status', '--porcelain',], environment, },);
  if (status !== '') throw new Error(`the worktree is not clean: ${status.split('\n',).join(', ',)}`,);
  /**
   The checked-out branch's name.
   */
  const branch = await gitLine({ cwd: worktree, args: ['rev-parse', '--abbrev-ref', 'HEAD',], environment, },);
  if (branch === 'main') throw new Error('the worktree is on main, not on a branch to land',);
  if (branch === 'HEAD') throw new Error('the worktree has a detached HEAD, not a branch to land',);
  report(`worktree clean on ${branch}`,);
  //endregion
  //region 2. Fetch and merge origin/main into the branch
  /**
   What fetching the origin answered.
   */
  const fetched = await run({ program: 'git', args: ['fetch', 'origin',], cwd: worktree, environment, },);
  if (fetched.exitStatus !== 0) throw new Error(`fetching origin failed: ${fetched.output.trim()}`,);
  /**
   The commit of `origin/main` the checks will have seen.
   */
  const checkedMain = await gitLine({ cwd: worktree, args: ['rev-parse', 'origin/main',], environment, },);
  await mergeOriginMain({ worktree, branch, environment, },);
  report(`origin/main merged into ${branch}`,);
  //endregion
  //region 3. Run the quick checks and the caller's before-landing command
  /**
   Folder holding this landing's output logs.
   */
  const logFolder = join(worktree, LOG_FOLDER,);
  await mkdir(logFolder, { recursive: true, },);
  /**
   The before-landing option spread into the check run when one was given.
   */
  const beforeOption = beforeLanding === undefined ? {} : { beforeLanding, };
  await runChecks({ worktree, ...beforeOption, quickChecks, environment, logFolder, },);
  report(beforeLanding === undefined ? 'quick checks passed' : 'quick checks and --before-landing passed',);
  //endregion
  //region 4. Take the landing lock
  /**
   The repository's common Git folder.
   */
  const commonDirectory = await gitLine({ cwd: worktree, args: ['rev-parse', '--git-common-dir',], environment, },);
  /**
   The lock file's path in the common Git folder.
   */
  const lockPath = join(resolve(worktree, commonDirectory,), LOCK_FILE_NAME,);
  /**
   The held landing lock, released when this scope ends.
   */
  await using _lock = await takeLandingLock({ lockPath, environment, },);
  report('landing lock taken',);
  //endregion
  //region 5. Fetch again and rerun the checks when main moved code
  /**
   What the second fetch answered.
   */
  const fetchedAgain = await run({ program: 'git', args: ['fetch', 'origin',], cwd: worktree, environment, },);
  if (fetchedAgain.exitStatus !== 0) throw new Error(`fetching origin failed: ${fetchedAgain.output.trim()}`,);
  /**
   The commit of `origin/main` after the second fetch.
   */
  const mainNow = await gitLine({ cwd: worktree, args: ['rev-parse', 'origin/main',], environment, },);
  if (mainNow === checkedMain) report('main stood still',);
  else {
    /**
     Paths `main` brought since the checks.
     */
    const moved = await gitLine({ cwd: worktree, args: ['diff', '--name-only', checkedMain, mainNow,], environment, },);
    /**
     Whether `main` brought anything outside `doc/`.
     */
    const broughtCode = moved.split('\n',).some(function isCodePath(path: string,): boolean {
      return path !== '' && !path.startsWith(DOC_PREFIX,);
    },);
    await mergeOriginMain({ worktree, branch, environment, },);
    if (broughtCode) {
      await runChecks({ worktree, ...beforeOption, quickChecks, environment, logFolder, },);
      report('main moved with code; checks passed again',);
    }
    else report('main moved with doc pages only; checks not run again',);
  }
  //endregion
  //region 6. Merge into main and wait for origin/main
  /**
   Absolute path of the main checkout.
   */
  const mainCheckout = await mainCheckoutOf({ worktree, environment, },);
  /**
   The branch's checked-out branch name in the main checkout.
   */
  const mainBranch = await gitLine({ cwd: mainCheckout, args: ['rev-parse', '--abbrev-ref', 'HEAD',], environment, },);
  if (mainBranch !== 'main') throw new Error(`the main checkout is on ${mainBranch}, not main`,);
  /**
   The commit of the branch tip the worktree holds.
   */
  const branchHead = await gitLine({ cwd: worktree, args: ['rev-parse', 'HEAD',], environment, },);
  /**
   What merging the branch into the main checkout answered.
   */
  const merged = await run({ program: 'git', args: ['merge', '--no-ff', '--no-edit', '--message', message, branchHead,], cwd: mainCheckout, environment, },);
  if (merged.exitStatus !== 0) {
    /**
     Paths Git left unmerged in the main checkout.
     */
    const conflicts = await conflictedPaths({ cwd: mainCheckout, environment, },);
    if (conflicts.length > 0) throw new Error(`merge into main conflict in ${conflicts.join(', ',)}; the merge is left in ${mainCheckout}`,);
    throw new Error(`merging into main failed: ${merged.output.trim()}`,);
  }
  /**
   The merge commit that landed on main.
   */
  const landedCommit = await gitLine({ cwd: mainCheckout, args: ['rev-parse', 'HEAD',], environment, },);
  await waitUntilOriginHolds({ mainCheckout, commit: landedCommit, environment, deadlineSeconds, },);
  report(`landed ${landedCommit}`,);
  return landedCommit;
  //endregion
}

//endregion Landing the branch
