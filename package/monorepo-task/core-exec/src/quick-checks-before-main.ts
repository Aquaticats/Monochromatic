#!/usr/bin/env node

/**
 The quick checks a change needs before it goes to `main`, one command that chooses them by the files the change touches
 and prints every check's result beside the others.

 The base commit is the merge base of `origin/main` and `HEAD`, read from the checkout's own history; the command never
 fetches. `--base <commit>` compares with another commit instead, which the controls of this command use on a throwaway
 worktree. A changed-paths check takes its reads from the push-checks catalogue when that catalogue already has the
 check, and from the table otherwise; the table is `quick-checks-table.data.ts`.

 Usage:

 ```sh
 node package/monorepo-task/core-exec/src/quick-checks-before-main.ts
 node package/monorepo-task/core-exec/src/quick-checks-before-main.ts --base <commit>
 ```

 @module
 */

import {
  access,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  changedPathsOf,
  commitOf,
  fileTextOf,
  fileTextsOf,
  mergeBaseOf,
} from './ci-push-checks-git.ts';
import { manifestsOf, } from './ci-push-checks-manifest-reads.ts';
import { manifestGraphOf, } from './ci-push-checks-manifests.ts';
import type {
  ProgramRun,
  ProgramRunner,
} from './ci-push-checks-types.ts';
import { runQuickChecks, } from './quick-checks-run.ts';
import { rustToolchainVersionChangedOf, } from './quick-checks-selection.ts';
import { QUICK_CHECKS, } from './quick-checks-table.data.ts';
import type {
  ChangeView,
  QuickCheck,
  QuickCheckProgramResult,
  QuickCheckResult,
  RunProgram,
  RunProgramRequest,
} from './quick-checks-types.ts';
import {
  runProgram as runStepProgram,
} from './github-actions-step-support-program.ts';

//region Reading the checkout

/**
 The file whose presence marks the repository root.
 */
const ROOT_MARKER = 'pants.toml';

/**
 The revision the default base is the merge base with.
 */
const MAIN_REFERENCE = 'origin/main';

/**
 The lock file whose Rust version selects the toolchain check.
 */
const TOOL_LOCK_PATH = 'chromapm.lock.json';

/**
 The layout widths of a report line, so the names line up in the terminal.
 */
const LABEL_WIDTH = 12;
/**
 The layout width of a report line's seconds column.
 */
const SECONDS_WIDTH = 6;

/**
 Whether a path exists.

 @param path - the absolute path to ask about

 @returns whether the path exists

 @example
 ```ts
 await pathExists('/repo/pants.toml');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    // A path that does not exist answers falsely, which is the only failure this walk treats as absence.
    void String(error,);
    return false;
  }
}

/**
 The repository root at or above one folder.

 @param start - the absolute folder the walk starts at

 @returns the absolute repository root

 @throws {@link SelectionError} when no folder above holds the repository marker

 @example
 ```ts
 await repositoryRootOf('/repo/package');
 ```
 */
async function repositoryRootOf(start: string,): Promise<string> {
  /**
   The folder the walk has reached.
   */
  let current = resolve(start,);
  while (!(await pathExists(join(
    current,
    ROOT_MARKER,
  ),))) {
    /**
     The folder above this one.
     */
    const parent = dirname(current,);
    if (parent === current) {
      throw new SelectionError(`${start} is not inside a repository holding ${ROOT_MARKER}`,);
    }
    current = parent;
  }
  return current;
}

//endregion Reading the checkout

//region Reading the change

/**
 The base commit named on the command line.

 @param args - the arguments after the program's name

 @returns the commit the caller named, or nothing when it named none

 @throws {@link SelectionError} when an argument is unknown or `--base` has no value

 @example
 ```ts
 requestedBaseOf(['--base', 'origin/main']);
 ```
 */
function requestedBaseOf(args: readonly string[],): string | undefined {
  /**
   The commit the caller named, when it named one.
   */
  let requested: string | undefined;
  for (let index = 0; index < args.length; index += 1) {
    /**
     The argument at this position.
     */
    const argument = args[index] ?? '';
    if (argument === '--base') {
      /**
       The commit named after the flag.
       */
      const value = args[index + 1];
      if ((value === undefined) || value.startsWith('--',)) {
        throw new SelectionError('--base needs the commit to compare against',);
      }
      requested = value;
      index += 1;
      continue;
    }
    throw new SelectionError(`unknown argument: ${argument}`,);
  }
  return requested;
}

/**
 The commit the change is compared against: the caller's commit, or the merge base with `origin/main` without fetching.

 @param options - the caller's base, the Git runner and the head commit

 @returns the base commit's full identifier

 @throws {@link SelectionError} when the commit is unknown or `origin/main` shares no history with the head

 @example
 ```ts
 await baseCommitOf({ requested: undefined, runner, headCommit: head });
 ```
 */
async function baseCommitOf({
  requested,
  runner,
  headCommit,
}: {
  readonly requested: string | undefined;
  readonly runner: ProgramRunner;
  readonly headCommit: string;
},): Promise<string> {
  if (requested !== undefined) {
    /**
     The commit the caller named, resolved in this checkout.
     */
    const found = await commitOf({
      runner,
      revision: requested,
    },);
    if (!found.present) {
      throw new SelectionError(`--base names no commit this checkout holds: ${requested}`,);
    }
    return found.value;
  }
  /**
   The merge base of `origin/main` and the head, or nothing when they share no commit.
   */
  const base = await mergeBaseOf({
    runner,
    left: MAIN_REFERENCE,
    right: headCommit,
  },);
  if (!base.present) {
    throw new SelectionError(`this checkout shares no commit with ${MAIN_REFERENCE}, and the command does not fetch; pass --base <commit>`,);
  }
  return base.value;
}

/**
 Every program word the quick-checks table asks a changed file's text for, lowercased and once each.

 @param checks - the quick-checks table

 @returns the words to look for

 @example
 ```ts
 programWordsOf(QUICK_CHECKS);
 ```
 */
function programWordsOf(checks: readonly QuickCheck[],): ReadonlySet<string> {
  /**
   The words looked for in changed files' text, lowercased.
   */
  const words = new Set<string>();
  for (const check of checks) {
    if (check.calledBy.kind !== 'changed-files-name-a-program') continue;
    for (const word of check.calledBy.programs) {
      words.add(word.toLowerCase(),);
    }
  }
  return words;
}

/**
 The changed paths whose old or new text names one of the program words.

 @param options - the Git runner, the base and head commits, the changed paths and the words

 @returns the changed paths that name a program

 @example
 ```ts
 await pathsNamingProgramsOf({ runner, base, head, changedPaths, words });
 ```
 */
async function pathsNamingProgramsOf({
  runner,
  base,
  head,
  changedPaths,
  words,
}: {
  readonly runner: ProgramRunner;
  readonly base: string;
  readonly head: string;
  readonly changedPaths: readonly string[];
  readonly words: ReadonlySet<string>;
},): Promise<ReadonlySet<string>> {
  /**
   The paths that name a program word, in neither order.
   */
  const naming = new Set<string>();
  if ((words.size === 0) || (changedPaths.length === 0)) return naming;
  /**
   Each changed file's text at the head, or no entry for a file the head deleted.
   */
  const headTexts = await fileTextsOf({
    runner,
    commit: head,
    paths: changedPaths,
  },);
  /**
   Each changed file's text at the base, or no entry for a file the base did not hold.
   */
  const baseTexts = await fileTextsOf({
    runner,
    commit: base,
    paths: changedPaths,
  },);
  for (const path of changedPaths) {
    /**
     The file's old and new texts, whichever of them the commit holds.
     */
    const texts = [
      headTexts.get(path,),
      baseTexts.get(path,),
    ];
    for (const text of texts) {
      if (text === undefined) continue;
      /**
       The text lowercased, so a program name written in any case is found.
       */
      const lower = text.toLowerCase();
      if ([...words,].some(function isNamed(word: string,): boolean {
        return lower
          .includes(word,);
      },)) {
        naming.add(path,);
        break;
      }
    }
  }
  return naming;
}

//endregion Reading the change

//region Running programs and printing the report

/**
 Run one program of a check, capturing both output streams and reporting a program that cannot start as an answer.

 @param request - the program, its arguments, its folder and the environment it adds

 @returns what the program answered

 @example
 ```ts
 await runOneQuickProgram({ program: 'node', args: ['script.ts'], cwd: '/repo', env: {} });
 ```
 */
async function runOneQuickProgram(request: RunProgramRequest,): Promise<QuickCheckProgramResult> {
  /**
   What the program left, as the step support runner answered it.
   */
  const result = await runStepProgram({
    file: request.program,
    args: request.args,
    cwd: request.cwd,
    env: request.env,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  return {
    status: result.status,
    stdout: result.stdout,
    stderr: result.stderr,
    ...(result.startErrorCode === undefined ? {} : { startErrorCode: result.startErrorCode, }),
  };
}

/**
 The words a result line starts with.

 @param result - one check's result

 @returns the result word

 @example
 ```ts
 resultWordOf(result);
 ```
 */
function resultWordOf(result: QuickCheckResult,): string {
  if (result.status === 'passed') return 'passed';
  if (result.status === 'failed') return 'FAILED';
  if (result.status === 'cannot-start') return 'cannot start';
  return 'not needed';
}

/**
 Print one line per check with its result and seconds, and the lines that say why under each red one.

 @param results - one result per check in table order

 @example
 ```ts
 printResults(results);
 ```
 */
function printResults(results: readonly QuickCheckResult[],): void {
  for (const result of results) {
    /**
     The result word, padded so the names line up.
     */
    const label = resultWordOf(result,)
      .padEnd(
        LABEL_WIDTH,
      );
    /**
     The check's seconds, or a dash when it did not run.
     */
    const seconds = result.status === 'not-needed'
      ? '-'
      : `${result.seconds.toFixed(1,)}s`;
    console.log(`${label} ${seconds.padStart(
      SECONDS_WIDTH,
    )}  ${result.name}`,);
    for (const reason of result.reasons) {
      console.log(`  ${reason}`,);
    }
  }
}

//endregion Running programs and printing the report

//region The entry

/**
 Run the command over the checkout this process works in.

 @param args - the arguments after the program's name

 @example
 ```ts
 await main(process.argv.slice(2));
 ```
 */
async function main(args: readonly string[],): Promise<void> {
  /**
   The commit the caller named with `--base`, when it named one.
   */
  const requested = requestedBaseOf(args,);
  /**
   The repository root the checkout belongs to.
   */
  const root = await repositoryRootOf(process.cwd(),);
  if (resolve(process.cwd(),) !== root) process.chdir(root,);
  /**
   The Git program every read of the change goes through.
   */
  const runner: ProgramRunner = async function runGit(request,): Promise<ProgramRun> {
    /**
     What Git answered, with both streams captured.
     */
    const result = await runStepProgram({
      file: request.program,
      args: request.args,
      cwd: root,
      captureStdout: true,
      captureStderr: true,
      reportStartFailure: false,
      ...(request.input === undefined ? {} : { input: request.input, }),
    },);
    if (result.startErrorCode !== undefined) {
      throw new SelectionError(`${request.program} could not be started: ${result.startErrorCode}`,);
    }
    return {
      code: result.status,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  };
  /**
   The commit under test.
   */
  const head = await commitOf({
    runner,
    revision: 'HEAD',
  },);
  if (!head.present) throw new SelectionError('this checkout has no HEAD commit to check',);
  /**
   The commit the change is compared against.
   */
  const base = await baseCommitOf({
    requested,
    runner,
    headCommit: head.value,
  },);
  /**
   The changed paths between the base and the head.
   */
  const changedPaths = await changedPathsOf({
    runner,
    from: base,
    to: head.value,
  },);
  /**
   Every manifest the head holds, whose dependency graph closes the path coverage.
   */
  const manifests = await manifestsOf({
    commit: head.value,
    runner,
  },);
  /**
   The dependency graph of the head's manifests.
   */
  const graph = manifestGraphOf(manifests,);
  /**
   The changed paths whose old or new text names a program the table asks for.
   */
  const pathsNamingPrograms = await pathsNamingProgramsOf({
    runner,
    base,
    head: head.value,
    changedPaths,
    words: programWordsOf(QUICK_CHECKS,),
  },);
  /**
   The lock text at the base, or nothing when the base holds none.
   */
  const baseLock = await fileTextOf({
    runner,
    commit: base,
    path: TOOL_LOCK_PATH,
  },);
  /**
   The lock text at the head, or nothing when the head holds none.
   */
  const headLock = await fileTextOf({
    runner,
    commit: head.value,
    path: TOOL_LOCK_PATH,
  },);
  /**
   What the change touches and holds, as the selection reads it.
   */
  const change: ChangeView = {
    changedPaths: new Set(changedPaths,),
    pathsNamingPrograms,
    rustToolchainVersionChanged: changedPaths
      .includes(TOOL_LOCK_PATH,)
      && rustToolchainVersionChangedOf({
        baseLockText: baseLock.present ? baseLock.value : '',
        headLockText: headLock.present ? headLock.value : '',
      },),
    baseCommit: base,
    headCommit: head.value,
  };
  /**
   What runs one program for the checks.
   */
  const runProgram: RunProgram = runOneQuickProgram;
  console.log(`quick checks from ${base} to ${head.value}`,);
  /**
   Every check's result and whether any check was red.
   */
  const outcome = await runQuickChecks({
    checks: QUICK_CHECKS,
    change,
    graph,
    base,
    root,
    runProgram,
  },);
  printResults(outcome.results,);
  if (outcome.failed) process.exitCode = 1;
}

//endregion The entry

if (import.meta.main) {
  try {
    await main(process.argv.slice(2,),);
  }
  catch (error) {
    console.error(`quick checks: ${String(error,)}`,);
    process.exitCode = 1;
  }
}
