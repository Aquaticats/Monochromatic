/**
 The branch steps one wrapper branch check runs after the worktree is found: refuse uncommitted changes, merge main when
 asked, read the full commit, push it to origin when GitHub does not hold it, and wait for GitHub to answer.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { RentedMachineError, } from './native-rented-machine-error.ts';
import { timeTextOf, } from './native-rented-branch-lines.ts';
import {
  type BranchEnvironment,
  gitOf,
} from './native-rented-branch-worktree.ts';

/**
 How long the check waits for the pushed branch to appear on GitHub, in milliseconds.
 */
export const PUBLISH_DEADLINE_MS: number = 300_000;

/**
 How long the check sleeps between two looks at GitHub for the pushed branch, in milliseconds.
 */
export const PUBLISH_INTERVAL_MS: number = 3_000;

/**
 How many characters of a failed command's output one line keeps.
 */
const COMMAND_TAIL_WIDTH = 200;

/**
 How many characters of the changed worktree's status the refusal shows.
 */
const WORKTREE_CHANGES_WIDTH = 300;

/**
 How many characters of a commit hash identify one commit.
 */
const COMMIT_HASH_WIDTH = 40;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The changed paths one worktree's status lists, with Pants's ignored work folder left out.

 @param worktree - the worktree whose status is read

 @param environment - the environment git runs with

 @returns the changed paths' status text, trimmed, empty when the worktree is clean

 @throws RentedMachineError when git cannot read the status

 @example
 ```ts
 const changes = await worktreeChangesOf({ worktree: '/work', environment: process.env, });
 ```
 */
export async function worktreeChangesOf({
  worktree,
  environment,
}: {
  readonly worktree: string;
  readonly environment: BranchEnvironment;
},): Promise<string> {
  /**
   What `git status --short` printed.
   */
  const answer = await gitOf({
    root: worktree,
    args: [
      '--no-optional-locks',
      'status',
      '--short',
    ],
    environment,
  },);
  if (answer.status !== 0) {
    /**
     The last part of the failed command's output.
     */
    const tail = (answer.stderr || answer.stdout).trim()
      .slice(-COMMAND_TAIL_WIDTH,);
    throw new RentedMachineError(`git status --short failed in '${worktree}': ${tail}`,);
  }
  /**
   The lines of the status output.
   */
  const lines = answer.stdout
    .trim()
    .split('\n',);
  return lines
    .filter(function isNotPantsWorkFolder(line: string,): boolean {
      return line.trim() !== '?? .pants.d/';
    },)
    .join('\n',)
    .trim();
}

/**
 Refuse a worktree that holds changes nobody committed.

 @param worktree - the worktree to check

 @param environment - the environment git runs with

 @throws RentedMachineError when the worktree holds any change

 @example
 ```ts
 await assertWorktreeClean({ worktree: '/work', environment: process.env, });
 ```
 */
export async function assertWorktreeClean({
  worktree,
  environment,
}: {
  readonly worktree: string;
  readonly environment: BranchEnvironment;
},): Promise<void> {
  /**
   The changed paths the status lists.
   */
  const changes = await worktreeChangesOf({
    worktree,
    environment,
  },);
  if (changes.length > 0)
    throw new RentedMachineError(`the worktree holds changes nobody committed: ${changes.slice(
      0,
      WORKTREE_CHANGES_WIDTH,
    )}`,);
}

/**
 Merge main into the branch when the settings ask for it, and refuse a merge left in conflict.

 @param worktree - the branch's worktree

 @param mergeMain - whether the settings ask for main to be merged in

 @param environment - the environment git runs with

 @param print - where the merge line goes

 @param now - the clock the line is stamped with

 @throws RentedMachineError when the merge stopped with conflicts

 @example
 ```ts
 await mergeMainIntoBranchIfAsked({ worktree: '/work', mergeMain: true, environment: process.env, print: console.log, now: Date.now, });
 ```
 */
export async function mergeMainIntoBranchIfAsked({
  worktree,
  mergeMain,
  environment,
  print,
  now,
}: {
  readonly worktree: string;
  readonly mergeMain: boolean;
  readonly environment: BranchEnvironment;
  readonly print: (line: string,) => void;
  readonly now: () => number;
},): Promise<void> {
  if (!mergeMain)
    return;
  /**
   What `git merge --no-edit main` answered.
   */
  const merged = await gitOf({
    root: worktree,
    args: [
      'merge',
      '--no-edit',
      'main',
    ],
    environment,
  },);
  /**
   The last part of the output, shown only when the merge failed.
   */
  const tail = merged.status === 0
    ? ''
    : `${merged.stdout}${merged.stderr}`.trim()
      .slice(-COMMAND_TAIL_WIDTH,);
  print(`${timeTextOf({ date: new Date(now(),), },)} main into the branch: exit ${String(merged.status,)} ${tail}`,);
  if (merged.status !== 0) {
    /**
     What `git diff --name-only --diff-filter=U` printed.
     */
    const conflicts = await gitOf({
      root: worktree,
      args: [
        'diff',
        '--name-only',
        '--diff-filter=U',
      ],
      environment,
    },);
    throw new RentedMachineError(`to settle by hand: ${conflicts.stdout}`,);
  }
}

/**
 The full commit the worktree stands at.

 @param worktree - the branch's worktree

 @param environment - the environment git runs with

 @returns the full commit hash

 @throws RentedMachineError when git cannot name the commit

 @example
 ```ts
 const head = await headCommitOfWorktree({ worktree: '/work', environment: process.env, });
 ```
 */
export async function headCommitOfWorktree({
  worktree,
  environment,
}: {
  readonly worktree: string;
  readonly environment: BranchEnvironment;
},): Promise<string> {
  /**
   What `git rev-parse HEAD` printed.
   */
  const answer = await gitOf({
    root: worktree,
    args: [
      'rev-parse',
      'HEAD',
    ],
    environment,
  },);
  if (answer.status !== 0) {
    /**
     The last part of the failed command's output.
     */
    const tail = (answer.stderr || answer.stdout).trim()
      .slice(-COMMAND_TAIL_WIDTH,);
    throw new RentedMachineError(`git rev-parse HEAD failed in '${worktree}': ${tail}`,);
  }
  return answer.stdout
    .trim();
}

/**
 Wait until the remote's branch carries one full commit, with the scratch script's own bound and interval.

 @param head - the full commit the branch must reach

 @param readRemote - how the remote's branch head is read, its first forty characters

 @param sleep - how the wait sleeps between looks

 @param now - the clock the wait is bound by

 @throws RentedMachineError when the branch has not reached the remote inside the bound

 @example
 ```ts
 await waitForPublishedOf({ head: 'abc', readRemote: async () => 'abc', sleep: async () => {}, now: Date.now, });
 ```
 */
export async function waitForPublishedOf({
  head,
  readRemote,
  sleep,
  now,
}: {
  readonly head: string;
  readonly readRemote: () => Promise<string>;
  readonly sleep: (milliseconds: number,) => Promise<void>;
  readonly now: () => number;
},): Promise<void> {
  /**
   The moment the wait gives up.
   */
  const end = now() + PUBLISH_DEADLINE_MS;
  // oxlint-disable-next-line eslint/no-await-in-loop -- the wait reads the remote and sleeps between looks, one look after another, bounded by the deadline
  while ((await readRemote()) !== head) {
    if (now() > end)
      throw new RentedMachineError('the branch has not reached GitHub',);
    // oxlint-disable-next-line eslint/no-await-in-loop -- the wait sleeps between two looks at the remote inside its deadline
    await sleep(PUBLISH_INTERVAL_MS,);
  }
}

/**
 Push the branch to origin when origin does not already carry its head, and wait until GitHub answers with it.

 @param worktree - the branch's worktree

 @param branch - the branch's full name

 @param head - the full commit the branch carries

 @param environment - the environment git runs with

 @param print - where the push and publication lines go

 @param now - the clock the lines and the wait are stamped with

 @param sleep - how the wait sleeps between looks

 @example
 ```ts
 await publishBranchToOrigin({ worktree: '/work', branch: 'fix/topic', head: 'abc', environment: process.env, print: console.log, now: Date.now, sleep: async () => {}, });
 ```
 */
export async function publishBranchToOrigin({
  worktree,
  branch,
  head,
  environment,
  print,
  now,
  sleep,
}: {
  readonly worktree: string;
  readonly branch: string;
  readonly head: string;
  readonly environment: BranchEnvironment;
  readonly print: (line: string,) => void;
  readonly now: () => number;
  readonly sleep: (milliseconds: number,) => Promise<void>;
},): Promise<void> {
  /**
   Ask origin which commit its branch carries, as the first forty characters of its answer.

   @returns the commit hash word origin printed, or empty text when it named none
   */
  async function remoteHeadOf(): Promise<string> {
    /**
     What `git ls-remote origin refs/heads/<branch>` printed.
     */
    const listed = await gitOf({
      root: worktree,
      args: [
        'ls-remote',
        'origin',
        `refs/heads/${branch}`,
      ],
      environment,
    },);
    return listed.stdout
      .slice(
      0,
      COMMIT_HASH_WIDTH,
      );
  }
  if ((await remoteHeadOf()) !== head) {
    /**
     What `git push origin refs/heads/<branch>:refs/heads/<branch>` answered.
     */
    const pushed = await gitOf({
      root: worktree,
      args: [
        'push',
        'origin',
        `refs/heads/${branch}:refs/heads/${branch}`,
      ],
      environment,
    },);
    /**
     The last part of the push's output, shown only when the push failed.
     */
    const tail = pushed.status === 0
      ? ''
      : `${pushed.stdout}${pushed.stderr}`.trim()
        .slice(-COMMAND_TAIL_WIDTH,);
    print(`${timeTextOf({ date: new Date(now(),), },)} pushed the branch: exit ${String(pushed.status,)} ${tail}`,);
  }
  await waitForPublishedOf({
    head,
    readRemote: remoteHeadOf,
    sleep,
    now,
  },);
  print(`${timeTextOf({ date: new Date(now(),), },)} the branch is on GitHub`,);
}
