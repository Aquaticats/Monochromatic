/**
 Runs the quick checks in a worktree, compares a red run line by line with `origin/main`, and then runs the caller's
 before-landing command.

 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  canonicalLinesOf,
  checkBlocksOf,
  textOfCheck,
  type CheckBlock,
} from './land-a-branch-check-output-lines.ts';
import {
  gitLine,
  mainCheckoutOf,
} from './land-a-branch-questions-to-git.ts';
import { run, } from './land-a-branch-running-a-program.ts';

//region The shapes

/**
 What one quick-checks run answered.
 */
export type QuickChecksOutcome = {
  readonly exitStatus: number;
  readonly output: string;
};

/**
 Runs the quick checks in a worktree; a unit test injects its stand-in here.
 */
export type QuickChecksRunner = (request: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly base?: string;
  readonly onlyChecks?: readonly string[];
  readonly scriptWorktree?: string;
}) => Promise<QuickChecksOutcome>;

/**
 The comparison's answer: the branch output lines that stand on `origin/main`, or why the landing cannot leave them
 to `origin/main`.
 */
export type MainComparison = {
  readonly accepted: boolean;
  readonly findings?: readonly string[];
  readonly reason?: string;
};

//endregion The shapes

//region Comparing with origin/main

/**
 The quick-checks program run in the worktree.
 */
const QUICK_CHECKS_SCRIPT = 'package/monorepo-task/core-exec/src/quick-checks-before-main.ts';

/**
 Log of the quick checks inside the landing's log folder.
 */
const QUICK_CHECKS_LOG = 'quick-checks.log';

/**
 Log of the before-landing command inside the landing's log folder.
 */
const BEFORE_LANDING_LOG = 'before-landing.log';

/**
 Runs the red checks on `origin/main` with the branch's changed files as input and compares the output line by line.

 @param worktree - the branch worktree

 @param quickChecks - the quick-checks runner

 @param environment - the environment the programs get

 @param output - what the branch's quick-checks run printed

 @returns whether every branch output line stands on `origin/main`, with those lines, or why it cannot tell

 @example
 ```ts
 await acceptRedFindingsOnMain({ worktree, quickChecks, environment, output });
 ```
 */
export async function acceptRedFindingsOnMain({
  worktree,
  quickChecks,
  environment,
  output,
}: {
  readonly worktree: string;
  readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv;
  readonly output: string;
},): Promise<MainComparison> {
  /**
   The checks the branch's run failed.
   */
  const redChecks = checkBlocksOf(output,)
    .filter(function isRed(block: CheckBlock,): boolean {
      return block.red;
    },);
  if (redChecks.length === 0) return { accepted: false, };
  /**
   The commit of `origin/main` the comparison worktree stands on.
   */
  const mainCommit = await gitLine({
    cwd: worktree,
    args: [
      'rev-parse',
      'origin/main',
    ],
    environment,
  },);
  /**
   The branch head, whose diff against `origin/main` names the branch's changed files.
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
   The main checkout of this repository.
   */
  const mainCheckout = await mainCheckoutOf({
    worktree,
    environment,
  },);
  /**
   The folder in the main checkout that holds its linked worktrees.
   */
  const worktreesFolder = join(
    mainCheckout,
    '.claude',
    'worktrees',
  );
  await mkdir(
    worktreesFolder,
    { recursive: true, },
  );
  /**
   The disposable worktree's path; it must not exist before `git worktree add`.
   */
  const comparisonWorktree = join(
    worktreesFolder,
    `origin-main-quick-checks-${randomUUID()}`,
  );
  /**
   Removes the comparison worktree when the comparison ends.
   */
  const cleanup: AsyncDisposable = {
    async [Symbol.asyncDispose]() {
      /**
       What removing the comparison worktree answered.
       */
      const removed = await run({
        program: 'git',
        args: [
          'worktree',
          'remove',
          '--force',
          comparisonWorktree,
        ],
        cwd: worktree,
        environment,
      },);
      if (removed.exitStatus !== 0) {
        await run({
          program: 'git',
          args: [
            'worktree',
            'prune',
          ],
          cwd: worktree,
          environment,
        },);
      }
    },
  };
  /**
   Holds the cleanup that removes the comparison worktree when this comparison ends.
   */
  await using _cleanup = cleanup;
  await gitLine({
    cwd: worktree,
    args: [
      'worktree',
      'add',
      '--detach',
      '--quiet',
      comparisonWorktree,
      mainCommit,
    ],
    environment,
  },);
  /**
   What the red checks answered on `origin/main`.
   */
  const mainOutcome = await quickChecks({
    worktree: comparisonWorktree,
    environment,
    base: branchHead,
    onlyChecks: redChecks.map(function nameOf(block: CheckBlock,): string {
      return block.name;
    },),
    scriptWorktree: worktree,
  },);
  /**
   The comparison run's check blocks by name.
   */
  const mainBlocks = new Map<string, CheckBlock>();
  for (const block of checkBlocksOf(mainOutcome.output,)) mainBlocks.set(
    block.name,
    block,
  );
  /**
   Each main check's comparable output lines by check name.
   */
  const mainLinesByName = new Map<string, ReadonlySet<string>>();
  await Promise.all([...mainBlocks.values(),].map(async function linesOfBlock(block: CheckBlock,): Promise<void> {
    /**
     The check's output text.
     */
    const text = await textOfCheck({
      worktree: comparisonWorktree,
      reasons: block.reasons,
    },);
    mainLinesByName.set(
      block.name,
      new Set(canonicalLinesOf({
        text,
        root: comparisonWorktree,
      },),),
    );
  },),);
  /**
   Each branch red check's comparable output lines.
   */
  const branchLines = await Promise.all(redChecks.map(async function linesOfRed(block: CheckBlock,): Promise<readonly string[]> {
    /**
     The check's output text.
     */
    const text = await textOfCheck({
      worktree,
      reasons: block.reasons,
    },);
    return canonicalLinesOf({
      text,
      root: worktree,
    },);
  },),);
  /**
   The branch lines shown as findings left to `origin/main`, without repeats.
   */
  const findings: string[] = [];
  /**
   The lines already added to {@link findings}.
   */
  const seen = new Set<string>();
  for (const [index, block,] of redChecks.entries()) {
    /**
     The same check's lines on `origin/main`.
     */
    const mainLines = mainLinesByName.get(block.name,);
    if (mainLines === undefined) {
      return {
        accepted: false,
        reason: `the check "${block.name}" did not run on origin/main`,
      };
    }
    /**
     This branch check's comparable output lines.
     */
    const lines = branchLines[index] ?? [];
    if (lines.length === 0) return { accepted: false, };
    for (const line of lines) {
      if (!mainLines.has(line,)) return { accepted: false, };
      /**
       The line without leading spaces, for recognising structural lines.
       */
      const head = line.trimStart();
      if (head.startsWith('$ ',)) continue;
      if (seen.has(line,)) continue;
      seen.add(line,);
      findings.push(line,);
    }
  }
  return {
    accepted: true,
    findings,
  };
}

//endregion Comparing with origin/main

//region Running the checks

/**
 Runs the quick checks before `main` in the worktree.

 @param worktree - absolute path of the worktree

 @param environment - the environment the program gets

 @param base - the commit to compare with instead of the merge base, when given

 @param onlyChecks - the only check names to run, when given

 @param scriptWorktree - the worktree holding the quick-checks program, when it is not the one the checks run in

 @returns the exit status and both output streams

 @example
 ```ts
 await runQuickChecksBeforeMain({ worktree: '/r', environment: process.env });
 ```
 */
export async function runQuickChecksBeforeMain({
  worktree,
  environment,
  base,
  onlyChecks,
  scriptWorktree,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly base?: string;
  readonly onlyChecks?: readonly string[];
  readonly scriptWorktree?: string;
},): Promise<QuickChecksOutcome> {
  /**
   The quick-checks program's path.
   */
  const script = resolve(
    scriptWorktree ?? worktree,
    QUICK_CHECKS_SCRIPT,
  );
  /**
   The arguments after the quick-checks program's name.
   */
  const args = [script,];
  if (base !== undefined) {
    args.push(
      '--base',
      base,
    );
  }
  for (const name of onlyChecks ?? []) {
    args.push(
      '--only',
      name,
    );
  }
  /**
   What the quick-checks program answered.
   */
  const answer = await run({
    program: 'node',
    args,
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

 @param report - receives each step's line

 @returns whether the quick checks were red only with findings that stand on `origin/main` too

 @throws Error naming the log when a check is red and not left to `origin/main`

 @example
 ```ts
 await runChecks({ worktree: '/r', quickChecks, environment, logFolder: '/r/.cache/logs', report: console.log });
 ```
 */
export async function runChecks({
  worktree,
  beforeLanding,
  quickChecks,
  environment,
  logFolder,
  report,
}: {
  readonly worktree: string;
  readonly beforeLanding?: string;
  readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv;
  readonly logFolder: string;
  readonly report: (line: string) => void;
},): Promise<boolean> {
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
  /**
   Whether the quick checks were red only with findings that stand on `origin/main` too.
   */
  let leftToMain = false;
  if (quick.exitStatus !== 0) {
    /**
     What comparing the red findings with `origin/main` answered.
     */
    const comparison = await acceptRedFindingsOnMain({
      worktree,
      quickChecks,
      environment,
      output: quick.output,
    },);
    if (!comparison.accepted) {
      /**
       Why the comparison could not leave them to `origin/main`, when it gave a reason.
       */
      const reason = comparison.reason === undefined ? '' : `; ${comparison.reason}`;
      throw new Error(`the quick checks are red; output is ${quickLog}${reason}`,);
    }
    for (const finding of comparison.findings ?? []) {
      /**
       The finding on one line.
       */
      const oneLine = finding.replaceAll(
        '\n',
        ' ',
      );
      report(`left to main, not from this branch: ${oneLine}`,);
    }
    leftToMain = true;
  }
  if (beforeLanding === undefined) return leftToMain;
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
  return leftToMain;
}

//endregion Running the checks
