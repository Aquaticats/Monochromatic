/**
 The checks a landing runs after its merge: each task the settings name, the build a package needs before its check reads what it
 builds, and the root `check:files` task. Each check's output is kept in the state folder and its line names its status and how
 long it took, in the words the scratch script printed.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { expandedChecksOf, } from './expanded-checks-of-a-landing.ts';
import {
  type Report,
  secondsTextOf,
  timedLineOf,
  withoutTerminalColors,
} from './landing-report.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import {
  type PantsInvocation,
  pantsInvocationWavesOf,
} from './pants-invocations-of-a-landings-checks.ts';
import {
  outcomesOfARedPantsCall,
  wordsOfOneChecksPantsCall,
} from './which-checks-a-red-pants-call-failed.ts';
import { removeChecksWorktreesOfEndedLandings, } from './the-checks-worktrees-a-failed-removal-left.ts';
import { ensurePackageLinksOfChecksWorktree, } from './the-package-links-of-a-checks-worktree.ts';
import { makeChecksWorktreeOfTheMergedCommit, } from './the-worktree-of-the-merged-commit-checks-read.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 How long one check line keeps its task name in the log file's name.
 */
const LOG_NAME_CHARACTERS = 140;

/**
 What `FILE_ENFORCER_IDLE_SECONDS` is set to for every check: one second, low enough that the per-worktree server leaves about
 a second after the check's last client, so the worktree disposer can wait for its PID to end instead of finding it still
 holding the folder (`package/file-enforcer/cli/README.md`, "The server"). The root `//:check.files` target in `BUILD` names
 it in `extra_env_vars`, because Pants gives a task only the environment variables its target names.
 */
const FILE_ENFORCER_IDLE_SECONDS = '1';

/**
 The code the operating system gives a path that is not there.
 */

/**
 Says whether a character may stand in a log file's name.
 
 @param character - the character
 
 @returns whether it is a letter, a digit or an underscore
 */
function isLogNameCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_');
}

/**
 Turns a check's text into the safe stem of its log file.

 @param what - the check's text

 @returns the stem, cut to {@link LOG_NAME_CHARACTERS} characters

 @example
 ```ts
 const stem = logStemOf('pkg:test:unit',);
 ```
 */
function logStemOf(what: string,): string {
  /**
   The stem and whether the previous written character was a dash.
   */
  const built = what.split('',)
    .reduce(
    function next(
      state: {
        readonly stem: string;
        readonly afterDash: boolean;
      },
      character: string,
    ) {
      if (isLogNameCharacter(character,)) {
        return {
          stem: (state.stem
            .length
            < LOG_NAME_CHARACTERS) ? `${state.stem}${character}` : state.stem,
          afterDash: false,
        };
      }
      return {
        stem: ((!state.afterDash) && (state.stem
          .length
          < LOG_NAME_CHARACTERS)) ? `${state.stem}-` : state.stem,
        afterDash: true,
      };
    },
    {
      stem: '',
      afterDash: false,
    },
    );
  return built.stem;
}

/**
 Adds a command that never ran to what it printed, so its failure line names why.

 @param problem - why the command never reached an exit

 @returns the complaint as one line

 @example
 ```ts
 const line = accountedProblem('spawn pants ENOENT');
 ```
 */
function accountedProblem(problem: string,): string {
  return `\n${problem}\n`;
}

/**
 Runs one Pants invocation of a landing's checks and answers its line, whether it failed, and the checks it ran.

 @param invocation - the Pants invocation, its folders, its bound and how commands are run
 
 @param checkoutFolder - one of the fields the request names.
 
 @param stateFolder - one of the fields the request names.
 
 @param timeoutMilliseconds - one of the fields the request names.
 
 @param run - one of the fields the request names.

 @returns the lines the invocation prints, the checks that failed, its order and the checks it ran

 @example
 ```ts
 const ended = await runPantsInvocation({ invocation, checkoutFolder: '/repo', stateFolder: '/state', timeoutMilliseconds: 60_000, run, });
 ```
 */
async function runPantsInvocation({
  invocation,
  checkoutFolder,
  stateFolder,
  timeoutMilliseconds,
  run,
}: {
  readonly invocation: PantsInvocation;
  readonly checkoutFolder: string;
  readonly stateFolder: string;
  readonly timeoutMilliseconds: number;
  readonly run: RunCommand;
},): Promise<{
  readonly lines: readonly string[];
  readonly failed: readonly string[];
  readonly order: number;
  readonly checks: readonly string[];
}> {
  /**
   The check texts this invocation runs.
   */
  const checks = invocation.checks
    .map(function whatOf(check,) {
      return check.what;
    },);
  /**
   The check names as the line prints them.
   */
  const named = checks.join(', ',);
  /**
   When the invocation started.
   */
  const started = Date.now();
  /**
   What the command answered.
   */
  const answered: CommandOutput = await run({
    command: 'pants',
    words: invocation.words,
    folder: checkoutFolder,
    environment: {
      NODE_OPTIONS: '',
      FILE_ENFORCER_IDLE_SECONDS,
    },
    timeoutMilliseconds,
  },);
  /**
   The span the invocation took.
   */
  const elapsed = Date.now() - started;
  /**
   What the command printed, without terminal colour codes.
   */
  const output = withoutTerminalColors(`${answered.stdout}${answered.stderr}${(answered.problem === undefined) ? '' : accountedProblem(answered.problem,)}`,);
  await Promise.all(checks.map(async function writeOneLog(what,) {
    await writeFile(
      join(
        stateFolder,
        `land-${logStemOf(what,)}.log`,
      ),
      output,
      { encoding: 'utf8', },
    );
  },),);
  if (answered.status === 0) {
    return {
      lines: [timedLineOf({ line: `${named} exit 0 after ${secondsTextOf(elapsed,)} s`, },),],
      failed: [],
      order: invocation.checks[0]
        ?.order
        ?? 0,
      checks,
    };
  }
  /**
   Which check of the failed call failed and which passed, each check run alone when the wave's output cannot tell them apart.
   */
  const read = await outcomesOfARedPantsCall({
    invocation,
    output,
    runOne: async function runOneCheck(check,) {
      /**
       The words of this check's own Pants call.
       */
      const words = wordsOfOneChecksPantsCall({
        invocation,
        check,
      },);
      /**
       What this check's own Pants call answered.
       */
      const answeredAlone = await run({
        command: 'pants',
        words,
        folder: checkoutFolder,
        environment: {
          NODE_OPTIONS: '',
          FILE_ENFORCER_IDLE_SECONDS,
        },
        timeoutMilliseconds,
      },);
      /**
       What the check's own call printed, without terminal colour codes.
       */
      const aloneOutput = withoutTerminalColors(`${answeredAlone.stdout}${answeredAlone.stderr}${(answeredAlone.problem === undefined) ? '' : accountedProblem(answeredAlone.problem,)}`,);
      await writeFile(
        join(
          stateFolder,
          `land-${logStemOf(check.what,)}.log`,
        ),
        aloneOutput,
        { encoding: 'utf8', },
      );
      return {
        ...answeredAlone,
        stdout: withoutTerminalColors(answeredAlone.stdout,),
        stderr: withoutTerminalColors(answeredAlone.stderr,),
        ...((answeredAlone.problem === undefined) ? {} : { problem: withoutTerminalColors(answeredAlone.problem,), }),
      };
    },
  },);
  /**
   The lines this failed call prints: its own line, the notice when each check was run again, and each check's outcome.
   */
  const lines: string[] = [
    timedLineOf({ line: `${named} exit ${String(answered.status,)} after ${secondsTextOf(elapsed,)} s`, },),
  ];
  if (read.reranIndividually) {
    /**
     The targets Pants' own failure sentences named in the wave output.
     */
    const namedFailures = [...read.namedFailures].join(', ',);
    lines.push(timedLineOf({
      line: `Pants output could not tell the checks of that call apart${(namedFailures === '') ? '' : ` (it named ${namedFailures} failed)`}, so each check was run again on its own`,
    },),);
  }
  for (const outcome of read.outcomes) {
    /**
     This check's own line: its name and whether it passed, and the bounded failing lines when it failed.
     */
    const detail = (outcome.detailLines
      .length
      === 0)
      ? ''
      : ` ${JSON.stringify(outcome.detailLines,)}`;
    lines.push(timedLineOf({ line: `${outcome.what} ${outcome.passed ? 'passed' : 'FAILED'}${detail}`, },),);
  }
  /**
   The checks that failed when each was run alone.
   */
  const failedAlone = read.outcomes
    .filter(function failed(outcome,) {
      return !outcome.passed;
    },)
    .map(function whatOf(outcome,) {
      return outcome.what;
    },);
  return {
    lines,
    failed: (failedAlone.length > 0)
      ? failedAlone
      : [`${named} (the Pants call exited ${String(answered.status,)} and no check failed when run again on its own)`],
    order: invocation.checks[0]
      ?.order
      ?? 0,
    checks,
  };
}

/**
 Runs every check of a landing in a fresh worktree of the merged commit, reporting each line, and answers the failing checks.

 @param checks - the checks, folders, bound, command runner and report
 
 @param checkoutFolder - one of the fields the request names.
 
 @param commit - one of the fields the request names.
 
 @param stateFolder - one of the fields the request names.
 
 @param timeoutMilliseconds - one of the fields the request names.
 
 @param git - one of the fields the request names.
 
 @param run - one of the fields the request names.
 
 @param report - one of the fields the request names.

 @param removal - the holder the caller reads after this returns to learn whether the worktree was left behind

 @returns the failing checks, empty when every check passed

 @example
 ```ts
 const red = await runChecksOfALanding({ checks: [], checkoutFolder: '/repo', commit: 'abc123', stateFolder: '/state', timeoutMilliseconds: 60_000, git, run, report, removal: {} });
 ```
 */
export async function runChecksOfALanding({
  checks,
  checkoutFolder,
  commit,
  stateFolder,
  timeoutMilliseconds,
  git,
  run,
  report,
  removal,
}: {
  readonly checks: readonly string[];
  readonly checkoutFolder: string;
  readonly commit: string;
  readonly stateFolder: string;
  readonly timeoutMilliseconds: number;
  readonly git: GitRunner;
  readonly run: RunCommand;
  readonly report: Report;
  readonly removal: { leftBehind?: string };
},): Promise<readonly string[]> {
  try {
    await removeChecksWorktreesOfEndedLandings({
      checkoutFolder,
      git,
      report,
    },);
  }
  catch (error) {
    report(`${timedLineOf({ line: `earlier checks worktrees could not be removed: ${caughtValueText(error,)}`, },)}\n`,);
  }
  /**
   The fresh worktree of the merged commit the checks run in, removed when this function returns or throws.
   */
  await using worktree = await makeChecksWorktreeOfTheMergedCommit({
    git,
    checkoutFolder,
    commit,
    report,
    removal,
  },);
  await ensurePackageLinksOfChecksWorktree({
    worktree: worktree.folder,
    addedOutput: worktree.addedOutput,
    checkoutFolder,
    git,
    run,
    timeoutMilliseconds,
  },);
  /**
   The checks that were run, in order.
   */
  const expanded = await expandedChecksOf({
    checks,
    checkoutFolder: worktree.folder,
  },);
  /**
   The Pants invocation waves: a build wave first when a build must precede its check, then the independent checks.
   */
  const waves = await pantsInvocationWavesOf({
    checks: expanded,
    checkoutFolder: worktree.folder,
  },);
  /**
   The checks that failed.
   */
  const red: string[] = [];
  await mkdir(
    stateFolder,
    { recursive: true, },
  );
  /* oxlint-disable eslint/no-await-in-loop -- a build wave finishes before the checks that read it, while the invocations
     inside one wave run beside each other through Promise.all. See doc/lint/sequential-awaits.md. */
  for (const wave of waves) {
    /**
     What every invocation of this wave answered, each beside the others.
     */
    const ran = await Promise.all(wave.map(async function runOne(invocation,) {
      return await runPantsInvocation({
        invocation,
        checkoutFolder: worktree.folder,
        stateFolder,
        timeoutMilliseconds,
        run,
      },);
    },),);
    ran.sort(function inCheckOrder(
      left,
      right,
    ) {
      return left.order - right.order;
    },);
    for (const ended of ran) {
      for (const line of ended.lines) {
        report(`${line}\n`,);
      }
      red.push(...ended.failed,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return red;
}
