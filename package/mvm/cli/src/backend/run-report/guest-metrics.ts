/**
 The shell code a guest runs around one command to measure what the job used,
 without a program installed in the guest: it reads `/proc/stat`, `/proc/uptime`
 and the guest's cgroup files, starts one light sampler for the peak, and writes
 one metrics file the host reads after the command.

 The wrapper never writes to standard output or standard error, and returns the
 command's own status unchanged.

 @module
 */

import { randomUUID, } from 'node:crypto';

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  GUEST_METRICS_SAMPLE_SECONDS,
  metricsShellEpilogue,
  metricsShellPreamble,
} from './guest-metrics-shell.ts';

export { GUEST_METRICS_SAMPLE_SECONDS, } from './guest-metrics-shell.ts';

//region Constants

/**
 Guest path the `run-commit` wrapper writes its metrics to, under root's home
 where the guest script keeps its own checkout.
 */
export const RUN_COMMIT_METRICS_PATH = '/root/.mvm-run-metrics';

/**
 Base guest path the `run-commit` wrapper derives its per-run command-start
 mark from, adding a token so two scripts on one machine keep their own.
 */
export const RUN_COMMIT_MARK_PATH = '/root/.mvm-run-command-start';

/**
 Environment variable the inner `run-commit` script reads to know where to write
 the command-start mark.
 */
export const RUN_METRICS_MARK_ENV = 'MVM_RUN_METRICS_MARK';

/**
 Base guest path the `run-commit` wrapper derives its per-run checkout-complete
 mark from, adding a token so two scripts on one machine keep their own.
 */
export const RUN_COMMIT_CHECKOUT_MARK_PATH = '/root/.mvm-run-checkout';

/**
 Environment variable the inner `run-commit` script reads to know where to write
 the checkout-complete mark.
 */
export const RUN_METRICS_CHECKOUT_ENV = 'MVM_RUN_METRICS_CHECKOUT';

/**
 Processor root the guest measurement reads, overridable for tests of a guest
 without proc files.
 */
export const RUN_METRICS_PROC_ENV = 'MVM_RUN_METRICS_PROC';

/**
 Control group root the guest measurement reads, overridable for tests of a
 guest without cgroup files.
 */
export const RUN_METRICS_CGROUP_ENV = 'MVM_RUN_METRICS_CGROUP';

/**
 Milliseconds in one second for the guest's sample interval.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region Wrappers

/**
 Wraps the `run-commit` guest script with the measurement preamble and epilogue.

 @param checkoutMarkPath - base guest path the script derives its per-run checkout-complete mark from

 @param markPath - base guest path the script derives its per-run command-start mark from

 @param metricsPath - guest path the script publishes its metrics to

 @param script - base guest script without measurement

 @returns the wrapper script

 @example
 ```ts
 const wrapped = runCommitGuestScript({ script: baseScript });
 ```
 */
export function runCommitGuestScript({
  checkoutMarkPath = RUN_COMMIT_CHECKOUT_MARK_PATH,
  markPath = RUN_COMMIT_MARK_PATH,
  metricsPath = RUN_COMMIT_METRICS_PATH,
  script,
}: {
  readonly checkoutMarkPath?: string;
  readonly markPath?: string;
  readonly metricsPath?: string;
  readonly script: string;
},): string {
  /**
   Token keeping this wrapper's working files apart from another script's on
   the same machine, while the final metrics file keeps its shared path.
   */
  const runToken = randomUUID();
  /**
   Checkout mark path unique to this wrapper invocation.
   */
  const uniqueCheckoutMarkPath = `${checkoutMarkPath}.${runToken}`;
  /**
   Command-start mark path unique to this wrapper invocation.
   */
  const uniqueMarkPath = `${markPath}.${runToken}`;
  return [
    ...metricsShellPreamble({
      checkoutMarkPath: shellQuote(uniqueCheckoutMarkPath,),
      markPath: shellQuote(uniqueMarkPath,),
      metricsPath: shellQuote(metricsPath,),
    },),
    `export ${RUN_METRICS_CHECKOUT_ENV}=${shellQuote(uniqueCheckoutMarkPath,)}`,
    `export ${RUN_METRICS_MARK_ENV}=${shellQuote(uniqueMarkPath,)}`,
    '(',
    script,
    ')',
    'mvm_metrics_status=$?',
    ...metricsShellEpilogue('$mvm_metrics_status',),
    'exit "$mvm_metrics_status"',
    '',
  ].join('\n',);
}

/**
 Builds one word for `run` that measures an inline shell command without
 changing its shell, output or status.

 @param commandLine - the shell line the guest's shell reads, without either metrics variable

 @returns the wrapper as one shell word

 @example
 ```ts
 const word = runOneShotGuestScript('uname -a');
 ```
 */
export function runOneShotGuestScript(commandLine: string,): string {
  /**
   Token keeping this wrapper's working files apart from another script's on
   the same machine, while the final metrics file keeps its shared path.
   */
  const runToken = randomUUID();
  return [
    ...metricsShellPreamble({
      checkoutMarkPath: `"\${HOME:-/tmp}/.mvm-run-checkout.${runToken}"`,
      markPath: `"\${HOME:-/tmp}/.mvm-run-command-start.${runToken}"`,
      metricsPath: `"\${HOME:-/tmp}/.mvm-run-metrics"`,
    },),
    'mvm_metrics_finish() {',
    '  mvm_metrics_status=$1',
    '  trap - EXIT 2>/dev/null || true',
    ...metricsShellEpilogue('$mvm_metrics_status',),
    '  exit "$mvm_metrics_status"',
    '}',
    'trap \'mvm_metrics_finish $?\' EXIT',
    'mvm_metrics_uptime 2>/dev/null > "$mvm_metrics_mark_file" || true',
    `unset ${RUN_METRICS_MARK_ENV} ${RUN_METRICS_CHECKOUT_ENV}`,
    commandLine,
    '',
  ].join('\n',);
}

/**
 Converts the guest sample interval to milliseconds, exposed for tests that time
 the light sampler without waiting a full production interval.

 @returns milliseconds between samples

 @example
 ```ts
 guestMetricsSampleIntervalMs(); // 5000
 ```
 */
export function guestMetricsSampleIntervalMs(): number {
  return GUEST_METRICS_SAMPLE_SECONDS * MILLISECONDS_PER_SECOND;
}

//endregion Wrappers
