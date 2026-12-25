/**
 Measuring a two-phase `run-commit` guest: the setup phase writes the checkout
 mark and saves the measurement state, and the command phase restores that
 state, writes the command-start mark and finishes one metrics file spanning
 both phases.

 @module
 */

import {
  metricsShellEpilogue,
  metricsShellPreamble,
  posixQuotedWord,
} from './guest-metrics-shell.ts';
import {
  RUN_COMMIT_CHECKOUT_MARK_PATH,
  RUN_COMMIT_MARK_PATH,
  RUN_COMMIT_METRICS_PATH,
  RUN_METRICS_CHECKOUT_ENV,
  RUN_METRICS_MARK_ENV,
} from './guest-metrics.ts';

//region Shell

/**
 Wraps the setup and command phases so one guest metrics file spans both.

 @param setupScript - guest setup script without measurement

 @param commandScript - guest command script without measurement

 @param checkoutMarkPath - guest path the setup script writes its checkout mark to

 @param markPath - guest path the command script writes its command-start mark to

 @param metricsPath - guest path the wrapper writes its metrics file to

 @returns the wrapped setup and command scripts

 @example
 ```ts
 const scripts = runCommitTwoPhaseGuestScripts({ setupScript, commandScript });
 ```
 */
export function runCommitTwoPhaseGuestScripts({
  checkoutMarkPath = RUN_COMMIT_CHECKOUT_MARK_PATH,
  markPath = RUN_COMMIT_MARK_PATH,
  metricsPath = RUN_COMMIT_METRICS_PATH,
  setupScript,
  commandScript,
}: {
  readonly checkoutMarkPath?: string;
  readonly markPath?: string;
  readonly metricsPath?: string;
  readonly setupScript: string;
  readonly commandScript: string;
}): {
  readonly setupScript: string;
  readonly commandScript: string;
} {
  /**
   Shell preamble shared by both phases.
   */
  const preamble = metricsShellPreamble({
    checkoutMarkPath: posixQuotedWord(checkoutMarkPath,),
    markPath: posixQuotedWord(markPath,),
    metricsPath: posixQuotedWord(metricsPath,),
  },);
  /**
   Mark paths exported to the inner scripts.
   */
  const exports = [
    `export ${RUN_METRICS_CHECKOUT_ENV}=${posixQuotedWord(checkoutMarkPath,)}`,
    `export ${RUN_METRICS_MARK_ENV}=${posixQuotedWord(markPath,)}`,
  ];
  /**
   Shell lines stopping a phase sampler.
   */
  const stopSampler = [
    'if [ -n "$mvm_sampler_pid" ]; then',
    '  kill -TERM "$mvm_sampler_pid" 2>/dev/null || true',
    '  wait "$mvm_sampler_pid" 2>/dev/null || true',
    '  mvm_sampler_pid=""',
    'fi',
  ];
  /**
   Shell lines that write the final metrics file.
   */
  const epilogue = metricsShellEpilogue('$mvm_metrics_status',);
  return {
    commandScript: [
      ...preamble,
      ...exports,
      `if [ -r "\${mvm_metrics_file}.state" ]; then . "\${mvm_metrics_file}.state"; fi`,
      `sh -c ${posixQuotedWord(commandScript,)}`,
      'mvm_metrics_status=$?',
      ...epilogue,
      'exit "$mvm_metrics_status"',
      '',
    ].join('\n',),
    setupScript: [
      ...preamble,
      ...exports,
      `sh -c ${posixQuotedWord(setupScript,)}`,
      'mvm_metrics_status=$?',
      ...stopSampler,
      'if [ "$mvm_metrics_status" -ne 0 ]; then',
      ...epilogue,
      '  exit "$mvm_metrics_status"',
      'fi',
      '{',
      String.raw`  printf 'mvm_metrics_start_uptime=%s\n' "$mvm_metrics_start_uptime"`,
      String.raw`  printf 'mvm_metrics_busy_start=%s\n' "$mvm_metrics_busy_start"`,
      String.raw`  printf 'mvm_metrics_total_start=%s\n' "$mvm_metrics_total_start"`,
      String.raw`  printf 'mvm_metrics_cpus=%s\n' "$mvm_metrics_cpus"`,
      String.raw`  printf 'mvm_metrics_usec_start=%s\n' "$mvm_metrics_usec_start"`,
      String.raw`} > "${mvm_metrics_file}.state"`,
      'exit 0',
      '',
    ].join('\n',),
  };
}

//endregion Shell
