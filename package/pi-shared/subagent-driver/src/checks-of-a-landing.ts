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
import { removeChecksWorktreesOfEndedLandings, } from './the-checks-worktrees-a-failed-removal-left.ts';
import { ensurePackageLinksOfChecksWorktree, } from './the-package-links-of-a-checks-worktree.ts';
import { pantsGoalOfLandingCheck, } from './the-pants-goal-of-a-landing-check.ts';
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
 How many details of a failed check the line carries.
 */
const FAILURE_DETAIL_LINES = 5;

/**
 How long one detail line may be.
 */
const FAILURE_DETAIL_CHARACTERS = 230;

/**
 The code the operating system gives a path that is not there.
 */
/**
 The character code of `0`.
 */
const DIGIT_ZERO_CODE = 0x30;

/**
 The character code of `9`.
 */
const DIGIT_NINE_CODE = 0x39;

/**
 One check to run, with its task name and any argument words after ` -- `.
 */
export type CheckRequest = {
  /**
   The task as the settings wrote it, which names the check in its line.
   */
  readonly what: string;

  /**
   The task name, with `//package/` when it names a package task.
   */
  readonly task: string;

  /**
   The argument words after ` -- `, if any.
   */
  readonly words: readonly string[];
};

/**
 Splits text at whitespace into argument words.

 @param text - the text to split

 @returns the nonempty words

 @example
 ```ts
 const words = wordsOfText('a  b\nc',);
 ```
 */
function wordsOfText(text: string,): readonly string[] {
  /**
   The text with every kind of space turned into a plain space.
   */
  const normalized = text.split('\t',)
    .join(' ',)
    .split('\n',)
    .join(' ',)
    .split('\r',)
    .join(' ',);
  return normalized.split(' ',)
    .filter(function nonempty(word,) {
      return word !== '';
    },);
}

/**
 Splits a check's text into its task and the argument words after ` -- `.

 @param what - the settings' check text

 @returns the task name as the command runs it, and its extra words

 @example
 ```ts
 const request = checkRequestOf('//:lint -- package/a/README.md',);
 ```
 */
export function checkRequestOf(what: string,): CheckRequest {
  /**
   Where the task ends and its argument words begin.
   */
  const separator = what.indexOf(' -- ',);
  /**
   The task part, without trailing space.
   */
  const taskPart = ((separator === (-1)) ? what : what.slice(
    0,
    separator,
  )).trim();
  /**
   The argument words after the separator, if any.
   */
  const argumentText = (separator === (-1)) ? '' : what.slice(separator + ' -- '.length,)
    .trim();
  return {
    what,
    task: taskPart.startsWith('//',) ? taskPart : `//package/${taskPart}`,
    words: (argumentText === '') ? [] : wordsOfText(argumentText,),
  };
}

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
 Says whether a character code is a digit.
 
 @param code - the character code
 
 @returns whether it is `0` through `9`
 */
function isDigitCode(code: number,): boolean {
  return (code >= DIGIT_ZERO_CODE) && (code <= DIGIT_NINE_CODE);
}

/**
 Says whether a line names a failed check's detail, as the scratch script selected them.

 @param line - one line of a check's output

 @returns whether the line is quoted in the check's own line

 @example
 ```ts
 const detail = namesAFailureDetail('Found 0 warnings and 0 errors.',);
 ```
 */
function namesAFailureDetail(line: string,): boolean {
  if (line.startsWith('error',) || line.includes('Error:')
    || line.includes('[FAIL]')
    || line.includes(' FAIL ')) {
    return true;
  }
  /**
   Where `Found ` appears in the line.
   */
  const found = line.indexOf('Found ',);
  if (found === (-1)) {
    return false;
  }
  for (let index = found + 'Found '.length; index < line.length; index += 1) {
    if (!isDigitCode((line.codePointAt(index,) ?? (-1)),)) {
      break;
    }
    if (line.startsWith(
      ' w',
      index,
    )) {
      return true;
    }
  }
  return false;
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
 The Pants address of a check's package task, with each colon after the first written as a dot.

 @param task - the task name, such as `//package/monorepo-task/core-exec:test:unit`

 @returns the target address, such as `//package/monorepo-task/core-exec:test.unit`

 @example
 ```ts
 const address = pantsTargetAddressOf('//package/monorepo-task/core-exec:test:unit');
 ```
 */
function pantsTargetAddressOf(task: string,): string {
  /**
   Where the package path ends and the target name begins.
   */
  const colonAt = task.indexOf(
    ':',
    '//'.length,
  );
  if (colonAt === (-1)) {
    return task;
  }
  /**
   The target name with every colon replaced by a dot.
   */
  const targetName = task.slice(colonAt + 1,)
    .split(':',)
    .join('.',);
  return `${task.slice(
    0,
    colonAt,
  )}:${targetName}`;
}

/**
 Runs one check and answers its line and whether it failed.

 @param what - the check, its folders, its bound and how commands are run
 
 @param request - one of the fields the request names.
 
 @param checkoutFolder - one of the fields the request names.
 
 @param stateFolder - one of the fields the request names.
 
 @param timeoutMilliseconds - one of the fields the request names.
 
 @param run - one of the fields the request names.

 @returns the check's line and whether it failed

 @example
 ```ts
 const ended = await runOneCheck({ request, checkoutFolder: '/repo', stateFolder: '/state', timeoutMilliseconds: 60_000, run, });
 ```
 */
async function runOneCheck({
  what,
  request,
  checkoutFolder,
  stateFolder,
  timeoutMilliseconds,
  run,
}: {
  readonly what: string;
  readonly request: CheckRequest;
  readonly checkoutFolder: string;
  readonly stateFolder: string;
  readonly timeoutMilliseconds: number;
  readonly run: RunCommand;
},): Promise<{
  readonly line: string;
  readonly failed: boolean;
}> {
  /**
   The words after the task: `--` and the check's own words when it named any.
   */
  const extra = (request.words
    .length
    === 0) ? [] : [
      '--',
      ...request.words,
    ];
  /**
   The Pants target address of the check.
   */
  const target = pantsTargetAddressOf(request.task,);
  /**
   The Pants goal that runs the committed target's kind.
   */
  const goal = await pantsGoalOfLandingCheck({
    checkoutFolder,
    address: target,
  },);
  /**
   When the check started.
   */
  const started = Date.now();
  /**
   What the command answered.
   */
  const answered: CommandOutput = await run({
    command: 'pants',
    words: [
      '--no-pantsd',
      goal,
      target,
      ...extra,
    ],
    folder: checkoutFolder,
    environment: {
      NODE_OPTIONS: '',
      FILE_ENFORCER_IDLE_SECONDS,
    },
    timeoutMilliseconds,
  },);
  /**
   The span the check took.
   */
  const elapsed = Date.now() - started;
  /**
   What the command printed, without terminal colour codes.
   */
  const output = withoutTerminalColors(`${answered.stdout}${answered.stderr}${(answered.problem === undefined) ? '' : accountedProblem(answered.problem,)}`,);
  /**
   The lines a failed check's own line quotes.
   */
  const details = (answered.status === 0)
    ? []
    : output.split('\n',)
      .filter(namesAFailureDetail,)
      .slice(
      0,
      FAILURE_DETAIL_LINES,
      )
      .map(function trimmed(line,) {
        return line.trim()
          .slice(
          0,
          FAILURE_DETAIL_CHARACTERS,
          );
      },);
  await mkdir(
    stateFolder,
    { recursive: true, },
  );
  await writeFile(
    join(
      stateFolder,
      `land-${logStemOf(what,)}.log`,
    ),
    output,
    { encoding: 'utf8', },
  );
  return {
    line: timedLineOf({
      line: `${what} exit ${String(answered.status,)} after ${secondsTextOf(elapsed,)} s${(details.length === 0) ? '' : ` ${JSON.stringify(details,)}`}`,
    },),
    failed: answered.status !== 0,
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

 @returns the failing checks, empty when every check passed

 @example
 ```ts
 const red = await runChecksOfALanding({ checks: [], checkoutFolder: '/repo', commit: 'abc123', stateFolder: '/state', timeoutMilliseconds: 60_000, git, run, report, });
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
}: {
  readonly checks: readonly string[];
  readonly checkoutFolder: string;
  readonly commit: string;
  readonly stateFolder: string;
  readonly timeoutMilliseconds: number;
  readonly git: GitRunner;
  readonly run: RunCommand;
  readonly report: Report;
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
   The checks that failed.
   */
  const red: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the checks run one after another in the order the settings name them, because each
     line must belong to its check and the commands share the checkout they check. See doc/lint/sequential-awaits.md. */
  for (const what of expanded) {
    /**
     What this check answered.
     */
    const ended = await runOneCheck({
      what,
      request: checkRequestOf(what,),
      checkoutFolder: worktree.folder,
      stateFolder,
      timeoutMilliseconds,
      run,
    },);
    report(`${ended.line}\n`,);
    if (ended.failed) {
      red.push(what,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return red;
}
