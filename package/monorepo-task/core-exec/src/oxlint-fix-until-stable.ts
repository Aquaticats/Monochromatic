
/**
 Runs `oxlint --fix` until the codebase reaches a fixpoint and forwards the last plain lint's
 diagnostics and status.
 
 The Pants `format.oxlint` and `lint.oxlint.fix` targets run this program; every lint task starts
 `//:oxlint` directly. The loop lives in `oxlint-fix-until-stable-loop.ts`, and the program needs
 no other module of this package.
 
 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  fixUntilStable,
  MAX_AUTOFIX_PASSES,
  type OxlintRunResult,
} from './oxlint-fix-until-stable-loop.ts';

//region Running oxlint

/**
 Flag that asks oxlint to apply its fixes for this pass.
 */
const FIX_FLAG = '--fix';

/**
 Output format the convergence oracle reads, so diagnostic blocks have stable boundaries.
 */
const DEFAULT_FORMAT_FLAG = '--format=default';

/**
 Whether a caller argument already chooses an output format.

 @param argument - one command-line argument

 @returns whether it sets a format
 */
function isFormatArgument(argument: string,): boolean {
  return (argument === '--format')
    || (argument === '-f')
    || argument.startsWith('--format=',)
    || argument.startsWith('-f=',);
}

/**
 The search path for oxlint, with every `node_modules/.bin` above the working folder first, as
 nano-spawn's local-path default did for the old wrapper.

 @returns a `PATH` value finding the repository's installed tools
 */
function localBinPath(): string {
  /**
   Bin folders from the working folder upward, in search order, then the inherited value.
   */
  const bins: string[] = [];
  for (
    let current = process.cwd();
    ;
    current = dirname(current,)
  ) {
    bins.push(join(
      current,
      'node_modules',
      '.bin',
    ),);
    if (dirname(current,) === current) break;
  }
  bins.push(process.env
    .PATH
    ?? '',);
  return bins.join(delimiter,);
}

/**
 Runs `oxlint` once with the given arguments and normalizes its outcome.

 @param args - arguments for oxlint

 @returns captured streams, status or signal, or the reason it never started
 */
function runOxlint(args: readonly string[],): Promise<OxlintRunResult> {
  // oxlint-disable-next-line promise/avoid-new -- bridges the child_process event API, resolving once on close or start error
  return new Promise(function start(resolve,): void {
    /**
     Child oxlint process with captured output.
     */
    const child = spawn(
      'oxlint',
      [...args,],
      {
        env: {
          ...process.env,
          PATH: localBinPath(),
        },
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     Standard output pieces in arrival order.
     */
    const stdout: string[] = [];
    /**
     Standard error pieces in arrival order.
     */
    const stderr: string[] = [];
    child.stdout
      .setEncoding('utf8',);
    child.stdout
      .on(
      'data',
      function collect(piece: string,): void {
        stdout.push(piece,);
      },
      );
    child.stderr
      .setEncoding('utf8',);
    child.stderr
      .on(
      'data',
      function collectError(piece: string,): void {
        stderr.push(piece,);
      },
      );
    child.once(
      'error',
      function notStarted(error: Error,): void {
        resolve({
          stdout: '',
          stderr: '',
          executionError: caughtValueText(error,),
        },);
      },
    );
    child.once(
      'close',
      function closed(
        code,
        signal,
      ): void {
        /**
         Run result before its optional exit fields are set from the child's ending.
         */
        const result: {
          stdout: string;
          stderr: string;
          exitCode?: number;
          signalName?: string;
        } = {
          stdout: stdout.join('',),
          stderr: stderr.join('',),
        };
        if ((typeof code) === 'number') result.exitCode = code;
        if ((typeof signal) === 'string') result.signalName = signal;
        resolve(result,);
      },
    );
  },);
}

//endregion Running oxlint

//region Main

/**
 Runs the fix loop over the forwarded oxlint arguments and forwards the last oracle result.

 @throws Error when oxlint could not start or a signal ended it
 */
async function main(): Promise<void> {
  /**
   Arguments the caller forwarded to this program.
   */
  const requested = process.argv
    .slice(2,);
  /**
   Whether the caller chose an output format of its own.
   */
  const hasExplicitFormat = requested
    .some(isFormatArgument,);
  /**
   Forwarded arguments without a fix flag, which the program supplies itself.
   */
  const commonArguments = requested
    .filter(function isNotFixFlag(argument,): boolean {
      return argument !== FIX_FLAG;
    },);
  /**
   Arguments both passes share, with the graphical reporter unless the caller chose one.
   */
  const sharedArguments = hasExplicitFormat
    ? commonArguments
    : [
      DEFAULT_FORMAT_FLAG,
      ...commonArguments,
    ];
  /**
   Outcome of the converging fix loop.
   */
  const outcome = await fixUntilStable({
    runFix: function runFixPass() {
      return runOxlint([
        FIX_FLAG,
        ...sharedArguments,
      ],);
    },
    runLint: function runOraclePass() {
      return runOxlint(sharedArguments,);
    },
    maxPasses: MAX_AUTOFIX_PASSES,
  },);
  if (outcome.stopReason === 'cycle')
    process.stderr
      .write(`[oxlint-fix-until-stable] autofix oscillates between two states after ${outcome.passes} passes; two rules' fixes conflict, so this cannot converge. Fix the rule conflict or disable one rule's autofix.\n`,);
  if (outcome.stopReason === 'cap')
    process.stderr
      .write(`[oxlint-fix-until-stable] reached ${MAX_AUTOFIX_PASSES} autofix passes without converging; remaining diagnostics may be incomplete\n`,);
  /**
   Final oracle result the program forwards.
   */
  const {result} = outcome;
  if (result.executionError !== undefined)
    throw new Error(`oxlint could not be started: ${result.executionError}`,);
  if ((result.signalName !== undefined) && (result.signalName !== ''))
    throw new Error(`oxlint was killed by signal ${result.signalName}`,);
  if (result.stdout
    .length
    > 0) {
    process.stdout
      .write(result.stdout,);
    if (!result.stdout
      .endsWith('\n',))
      process.stdout
        .write('\n',);
  }
  if (result.stderr
    .length
    > 0) {
    process.stderr
      .write(result.stderr,);
    if (!result.stderr
      .endsWith('\n',))
      process.stderr
        .write('\n',);
  }
  if ((result.exitCode !== undefined) && (result.exitCode !== 0))
    process.exitCode = result.exitCode;
}

if (import.meta.main) await main();

//endregion Main
