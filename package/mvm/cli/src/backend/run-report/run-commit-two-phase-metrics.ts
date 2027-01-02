/**
 Measuring a two-phase `run-commit` guest: the setup phase writes the checkout
 mark and saves the measurement state, and the command phase restores that
 state, writes the command-start mark and finishes one metrics file spanning
 both phases.

 @module
 */

import { randomUUID, } from 'node:crypto';

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { commandStartClaimLines, } from '../run-commit/command-start-claim.ts';
import {
  metricsShellEpilogue,
  metricsShellPreamble,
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

 @param checkoutMarkPath - base guest path the setup script derives its per-run checkout mark from

 @param markPath - base guest path the command script derives its per-run command-start mark from

 @param metricsPath - guest path the wrapper publishes its metrics file to

 @param setupClaimPath - guest file the setup phase claims in one exclusive create, omitted for no claim

 @param commandClaimPath - guest file the command phase claims in one exclusive create, omitted for no claim

 @returns the wrapped setup and command scripts

 @example
 ```ts
 const scripts = runCommitTwoPhaseGuestScripts({ setupScript, commandScript });
 ```
 */
export function runCommitTwoPhaseGuestScripts({
  checkoutMarkPath = RUN_COMMIT_CHECKOUT_MARK_PATH,
  commandClaimPath,
  markPath = RUN_COMMIT_MARK_PATH,
  metricsPath = RUN_COMMIT_METRICS_PATH,
  setupClaimPath,
  setupScript,
  commandScript,
}: {
  readonly checkoutMarkPath?: string;
  readonly commandClaimPath?: string;
  readonly markPath?: string;
  readonly metricsPath?: string;
  readonly setupClaimPath?: string;
  readonly setupScript: string;
  readonly commandScript: string;
}): {
  readonly setupScript: string;
  readonly commandScript: string;
} {
  /**
   Token shared by both phases so their working files stay apart from another
   script's on the same machine, while the final metrics file keeps its shared
   path.
   */
  const runToken = randomUUID();
  /**
   Checkout mark path of this run, unique on the machine.
   */
  const checkoutMark = `${checkoutMarkPath}.${runToken}`;
  /**
   Command-start mark path of this run, unique on the machine.
   */
  const commandMark = `${markPath}.${runToken}`;
  /**
   Shell preamble shared by both phases.
   */
  const preamble = metricsShellPreamble({
    checkoutMarkPath: shellQuote(checkoutMark,),
    markPath: shellQuote(commandMark,),
    metricsPath: shellQuote(metricsPath,),
  },);
  /**
   Mark paths exported to the inner scripts.
   */
  const exports = [
    `export ${RUN_METRICS_CHECKOUT_ENV}=${shellQuote(checkoutMark,)}`,
    `export ${RUN_METRICS_MARK_ENV}=${shellQuote(commandMark,)}`,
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
      ...((commandClaimPath === undefined) ? [] : commandStartClaimLines({ claimPath: commandClaimPath, })),
      ...preamble,
      ...exports,
      'if [ -r "$mvm_metrics_state_file" ]; then . "$mvm_metrics_state_file"; fi',
      '(',
      commandScript,
      ')',
      'mvm_metrics_status=$?',
      ...epilogue,
      'exit "$mvm_metrics_status"',
      '',
    ].join('\n',),
    setupScript: [
      ...((setupClaimPath === undefined) ? [] : commandStartClaimLines({ claimPath: setupClaimPath, })),
      ...preamble,
      ...exports,
      '(',
      setupScript,
      ')',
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
      '} > "$mvm_metrics_state_file"',
      'exit 0',
      '',
    ].join('\n',),
  };
}

//endregion Shell
