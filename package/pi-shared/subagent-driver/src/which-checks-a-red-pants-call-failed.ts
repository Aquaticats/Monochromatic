/**
 Reads what a failed Pants call of a landing's checks reports for each target of it, and when that output cannot tell the checks
 apart runs each of them again on its own to find out which failed and which passed.

 Pants' `export-codegen` goal prints one `ProcessExecutionFailure` for the first target that failed and its `Completed:` line for
 every target, failing ones included, so a call that held more than one check cannot say which of the others passed. That is the
 case this module answers by running each check alone: the failure's own lines belong to the one check that failed, never to a
 passing check's log.

 @module
 */

import type {
  PantsCheck,
  PantsInvocation,
} from './pants-invocations-of-a-landings-checks.ts';
import type {
  CommandOutput,
} from './run-command.ts';

//region Constants

/**
 How many failing lines one failed check's line carries.
 */
export const FAILURE_DETAIL_LINES = 5;

/**
 How long one failing line may be, in characters.
 */
export const FAILURE_DETAIL_CHARACTERS = 230;

/**
 The opening Pants prints before the description of a process that failed.
 */
const PROCESS_OPEN = "Process '";

/**
 The words before the target address in Pants' process description.
 */
const PROCESS_TARGET_OPEN = ' at ';

/**
 The words after the target address in Pants' process failure sentence.
 */
const PROCESS_FAILED_CLOSE = "' failed";

/**
 The marker of the logger's failure line of a test suite.
 */
const TEST_FAILURE_MARKER = '[FAIL]';

/**
 The start of the text a warning or an error is reported by the repository's linter.
 */
const LINTER_JSON_OPEN = '{"message":';

/**
 The lint summary's opening.
 */
const LINT_SUMMARY_OPEN = 'Found ';

/**
 The prefix every full Pants target address starts with.
 */
const ROOT_ADDRESS_PREFIX = '//';

/**
 The character that separates the goal from pass-through words in a Pants call's words.
 */
const ARGUMENT_SEPARATOR = '--';

/**
 The prefix every Pants call carries so no daemon holds the worktree.
 */
const NO_PANTSD = '--no-pantsd';

/**
 A word that marks a failed test's own line when it starts the line.
 */
const ERROR_LINE_STARTS: readonly string[] = [
  'Error:',
  'error:',
  'error[',
  'AssertionError',
  'Caused by:',
  'ProcessExecutionFailure:',
];

/**
 A marker that a diagnostic belongs to the TypeScript compiler.
 */
const TYPESCRIPT_ERROR_MARKER = ': error TS';

//endregion Constants

//region Reading one program's failing lines

/**
 Says whether a line is a warning or error count of the repository's linter that is not zero.

 @param line - one line of the output

 @returns whether the line is a lint summary with warnings or errors

 @example
 ```ts
 const red = lintSummaryIsRed('Found 4 warnings and 5 errors.');
 ```
 */
function lintSummaryIsRed(line: string,): boolean {
  /**
   Where the summary starts.
   */
  const at = line.indexOf(LINT_SUMMARY_OPEN,);
  if (at === (-1)) {
    return false;
  }
  /**
   The summary's words after `Found `.
   */
  const words = line.slice(at + LINT_SUMMARY_OPEN.length,)
    .trim()
    .split('\t',)
    .join(' ',)
    .split('\n',)
    .join(' ',)
    .split('\r',)
    .join(' ',)
    .split(' ',)
    .filter(function nonempty(word,) {
      return word !== '';
    },);
  /**
   The summary's warning count, connecting word, error count and ending word.
   */
  const [warningsText, warningsWord, andWord, errorsText, errorsWord,] = words;
  if ((warningsWord !== 'warnings')
    || (andWord !== 'and')
    || (errorsText === undefined)
    || (errorsWord === undefined)
    || (!errorsWord.startsWith('errors',))) {
    return false;
  }
  return ((Number(warningsText,) > 0) || (Number(errorsText,) > 0));
}

/**
 Says whether one line of a program's output carries a failure, never the first line of a wave that is only an info line.

 @param line - one line of a check's own output

 @returns whether the line is a failing line

 @example
 ```ts
 const failing = namesAFailureDetail('[error] [suite] [test] [FAIL] AssertionError: bad');
 ```
 */
export function namesAFailureDetail(line: string,): boolean {
  /**
   The line without its surrounding white space.
   */
  const trimmed = line.trim();
  if (trimmed === '') {
    return false;
  }
  if (trimmed.includes(TEST_FAILURE_MARKER,) || trimmed.includes(TYPESCRIPT_ERROR_MARKER,)) {
    return true;
  }
  if (trimmed.startsWith(LINTER_JSON_OPEN,) && trimmed.includes('"severity":"',)) {
    return true;
  }
  if (ERROR_LINE_STARTS.some(function startsWith(prefix,) {
    return trimmed.startsWith(prefix,);
  },)) {
    return true;
  }
  return lintSummaryIsRed(trimmed,);
}

/**
 Keeps the bounded failing lines of one check's own output, without repeating a line that the output printed twice.

 @param output - what the check's own Pants call printed

 @returns at most {@link FAILURE_DETAIL_LINES} trimmed lines, each at most {@link FAILURE_DETAIL_CHARACTERS} characters

 @example
 ```ts
 const details = failureDetailLinesOf({ output: '[error] [FAIL] bad' });
 ```
 */
export function failureDetailLinesOf({ output, }: { readonly output: string },): readonly string[] {
  /**
   The failing lines kept so far, each already trimmed and cut.
   */
  const kept: string[] = [];
  for (const line of output.split('\n',)) {
    if (!namesAFailureDetail(line,)) {
      continue;
    }
    /**
     This line trimmed and cut to the line's bound.
     */
    const trimmed = line.trim()
      .slice(
      0,
      FAILURE_DETAIL_CHARACTERS,
      );
    if (kept.includes(trimmed,)) {
      continue;
    }
    kept.push(trimmed,);
    if (kept.length >= FAILURE_DETAIL_LINES) {
      break;
    }
  }
  return kept;
}

//endregion Reading one program's failing lines

//region Reading the targets Pants named and running one check alone

/**
 Reads the Pants target address without its leading slashes, as Pants' own failure sentence prints it.

 @param target - a target address with `//` or without it

 @returns the same address without `//`

 @example
 ```ts
 const short = withoutRootSlashes('//package/a:test.unit');
 ```
 */
function withoutRootSlashes(target: string,): string {
  return target.startsWith(ROOT_ADDRESS_PREFIX,) ? target.slice(ROOT_ADDRESS_PREFIX.length,) : target;
}

/**
 Reads the targets Pants' own failure sentences named as failed.

 @param output - what the failed Pants call printed

 @returns the targets without their leading `//`

 @example
 ```ts
 const failed = failedTargetsNamedByPants({ output: \"Process 'the `adhoc_tool` at package/a:test.unit' failed with exit code 1.\", });
 ```
 */
export function failedTargetsNamedByPants({ output, }: { readonly output: string },): ReadonlySet<string> {
  /**
   The targets named as failed.
   */
  const named = new Set<string>();
  for (const line of output.split('\n',)) {
    /**
     Where the process description starts.
     */
    const open = line.indexOf(PROCESS_OPEN,);
    if (open === (-1)) {
      continue;
    }
    /**
     Where the target address starts.
     */
    const at = line.indexOf(
      PROCESS_TARGET_OPEN,
      open + PROCESS_OPEN.length,
    );
    if (at === (-1)) {
      continue;
    }
    /**
     Where the failure sentence closes the quoted description.
     */
    const close = line.indexOf(
      PROCESS_FAILED_CLOSE,
      at + PROCESS_TARGET_OPEN.length,
    );
    if (close === (-1)) {
      continue;
    }
    /**
     The target address this failure sentence named.
     */
    const target = line.slice(
      at + PROCESS_TARGET_OPEN.length,
      close,
    );
    named.add(withoutRootSlashes(target,),);
  }
  return named;
}

/**
 Builds the words of a Pants call that runs one check's target alone, with the same goal and pass-through words.

 @param invocation - the call whose checks ran together

 @param target - the one target to run

 @returns the words after `pants`

 @example
 ```ts
 const words = pantsWordsOfOneCheck({ invocation, target: '//package/a:test.unit' });
 ```
 */
function pantsWordsOfOneCheck({
  invocation,
  target,
}: {
  readonly invocation: PantsInvocation;
  readonly target: string;
},): readonly string[] {
  /**
   The pass-through words every check of the call shares.
   */
  const forwarded = invocation.checks[0]
    ?.request
    .words
    ?? [];
  return [
    NO_PANTSD,
    invocation.goal,
    target,
    ...((forwarded.length === 0) ? [] : [
      ARGUMENT_SEPARATOR,
      ...forwarded,
    ]),
  ];
}

/**
 One check's outcome in a failed Pants call.
 */
export type CheckOutcomeOfARedCall = {
  /**
   The check's text as the settings wrote it.
   */
  readonly what: string;

  /**
   Whether the check passed.
   */
  readonly passed: boolean;

  /**
   The bounded failing lines of the check's own output, empty when it passed.
   */
  readonly detailLines: readonly string[];
};

/**
 What a failed Pants call ended with, per check of it.
 */
export type RedCallOutcomes = {
  /**
   Each check's outcome, in the call's check order.
   */
  readonly outcomes: readonly CheckOutcomeOfARedCall[];

  /**
   Whether Pants' output could not tell the checks apart and each was run again on its own.
   */
  readonly reranIndividually: boolean;

  /**
   The targets Pants' own failure sentences named in the wave output, without `//`.
   */
  readonly namedFailures: ReadonlySet<string>;
};

/**
 Reads which checks of a failed Pants call passed and which failed, running each check alone when the call's output cannot tell
 them apart.

 Pants' output names only the first target that failed and prints `Completed:` for failing targets too, so a call holding more
 than one check is run again one check at a time.

 @param invocation - the Pants call that failed

 @param output - what that call printed

 @param runOne - runs one check alone and answers what its Pants call printed and how it ended

 @returns each check's outcome, whether each was run again on its own, and the failures Pants named

 @example
 ```ts
 const read = await outcomesOfARedPantsCall({ invocation, output, runOne });
 ```
 */
export async function outcomesOfARedPantsCall({
  invocation,
  output,
  runOne,
}: {
  readonly invocation: PantsInvocation;
  readonly output: string;
  readonly runOne: (check: PantsCheck,) => Promise<CommandOutput>;
},): Promise<RedCallOutcomes> {
  /**
   The targets Pants' failure sentences named.
   */
  const namedFailures = failedTargetsNamedByPants({ output, },);
  if (invocation.checks
    .length
    === 1) {
    /**
     The one check of this call.
     */
    const [check,] = invocation.checks;
    if (check === undefined) {
      return {
        outcomes: [],
        reranIndividually: false,
        namedFailures,
      };
    }
    return {
      outcomes: [{
        what: check.what,
        passed: false,
        detailLines: failureDetailLinesOf({ output, },),
      },],
      reranIndividually: false,
      namedFailures,
    };
  }
  /**
   Each check's outcome, in the call's order, from running the check alone.
   */
  const outcomes: CheckOutcomeOfARedCall[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each check is run alone after the wave failed, one Pants call after another;
     see doc/lint/sequential-awaits.md. */
  for (const check of invocation.checks) {
    /**
     What this check's own Pants call answered.
     */
    const answered = await runOne(check,);
    /**
     What the check's own call printed, without terminal colour codes once the caller passes it through.
     */
    const printed = `${answered.stdout}${answered.stderr}${(answered.problem === undefined) ? '' : `\n${answered.problem}\n`}`;
    outcomes.push({
      what: check.what,
      passed: answered.status === 0,
      detailLines: (answered.status === 0) ? [] : failureDetailLinesOf({ output: printed, },),
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    outcomes,
    reranIndividually: true,
    namedFailures,
  };
}

/**
 Builds the words of one check's own Pants call, exported for the caller that runs it alone.

 @param invocation - the call whose checks ran together

 @param check - the one check to run

 @returns the words after `pants`

 @example
 ```ts
 const words = wordsOfOneChecksPantsCall({ invocation, check });
 ```
 */
export function wordsOfOneChecksPantsCall({
  invocation,
  check,
}: {
  readonly invocation: PantsInvocation;
  readonly check: PantsCheck;
},): readonly string[] {
  return pantsWordsOfOneCheck({
    invocation,
    target: check.target,
  },);
}

//endregion Reading the targets Pants named and running one check alone
