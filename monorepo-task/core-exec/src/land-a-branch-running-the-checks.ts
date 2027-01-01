/**
 Runs the quick checks in a worktree, leaves to `origin/main` what a red run shares with it, and then runs the caller's
 before-landing command.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { checkBlocksOf, } from './land-a-branch-check-output-lines.ts';
import {
  acceptRedFindingsOnMain,
  type QuickChecksOutcome,
  type QuickChecksRunner,
} from './land-a-branch-red-findings-on-main.ts';
import {
  run,
  runReadingLines,
} from './land-a-branch-running-a-program.ts';

//region The programs and their logs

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

//endregion The programs and their logs


//region Running the checks

/**
 Runs the quick checks before `main` in the worktree.

 @param worktree - absolute path of the worktree

 @param environment - the environment the program gets

 @param base - the commit to compare with instead of the merge base, when given

 @param onlyChecks - the only check names to run, when given

 @param scriptWorktree - the worktree holding the quick-checks program, when it is not the one the checks run in

 @param onRed - receives each red check's report as it comes; true asks the program to stop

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
  onRed,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly base?: string;
  readonly onlyChecks?: readonly string[];
  readonly scriptWorktree?: string;
  readonly onRed?: (redOutput: string) => Promise<boolean>;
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
  if (onRed !== undefined) args.push('--print-red-early',);
  /**
   The lines of the red check block still being read.
   */
  const redBlock: string[] = [];
  /**
   Hands one complete red check block to the callback, when one is waiting.

   @returns whether the callback asked the program to stop
   */
  async function reportRedBlock(): Promise<boolean> {
    if ((onRed === undefined) || (redBlock.length === 0)) {
      redBlock.length = 0;
      return false;
    }
    /**
     The complete red check block as the report prints it.
     */
    const text = `${redBlock.join('\n',)}\n`;
    redBlock.length = 0;
    return await onRed(text,);
  }
  /**
   What the quick-checks program answered.
   */
  const answer = await runReadingLines({
    program: 'node',
    args,
    cwd: worktree,
    environment,
    onLine: async function readReportLine(line: string,): Promise<boolean> {
      if (line.startsWith('FAILED ',) || line.startsWith('cannot start ',)) {
        if (await reportRedBlock()) return true;
        redBlock.push(line,);
        return false;
      }
      if (redBlock.length === 0) return false;
      if (!line.startsWith('  ',)) return await reportRedBlock();
      redBlock.push(line,);
      if (line.startsWith('  whole output: ',)) return await reportRedBlock();
      return false;
    },
  },);
  await reportRedBlock();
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
   The red check names already compared with `origin/main`.
   */
  const comparedRedChecks = new Set<string>();
  /**
   The findings left to `origin/main`, without repeats.
   */
  const findings: string[] = [];
  /**
   The findings already kept.
   */
  const seenFindings = new Set<string>();
  /**
   What the comparison has decided so far.
   */
  const state = {
    leftToMain: false,
    stopped: false,
    reason: '',
  };
  /**
   Keeps the findings a comparison left to `origin/main`.

   @param lines - the findings the comparison answered
   */
  function recordFindings(lines: readonly string[],): void {
    state.leftToMain = true;
    for (const finding of lines) {
      if (seenFindings.has(finding,)) continue;
      seenFindings.add(finding,);
      findings.push(finding,);
    }
  }
  /**
   What the quick checks answered.
   */
  const quick = await quickChecks({
    worktree,
    environment,
    onRed: async function compareRedAsItComes(redOutput: string,): Promise<boolean> {
      /**
       The red check names in this red check's report.
       */
      const names = checkBlocksOf(redOutput,)
        .filter(function isRed(block,) {
          return block.red;
        },)
        .map(function nameOf(block,) {
          return block.name;
        },);
      /**
       What comparing this red check with `origin/main` answered.
       */
      const comparison = await acceptRedFindingsOnMain({
        worktree,
        quickChecks,
        environment,
        output: redOutput,
      },);
      if (!comparison.accepted) {
        state.stopped = true;
        state.reason = comparison.reason ?? '';
        return true;
      }
      for (const name of names) comparedRedChecks.add(name,);
      recordFindings(comparison.findings ?? [],);
      return false;
    },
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
   Names the red checks and their whole output logs in a refusal.

   @param reason - why the comparison refused, empty when it gave no reason

   @returns the refusal
   */
  function redFailureOf(reason: string,): Error {
    /**
     The refusal's message parts, naming the landing log and every red check's log.
     */
    const parts = [`the quick checks are red; output is ${quickLog}`];
    for (const block of checkBlocksOf(quick.output,)) {
      if (!block.red) continue;
      /**
       The report line naming the check's whole output log, when it printed one.
       */
      const whole = block.reasons
        .find(function isWholeOutput(line: string,): boolean {
          return line.startsWith('whole output: ',);
        },);
      parts.push(`; ${block.name}`,);
      if (whole === undefined) continue;
      /**
       The path of the check's whole output log, relative to the worktree.
       */
      const relative = whole
        .slice('whole output: '.length,)
        .trim();
      parts.push(`: its log is ${relative}`,);
    }
    if (reason !== '') parts.push(`; ${reason}`,);
    return new Error(parts.join('',),);
  }
  if (state.stopped) throw redFailureOf(state.reason,);
  if (quick.exitStatus !== 0) {
    /**
     The red check names the branch's run reported.
     */
    const redNames = checkBlocksOf(quick.output,)
      .filter(function isRed(block,) {
        return block.red;
      },)
      .map(function nameOf(block,) {
        return block.name;
      },);
    /**
     The red check names not yet compared with `origin/main`.
     */
    const unprocessed = redNames.filter(function notCompared(name: string,): boolean {
      return !comparedRedChecks.has(name,);
    },);
    if (unprocessed.length > 0) {
      /**
       What comparing these red findings with `origin/main` answered.
       */
      const comparison = await acceptRedFindingsOnMain({
        worktree,
        quickChecks,
        environment,
        output: quick.output,
        onlyChecks: unprocessed,
      },);
      if (!comparison.accepted) throw redFailureOf(comparison.reason ?? '',);
      recordFindings(comparison.findings ?? [],);
    }
    else if (redNames.length === 0) throw redFailureOf('',);
  }
  for (const finding of findings) {
    /**
     The finding on one line.
     */
    const oneLine = finding.replaceAll(
      '\n',
      ' ',
    );
    report(`left to main, not from this branch: ${oneLine}`,);
  }
  if (beforeLanding === undefined) return state.leftToMain;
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
  return state.leftToMain;
}

//endregion Running the checks
