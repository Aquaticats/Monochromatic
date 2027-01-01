/**
 What a finished command leaves on its machine for the caller: the result files it
 named, and what the guest measured. Both are read while the machine still stands,
 because after its end nothing can answer.

 @module
 */

import {
  MACHINE_STILL_STANDS,
  type RunCommitMachineGoneReason,
} from './machine-gone.ts';
import type { RunCommitPort, } from './port.ts';
import { runCommitMetricsTextOf, } from './run-commit-report.ts';
import { bringBackRunCommitResults, } from './run-commit-results.ts';

/**
 Result files that did not come back, the text of the guest's metrics file, and
 why the machine is gone when a failed pull found it gone.
 */
export type WhatTheCommandLeft = {
  readonly failures: Awaited<ReturnType<typeof bringBackRunCommitResults>>;
  readonly metricsText?: string;
  readonly machineGoneReason?: RunCommitMachineGoneReason;
};

/**
 Stands for the metrics of a run that makes no report.
 */
const NO_METRICS: { readonly text?: string } = {};

/**
 Reads the named result files and the guest's metrics side by side.

 @param commandWasLost - whether the machine or its connection was lost, so nothing
 is left to read

 @param interrupted - whether a signal ended the run

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @param quietReport - whether the caller asked for no report, and so for no measuring

 @param results - guest files the caller named with `--pull`

 @returns failures of the result files, and the metrics text when it was read

 @example
 ```ts
 const { failures, metricsText, } = await readWhatTheCommandLeft({ commandWasLost: false, interrupted: false, machineName: 'wt-1', port, quietReport: false, results: [] });
 ```
 */
export async function readWhatTheCommandLeft({
  commandWasLost,
  interrupted,
  machineName,
  port,
  quietReport,
  results,
}: {
  readonly commandWasLost: boolean;
  readonly interrupted: boolean;
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly quietReport: boolean;
  readonly results: Parameters<typeof bringBackRunCommitResults>[0]['targets'];
},): Promise<WhatTheCommandLeft> {
  if (commandWasLost)
    return { failures: [], };
  /**
   Whether the guest measured this run: its report needs that, and so does the line about a memory kill.
   */
  const reports = (!interrupted) && (!quietReport);
  /**
   Files that did not come back, and the metrics, asked for side by side.
   */
  const [failures, metrics,] = await Promise.all([
    bringBackRunCommitResults({
      ...(port.guestCheckoutDir === undefined ? {} : { guestCheckoutDir: port.guestCheckoutDir, }),
      ...(port.guestPathStyle === undefined ? {} : { guestPathStyle: port.guestPathStyle, }),
      machineName,
      pullFile: port.pullFile,
      targets: results,
    },),
    (reports && (port.writesGuestMetrics !== false))
      ? runCommitMetricsTextOf({
        machineName,
        port,
      },)
      : NO_METRICS,
  ],);
  if ((failures.length === 0) || (port.machineGoneAfterPull === undefined)) {
    return {
      failures,
      ...((metrics.text === undefined) ? {} : { metricsText: metrics.text, }),
    };
  }
  /**
   Why the provider says the machine is gone after a pull failed, or that it stands.
   */
  const machineGoneReason = await port.machineGoneAfterPull(machineName,);
  if (machineGoneReason === MACHINE_STILL_STANDS) {
    return {
      failures,
      ...((metrics.text === undefined) ? {} : { metricsText: metrics.text, }),
    };
  }
  return {
    failures: [],
    ...((metrics.text === undefined) ? {} : { metricsText: metrics.text, }),
    machineGoneReason,
  };
}

/**
 Says each result file that did not come back, and answers the run's status with
 that taken in.

 @param commandExitCode - status the command ended with

 @param failures - result files that did not come back

 @param rl - logger

 @returns command's status, or 1 when it succeeded but a named file did not come back

 @example
 ```ts
 exitStatusWithWhatCameBack({ commandExitCode: 0, failures: [], rl }); // 0
 ```
 */
export function exitStatusWithWhatCameBack({
  commandExitCode,
  failures,
  rl,
}: {
  readonly commandExitCode: number;
  readonly failures: WhatTheCommandLeft['failures'];
  readonly rl: { readonly error: (message: string,) => void; };
},): number {
  for (const failure of failures) {
    rl.error(`could not bring back ${failure.guestPath}: ${failure.reason}`,);
  }
  return ((failures.length > 0) && (commandExitCode === 0)) ? 1 : commandExitCode;
}
