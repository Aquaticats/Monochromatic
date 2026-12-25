/**
 Naming a `run-commit` run's job and reporting what it used, with every
 failure of measuring kept away from the run's own answer.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  jobOfRun,
  type RunJob,
} from '../run-report/job.ts';
import { RUN_COMMIT_METRICS_PATH, } from '../run-report/guest-metrics.ts';
import {
  buildRunReportFromUsage,
  emitRunReport,
} from '../run-report/run-report.ts';
import {
  NO_GUEST_METRICS,
  parseGuestMetrics,
  runUsageFromGuestMetrics,
} from '../run-report/run-usage.ts';
import type { RunCommitPort, } from './port.ts';
import type { CreatedMachine, } from '../types.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds in one second, the unit host create timings are measured in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//region Job identity

/**
 Reads this run's job identity, answering an empty object when it cannot be
 derived without failing the run.

 @param commit - full commit the run checked out

 @param cwd - worktree folder the run started in

 @param knownRemoteUrl - anonymous remote URL the run already resolved

 @param temporaryNames - temporary machine names of this run

 @param words - caller's command words

 @returns job identity when derived, absent otherwise

 @example
 ```ts
 const { job } = await runCommitJobOf({ commit, cwd, knownRemoteUrl, temporaryNames: ['wt-1'], words: ['true'] });
 ```
 */
export async function runCommitJobOf({
  commit,
  cwd,
  knownRemoteUrl,
  temporaryNames,
  words,
}: {
  readonly commit: string;
  readonly cwd: string;
  readonly knownRemoteUrl: string;
  readonly temporaryNames: readonly string[];
  readonly words: readonly string[];
},): Promise<{ readonly job?: RunJob }> {
  try {
    return {
      job: await jobOfRun({
        commit,
        cwd,
        knownRemoteUrl,
        temporaryNames,
        words,
      },),
    };
  }
  catch (error: unknown) {
    tagged({
      tag: 'runCommitJob',
      l,
    },)
      .debug(`could not name the job of this run: ${caughtValueText(error,)}`,);
    return {};
  }
}

//endregion Job identity

//region Metrics and report

/**
 Pulls this run's guest metrics file while its machine still stands, answering
 empty text when it cannot be read.

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @returns metrics text, or empty text when it was not pulled

 @example
 ```ts
 const text = await pullRunCommitMetrics({ machineName: 'wt-1', port });
 ```
 */
export async function pullRunCommitMetrics({
  machineName,
  port,
}: {
  readonly machineName: string;
  readonly port: RunCommitPort;
},): Promise<string> {
  try {
    return (await port.pullFile({
      guestPath: RUN_COMMIT_METRICS_PATH,
      name: machineName,
    },)).toString('utf8',);
  }
  catch (error: unknown) {
    tagged({
      tag: 'runCommitMetricsPull',
      l,
    },)
      .debug(`could not pull the guest metrics of ${machineName}: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 Prints and saves the report of one finished `run-commit` run, doing nothing
 under `--no-run-report` or when the metrics could not be read.

 @param created - machine facts the create answered

 @param job - job identity the run belonged to

 @param machineCreateMilliseconds - host time spent making and connecting the machine

 @param machineName - ephemeral machine name without mvm's prefix

 @param metricsText - metrics text pulled before the machine ended, or omitted to pull it now

 @param port - chosen provider port

 @param provider - provider that ran the machine

 @param quietReport - whether the caller asked for no report

 @param status - command exit status the run carried

 @example
 ```ts
 await reportRunCommit({ created, job, machineCreateMilliseconds: 1, machineName: 'wt-1', port, provider: 'beam', quietReport: false, status: 0 });
 ```
 */
export async function reportRunCommit({
  created,
  job,
  machineCreateMilliseconds,
  machineName,
  metricsText,
  port,
  provider,
  quietReport,
  status,
}: {
  readonly created: CreatedMachine;
  readonly job: RunJob;
  readonly machineCreateMilliseconds: number;
  readonly machineName: string;
  readonly metricsText?: string;
  readonly port: RunCommitPort;
  readonly provider: string;
  readonly quietReport: boolean;
  readonly status: number;
},): Promise<void> {
  if (quietReport)
    return;
  /**
   Metrics text pulled before the machine ended, or pulled now when the caller
   named none.
   */
  const text = metricsText
    ?? await pullRunCommitMetrics({
      machineName,
      port,
    },);
  if (text === '')
    return;
  /**
   Guest metrics the pulled text stated.
   */
  const reading = parseGuestMetrics(text,);
  if (reading === NO_GUEST_METRICS)
    return;
  await emitRunReport({
    ...buildRunReportFromUsage({
      created,
      job,
      provider,
      status,
      usage: runUsageFromGuestMetrics({
        machineCreateSeconds: machineCreateMilliseconds / MILLISECONDS_PER_SECOND,
        reading,
      },),
    },),
  },);
}

//endregion Metrics and report
