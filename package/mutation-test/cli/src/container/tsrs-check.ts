/**
 Per-mutant TypeScript check via the native tsrs binary.
 
 Chosen over a watch daemon on measured evidence: tsrs 7.1.0 one-shot
 `--noEmit` checks are faster and smaller than the TypeScript 7 compiler
 on this repository. Incrementality comes from each package tsconfig's
 own build-info settings, warmed by the baseline check.
 
 Exit statuses on tsrs 7.1.0 are recorded in
 `doc/troubleshooting/tsrs-rust-panic-exits-as-not-implemented.md`: 0 is
 clean, 2 carries diagnostics, and 5 is the Rust panic status. Only exit
 status 2 is a mutant that does not compile; any other failure, including
 a panic, is a failed check of the tool and never a mutant verdict.
 
 @example
 ```ts
 await tsrsCheck({ cwd: '/work/package/mutation-test/cli' });
 ```
 */

import spawn from 'nano-spawn';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

//region Configuration and outcome

/**
 Path of the tsrs binary baked into the runtime image.
 */
export const TSRS_BINARY = '/baked/node_modules/.bin/tsrs';

/**
 Exit status tsrs uses when the project has TypeScript diagnostics.
 */
export const TSRS_TYPE_ERROR_EXIT_CODE = 2;

/**
 Cap on captured diagnostic text per failure, keeping shard reports
 readable when tsrs emits hundreds of errors.
 */
const DIAGNOSTIC_TEXT_LIMIT = 4_000;

/**
 Module logger for container-side type checking.
 */
const l = tagged({ tag: 'mutation-test-container', },);

/**
 Outcome of one tsrs project check.
 
 `clean` keeps the mutant moving to tests, `typeError` rejects it as a
 compile error, and `toolError` means the check itself did not complete
 and the shard must treat it as an infrastructure failure.
 */
export type TsrsOutcome = {
  readonly kind: 'clean' | 'typeError' | 'toolError';
  readonly durationMs: number;
  readonly detail: string;
};

//endregion Configuration and outcome

//region Captured output

/**
 Extracts captured output from a spawn failure.
 
 nano-spawn attaches captured stdout/stderr to its error; without them
 a red-baseline report only says "exit code 1", which is undebuggable.
 
 @param error - Caught spawn error.
 
 @returns Combined output text, possibly empty.
 
 @example
 ```ts
 diagnosticsFromError(caught);
 ```
 */
export function diagnosticsFromError(error: unknown,): string {
  if (!isRecord(error,))
    return '';

  return [
    error.stdout,
    error.stderr,
  ]
    .filter(function isText(value,): value is string {
      return ((typeof value) === 'string') && (value !== '');
    },)
    .join('\n',)
    .slice(
    0,
    DIAGNOSTIC_TEXT_LIMIT,
    );
}

/**
 Reads the exit status nano-spawn put on a spawn failure.
 
 @param error - Caught spawn error.
 
 @returns Numeric exit status, or undefined when the program never started
 or a signal ended it.
 
 @example
 ```ts
 exitCodeOf(caught);
 ```
 */
function exitCodeOf(error: unknown,): number | undefined {
  if (!isRecord(error,))
    return undefined;

  const { exitCode, } = error;
  return (typeof exitCode) === 'number' ? exitCode : undefined;
}

//endregion Captured output

//region Check execution

/**
 Runs one incremental project check in the package directory.
 
 Uses the tsrs binary baked into the runtime image; a missing or failing
 tool is reported as `toolError`, never as a compile error of the mutant.
 
 @param options - Package working directory inside the work tree, optional
 binary path for tests, and optional environment overrides.
 
 @returns Check outcome; `typeError` means the mutant cannot compile.
 
 @example
 ```ts
 const outcome = await tsrsCheck({ cwd: packageCwd });
 ```
 */
export async function tsrsCheck(options: {
  readonly cwd: string;
  readonly binaryPath?: string;
  readonly env?: Readonly<Partial<Record<string, string>>>;
},): Promise<TsrsOutcome> {
  /**
   Logger scoped to this check invocation.
   */
  const rl = tagged({
    tag: tsrsCheck.name,
    l,
  },);
  /**
   Start timestamp for duration measurement.
   */
  const startedAt = performance.now();
  /**
   Executable to run: the baked binary normally, a fixture in tests.
   */
  const binaryPath = options.binaryPath ?? TSRS_BINARY;

  try {
    await spawn(
      binaryPath,
      [
        '--noEmit',
        '--project',
        '.',
      ],
      {
        cwd: options.cwd,
        ...((options.env === undefined) ? {} : { env: options.env, }),
      },
    );
    return {
      kind: 'clean',
      durationMs: performance.now() - startedAt,
      detail: '',
    };
  }
  catch (error) {
    /**
     Exit status of the failed check, undefined when it never started.
     */
    const exitCode = exitCodeOf(error,);
    /**
     Kind of failure: only diagnostic exit status 2 belongs to the mutant.
     */
    const kind = exitCode === TSRS_TYPE_ERROR_EXIT_CODE ? 'typeError' : 'toolError';
    /**
     Captured output from the failed check.
     */
    const detail = `${String(error,)} ${diagnosticsFromError(error,)}`.trim();
    rl.debug(`${kind} from type check: ${detail}`,);
    return {
      kind,
      durationMs: performance.now() - startedAt,
      detail,
    };
  }
}

//endregion Check execution
