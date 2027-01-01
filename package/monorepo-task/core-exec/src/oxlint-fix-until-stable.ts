/**
 Runs `oxlint --fix` until the codebase reaches a fixpoint and forwards the last plain lint's
 diagnostics and status.
 
 oxlint applies at most one fix per overlapping byte region per pass and does
 not re-lint within a single invocation, so two rules whose fixes touch
 overlapping spans (or a fix that introduces a fresh fixable violation) need
 multiple `--fix` runs to fully converge. ESLint loops up to ten times for the
 same reason; oxlint tracks the gap at oxc#16118 but has not shipped
 fix-iteration. Full analysis:
 {@link file://../../../../doc/troubleshooting/oxlint-multi-fix-convergence.md}.
 
 Detecting convergence is the hard part. `oxlint --fix` reports neither through
 its exit code nor its stdout whether a pass actually changed any file: a pass
 that applies fixes and leaves nothing unfixable exits zero with
 `Found 0 ... errors.`, identical to a genuine no-op pass, even when its fixes
 introduced a fresh fixable violation that the next pass will rewrite. oxlint's
 JSON output carries no fix-applied count either. The only signal that tracks
 the file is a plain (no-fix) lint of the post-fix state: it reports every
 remaining violation, fixable or not, so its output moves while the file moves
 and settles exactly when the file stops changing.
 
 {@link fixUntilStable} therefore runs two oxlint invocations per pass: one
 `--fix` to apply fixes, then one plain lint as the convergence oracle. That
 doubles oxlint work versus a single pass, which is the cost of correctness
 given oxlint exposes no fix-applied signal; the documented baseline already
 accepts running `--fix` twice. Both runners are injected so the loop is
 unit-testable without spawning oxlint.
 
 The program is this loop and nothing else: oxlint itself fails on a crashed
 type-aware helper, the readonly plugin reports a file whose semantic evidence
 it lost, and the shared configuration holds the ignore patterns and backend
 choice. It needs no module of this package.
 
 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import type {
  Readable,
} from 'node:stream';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Types and constants

/**
 Maximum `oxlint --fix` passes before giving up on convergence.
 
 Matches the cap the stylistic convergence test already uses
 (`oxlint-stylistic.unit.test.ts`). ESLint's analogous limit is ten; eight is
 generous for the overlapping-fix and fix-induced-violation chains this
 workspace produces and bounds worst-case work if two rules' fixes oscillate.
 
 @internal
 */
export const MAX_AUTOFIX_PASSES = 8;

/**
 Normalized result of one `oxlint` invocation.
 
 Collapses spawn's exit status, signal and failure into one object so the loop
 reads them uniformly. `exitCode` is absent on signal termination; `executionError`
 is set only when oxlint could not be spawned at all (e.g. binary missing), never
 for ordinary diagnostics exits.
 
 @internal
 */
export type OxlintRunResult = {
  /**
   Captured standard output (diagnostics plus the `Found N ...` summary).
   */
  readonly stdout: string;
  /**
   Captured standard error.
   */
  readonly stderr: string;
  /**
   Process exit code; absent when terminated by a signal.
   */
  readonly exitCode?: number;
  /**
   Terminating signal name when the process was killed; absent otherwise.
   */
  readonly signalName?: string;
  /**
   Message set only when oxlint itself could not be executed; absent for
   normal runs including non-zero diagnostics exits.
   */
  readonly executionError?: string;
};

/**
 Why {@link fixUntilStable} stopped looping.
 
 - `clean`: the oracle lint reported zero diagnostics, so no violation remains
   and no further `--fix` could change the file.
 - `stable`: the oracle's normalized output stopped changing while diagnostics
   still remain (unfixable remainder; the file has reached a fixpoint).
 - `cycle`: the oracle returned to an earlier (non-immediate) state, so two or
   more autofixes are flipping a file back and forth and it will never settle.
 - `execution-error`: an oxlint run failed to execute or was signal-terminated.
 - `cap`: {@link MAX_AUTOFIX_PASSES} reached while the oracle kept changing
   without repeating a prior state (an unusually deep but progressing fix chain).
 */
export type FixLoopStopReason =
  | 'clean'
    | 'stable'
    | 'cycle'
    | 'execution-error'
    | 'cap';

/**
 Outcome of the fix loop: the final oracle run plus how and when it stopped.
 */
export type FixLoopOutcome = {
  /**
   Final oracle (no-fix lint) result, forwarded to the program's output stage
   so the user sees the true remaining diagnostics after all fixes; on an
   execution failure this is instead the failed run.
   */
  readonly result: OxlintRunResult;
  /**
   Number of `--fix` passes performed (each pass also runs one oracle lint).
   */
  readonly passes: number;
  /**
   Terminating condition; `cap` signals non-convergence worth warning about.
   */
  readonly stopReason: FixLoopStopReason;
};

//endregion Types and constants

//region Convergence

/**
 Literal prefix of oxlint's per-run timing footer.
 */
const TIMING_PREFIX = 'Finished in ';

/**
 Canonicalizes oxlint stdout into an order- and timing-invariant form.
 
 Two sources of run-to-run noise would otherwise defeat the convergence
 comparison even when the linted files are unchanged:
 
 - The trailing `Finished in 247ms on 1 file with 111 rules using 16 threads.`
   footer; its duration differs every run.
 - Diagnostic block order. Across a multi-file, multi-threaded run oxlint emits
   the same set of blocks in a non-deterministic order (verified: two identical
   no-fix lints of a 2531-file tree produced the same 41419 lines shuffled).
 
 So the timing line is dropped, the remaining output is split into
 blank-line-separated diagnostic blocks (oxlint never puts a blank line inside
 a block; a shown blank source line keeps its ` N | ` prefix), and the blocks
 are sorted. The result changes only when the set of diagnostics changes, which
 is exactly the fixpoint signal.
 
 @param stdout - raw captured stdout from one `oxlint` run
 
 @returns timing-free, block-sorted canonical form for equality comparison
 
 @example
 ```ts
 normalizeForConvergence(runA.stdout) === normalizeForConvergence(runB.stdout);
 // true when A and B report the same diagnostics in any order
 ```
 
 @internal
 */
export function normalizeForConvergence(stdout: string,): string {
  return stdout
    .split('\n',)
    .filter(function keepNonTimingLine(line,): boolean {
      return !line
        .trimStart()
        .startsWith(TIMING_PREFIX,);
    },)
    .join('\n',)
    .split('\n\n',)
    .map(function trimBlock(block,): string {
      return block.trim();
    },)
    .filter(function isNonEmptyBlock(block,): boolean {
      return block.length > 0;
    },)
    .toSorted(function compareBlocks(
      first,
      second,
    ): number {
      if (first < second)
        return -1;
      if (first > second)
        return 1;
      return 0;
    },)
    .join('\n\n',);
}

/**
 Whether a run failed to execute rather than merely reporting diagnostics.
 
 @param result - one normalized run result
 
 @returns whether oxlint could not run or was signal-terminated
 */
function isExecutionFailure(result: OxlintRunResult,): boolean {
  return (result.executionError !== undefined)
    || ((result.signalName !== undefined) && (result.signalName !== ''));
}

/**
 Whether one line opens an oxlint graphical diagnostic block.
 
 The default reporter opens a block with two spaces and `x ` or `! ` before the
 plugin and rule name, as `  x eslint(no-debugger):`. Summary, context, source,
 and blank lines never carry that shape.
 
 @param line - one line of oxlint output
 
 @returns whether it is a diagnostic header
 */
function isDiagnosticHeaderLine(line: string,): boolean {
  /** Line without leading spaces. */
  const trimmed = line.trimStart();
  /** First character of the line, `x` for an error or `!` for a warning. */
  const marker = trimmed.charAt(0,);
  return ((marker === 'x') || (marker === '!'))
    && (trimmed.charAt(1,) === ' ')
    && trimmed.includes('):',);
}

/**
 Whether an oracle lint reported any diagnostic at all.
 
 A file with zero diagnostics is a guaranteed fixpoint: `--fix` has nothing to
 change. This drives the early `clean` stop and is sound across severities,
 unlike oxlint's exit code, which is zero whenever no errors remain even if a
 fixable warning is still pending. A diagnostic block opener is an `x` or `!`
 line carrying a rule name in parentheses; summary, context, and blank lines do
 not.
 
 @param stdout - raw oracle stdout
 
 @returns whether at least one diagnostic header is present
 */
function hasDiagnostics(stdout: string,): boolean {
  return stdout
    .split('\n',)
    .some(isDiagnosticHeaderLine,);
}

//endregion Convergence

//region Loop

/**
 Options for {@link fixUntilStable}.
 */
export type FixUntilStableOptions = {
  /**
   Runs `oxlint --fix` once with identical arguments, mutating files in place,
   and returns its normalized result.
   */
  readonly runFix: () => Promise<OxlintRunResult>;
  /**
   Runs a plain `oxlint` lint (no fix flags) over the same target, used as the
   convergence oracle: its output reflects the current on-disk file state.
   */
  readonly runLint: () => Promise<OxlintRunResult>;
  /**
   Hard cap on `--fix` passes; the loop returns the last oracle once reached.
   */
  readonly maxPasses: number;
};

/**
 Runs `oxlint --fix` repeatedly until its effect on the codebase stabilizes.
 
 Each pass applies fixes ({@link FixUntilStableOptions.runFix}) and then
 re-lints the result without fixing ({@link FixUntilStableOptions.runLint}) to
 read the true file state. The loop stops as soon as that oracle lint reports
 zero diagnostics per {@link hasDiagnostics} (nothing left for any fix to change),
 or its {@link normalizeForConvergence}-normalized output matches the previous
 pass's oracle (a fixpoint with unfixable diagnostics remaining), or it matches
 a non-adjacent earlier pass (two fixes oscillating a file back and forth, which
 would never settle), or an execution failure occurs, or the cap is hit.
 The returned final oracle result flows through the program's exit-preserving
 output stage; the `--fix` passes exist only to apply fixes.
 
 The oracle is required because `oxlint --fix` reveals file changes through
 neither its exit code nor its stdout: a pass can exit zero with unchanged
 output yet still rewrite the file (e.g. a fix that introduces a fresh fixable
 violation). A plain lint reports that violation as a diagnostic, so the oracle
 moves with the file.
 
 @param runFix - applies `oxlint --fix` once (same arguments every call)
 
 @param runLint - plain oracle lint over the same target
 
 @param maxPasses - hard cap on `--fix` passes (at least one)
 
 @returns final oracle result plus pass count and stop reason
 
 @throws RangeError when `maxPasses` is below one, so the loop cannot run
 
 @example
 ```ts
 const outcome = await fixUntilStable({
   runFix: () => runOxlint(['--fix', '--format=default']),
   runLint: () => runOxlint(['--format=default']),
   maxPasses: MAX_AUTOFIX_PASSES,
 });
 ```
 
 @internal
 */
export async function fixUntilStable(
  {
    runFix,
    runLint,
    maxPasses,
  }: FixUntilStableOptions,
): Promise<FixLoopOutcome> {
  if (maxPasses < 1)
    throw new RangeError(`maxPasses must be at least 1, received ${maxPasses}`,);

  /**
   Every normalized oracle state seen so far; a repeat means a `--fix` cycle.
   
   Holds prior passes' states, not the immediately-previous one, so a
   non-adjacent repeat distinguishes an oscillation from a true fixpoint.
   */
  const seen = new Set<string>();

  /* oxlint-disable no-restricted-syntax/no-function-root-let -- multi-pass fix cursor must remember the prior pass's normalized oracle output across side-effecting --fix iterations */
  /**
   Previous pass's normalized oracle output; `''` before the first pass.
   
   `''` is a safe "no previous" sentinel: the stability comparison runs only
   after {@link hasDiagnostics} confirmed a diagnostic header survived
   normalization, so a real oracle reaching the comparison is never empty and
   never collides with the sentinel.
   */
  let previousOracle = '';
  /* oxlint-enable no-restricted-syntax/no-function-root-let */

  for (
    let pass = 0;
    pass < maxPasses;
    pass += 1
  ) {
    /* oxlint-disable eslint/no-await-in-loop -- each pass must mutate files on disk before the oracle re-lints them */
    /**
     This pass's `--fix` result; an execution failure short-circuits the loop.
     */
    const fixResult = await runFix();
    /* oxlint-enable eslint/no-await-in-loop */
    if (isExecutionFailure(fixResult,))
      return {
        result: fixResult,
        passes: pass + 1,
        stopReason: 'execution-error',
      };

    /* oxlint-disable eslint/no-await-in-loop -- oracle must observe this pass's on-disk fixes before the next pass */
    /**
     Plain re-lint of the post-fix file; its diagnostics drive convergence.
     */
    const oracle = await runLint();
    /* oxlint-enable eslint/no-await-in-loop */
    if (isExecutionFailure(oracle,))
      return {
        result: oracle,
        passes: pass + 1,
        stopReason: 'execution-error',
      };

    if (!hasDiagnostics(oracle.stdout,))
      return {
        result: oracle,
        passes: pass + 1,
        stopReason: 'clean',
      };

    /**
     Oracle output with the volatile timing line removed; equality with the
     previous pass's oracle means the `--fix` between them changed nothing.
     */
    const normalized = normalizeForConvergence(oracle.stdout,);

    if (normalized === previousOracle)
      return {
        result: oracle,
        passes: pass + 1,
        stopReason: 'stable',
      };

    if (seen.has(normalized,))
      return {
        result: oracle,
        passes: pass + 1,
        stopReason: 'cycle',
      };

    if (pass === (maxPasses - 1))
      return {
        result: oracle,
        passes: pass + 1,
        stopReason: 'cap',
      };

    seen.add(normalized,);
    previousOracle = normalized;
  }

  throw new Error('fixUntilStable loop exited without returning; unreachable for maxPasses >= 1',);
}

//endregion Loop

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
 Collects one child output stream as text.

 @param stream - child stream to drain

 @returns everything the stream wrote
 */
async function collectedText(stream: Readable,): Promise<string> {
  /**
   Pieces in arrival order.
   */
  const pieces: string[] = [];
  stream.setEncoding('utf8',);
  stream.on(
    'data',
    function collect(piece: string,): void {
      pieces.push(piece,);
    },
  );
  await once(
    stream,
    'end',
  );
  return pieces.join('',);
}

/**
 Runs `oxlint` once with the given arguments and normalizes its outcome.

 @param args - arguments for oxlint

 @returns captured streams, status or signal, or the reason it never started
 */
async function runOxlint(args: readonly string[],): Promise<OxlintRunResult> {
  try {
    /**
     Child oxlint process with captured output.
     */
    const child = spawn(
      'oxlint',
      [...args,],
      { stdio: ['ignore', 'pipe', 'pipe',], },
    );
    /**
     Promise resolved when the child closes.
     */
    const closed = once(
      child,
      'close',
    );
    /**
     Standard output and standard error drained together.
     */
    const [stdout, stderr,] = await Promise.all([
      collectedText(child.stdout,),
      collectedText(child.stderr,),
    ],);
    /**
     Exit facts the child reported.
     */
    const ended: readonly unknown[] = await closed;
    /**
     Exit status, absent when a signal ended the child.
     */
    const [code, signal,] = ended;
    return {
      stdout,
      stderr,
      ...((typeof code === 'number')
        ? { exitCode: code, }
        : {}),
      ...((typeof signal === 'string')
        ? { signalName: signal, }
        : {}),
    };
  }
  catch (error) {
    return {
      stdout: '',
      stderr: '',
      executionError: caughtValueText(error,),
    };
  }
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
    : [DEFAULT_FORMAT_FLAG, ...commonArguments,];
  /**
   Outcome of the converging fix loop.
   */
  const outcome = await fixUntilStable({
    runFix: function runFixPass() {
      return runOxlint([FIX_FLAG, ...sharedArguments,],);
    },
    runLint: function runOraclePass() {
      return runOxlint(sharedArguments,);
    },
    maxPasses: MAX_AUTOFIX_PASSES,
  },);
  if (outcome.stopReason === 'cycle')
    process.stderr.write(`[oxlint-fix-until-stable] autofix oscillates between two states after ${outcome.passes} passes; two rules' fixes conflict, so this cannot converge. Fix the rule conflict or disable one rule's autofix.\n`,);
  if (outcome.stopReason === 'cap')
    process.stderr.write(`[oxlint-fix-until-stable] reached ${MAX_AUTOFIX_PASSES} autofix passes without converging; remaining diagnostics may be incomplete\n`,);
  /**
   Final oracle result the program forwards.
   */
  const result = outcome.result;
  if (result.executionError !== undefined)
    throw new Error(`oxlint could not be started: ${result.executionError}`,);
  if ((result.signalName !== undefined) && (result.signalName !== ''))
    throw new Error(`oxlint was killed by signal ${result.signalName}`,);
  if (result.stdout.length > 0) {
    process.stdout.write(result.stdout,);
    if (!result.stdout.endsWith('\n',))
      process.stdout.write('\n',);
  }
  if (result.stderr.length > 0) {
    process.stderr.write(result.stderr,);
    if (!result.stderr.endsWith('\n',))
      process.stderr.write('\n',);
  }
  if ((result.exitCode !== undefined) && (result.exitCode !== 0))
    process.exitCode = result.exitCode;
}

if (import.meta.main) await main();

//endregion Main
