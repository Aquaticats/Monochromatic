/**
 What a scanner panic-guard control run showed.
 */
import type { GuardVariant } from './guard-injection.ts';
import {
  type RunResult,
  ScannerVerificationError,
} from './scanner-run.ts';
import { reportsPassedCount } from './rust-test-output.ts';

/**
 Disabled control variants whose failure must name the guard they disable.
 */
type DisabledGuardVariant = Exclude<GuardVariant, 'protected'>;

/**
 Exit status of a Rust test binary that panicked, which is what a disabled guard must produce.
 */
const rustPanicStatus = 101;

/**
 What a control run showed.
 */
export type Verdict = {
  readonly variant: string;
  readonly status?: number;
  readonly expected: boolean;
  readonly protectedPass: boolean;
  readonly disabledFailure: boolean;
};

/**
 One text each disabled guard's failure must show and the stream that carries it.
 */
const namedFailure: Readonly<Record<DisabledGuardVariant, {
  readonly stream: 'output' | 'stdout';
  readonly text: string;
}>> = {
  'without-output-hook': {
    stream: 'output',
    text: 'SYNTHETIC_PRIVATE_STARTUP',
  },
  'without-process-catch': {
    stream: 'output',
    text: 'actual CLI exit must be two',
  },
  'without-load-catch': {
    stream: 'stdout',
    text: 'public_loader_discards_partial_rules_and_preserves_host_hook ... FAILED',
  },
  'without-content-catch': {
    stream: 'stdout',
    text: 'public_scan_catches_faults_without_retaining_partial_hits ... FAILED',
  },
  'without-name-catch': {
    stream: 'stdout',
    text: 'public_scan_catches_faults_without_retaining_partial_hits ... FAILED',
  },
};

/**
 Whether a string names a disabled control variant.

 @param variant - a control variant string

 @returns true when the variant is a disabled guard variant

 @example
 ```ts
 isDisabledGuardVariant('without-output-hook');
 ```
 */
function isDisabledGuardVariant(variant: string): variant is DisabledGuardVariant {
  return Object.hasOwn(
    namedFailure,
    variant,
  );
}

/**
 Whether a disabled variant's failure names the guard it disabled.

 @param variant - the disabled control variant

 @param output - standard output and error together

 @param stdout - the container's standard output

 @returns true when the failure carries the text that names the guard

 @throws ScannerVerificationError when the variant has no named failure

 @example
 ```ts
 namesDisabledFailure({ variant: 'without-output-hook', output, stdout });
 ```
 */
function namesDisabledFailure({
  variant,
  output,
  stdout,
}: {
  readonly variant: string;
  readonly output: string;
  readonly stdout: string;
}): boolean {
  if (!isDisabledGuardVariant(variant))
    throw new ScannerVerificationError(`Unknown guard variant: ${variant}`);
  /**
   The text and stream this variant's failure must show.
   */
  const requirement = namedFailure[variant];
  return (requirement.stream === 'output' ? output : stdout).includes(requirement.text);
}

/**
 Judge a control run: the protected scanner passes, and each disabled variant fails the assertion that names it.

 @param variant - the control variant

 @param result - how the container ended

 @param stdout - the container's standard output

 @param stderr - the container's standard error

 @returns whether the run proved the expected boundary, with the two outcomes it was judged by

 @example
 ```ts
 judge({ variant: 'protected', result, stdout, stderr });
 ```
 */
export function judge({
  variant,
  result,
  stdout,
  stderr,
}: {
  readonly variant: string;
  readonly result: RunResult;
  readonly stdout: string;
  readonly stderr: string;
}): Verdict {
  /**
   Standard output and error together.
   */
  const output = stdout + stderr;
  /**
   Whether the protected scanner passed all three contract tests.
   */
  const protectedPass = (result.status === 0)
    && reportsPassedCount({
      stdout,
      count: 3,
    })
    && stderr.includes('fixture-host-hook-called');
  /**
   Whether the run failed a previously passing assertion rather than failing to compile.
   */
  const disabledFailure = (result.status === rustPanicStatus) && stdout.includes('FAILED')
    && output.includes('test result: FAILED');
  /**
   Whether a disabled variant's failure shows the text that names its guard.
   */
  const named = variant === 'protected' ? true : namesDisabledFailure({
    variant,
    output,
    stdout,
  });
  return {
    variant,
    ...(result.status === undefined ? {} : { status: result.status }),
    expected: variant === 'protected' ? protectedPass : disabledFailure && named,
    protectedPass,
    disabledFailure,
  };
}
