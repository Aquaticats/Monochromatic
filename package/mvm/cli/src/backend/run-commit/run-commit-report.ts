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
import { memoryKillLineIfAny, } from '../run-report/memory-kill-line.ts';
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
 Pulls this run's guest metrics file, answering an empty object when it cannot
 be read.

 Asked while the machine still stands: after its end nothing can answer.

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @returns metrics text when pulled, absent otherwise

 @example
 ```ts
 const { text } = await runCommitMetricsTextOf({ machineName: 'wt-1', port });
 ```
 */
export async function runCommitMetricsTextOf({
  machineName,
  port,
}: {
  readonly machineName: string;
  readonly port: RunCommitPort;
},): Promise<{ readonly text?: string }> {
  try {
    return {
      text: (await port.pullFile({
        guestPath: RUN_COMMIT_METRICS_PATH,
        name: machineName,
      },)).toString('utf8',),
    };
  }
  catch (error: unknown) {
    tagged({
      tag: 'runCommitMetricsPull',
      l,
    },)
      .debug(`could not pull the guest metrics of ${machineName}: ${caughtValueText(error,)}`,);
    return {};
  }
}

/**
 Prints the memory-kill line when a process died for memory, and prints and
 saves the report of one finished `run-commit` run unless `--no-run-report`
 silenced it or no job could be named.

 @param created - machine facts the create answered

 @param job - job identity the run belonged to, absent when it could not be named

 @param machineCreateMilliseconds - host time spent making and connecting the machine

 @param metricsText - text of the guest's metrics file, read before the machine
 ended; absent when none was read

 @param provider - provider that ran the machine

 @param quiet - whether no report was asked for

 @param status - command exit status the run carried

 @example
 ```ts
 await reportRunCommit({ created, job, machineCreateMilliseconds: 1, metricsText: 'version=1', provider: 'beam', status: 0 });
 ```
 */
export async function reportRunCommit({
  created,
  job,
  machineCreateMilliseconds,
  metricsText,
  provider,
  quiet = false,
  status,
}: {
  readonly created: CreatedMachine;
  readonly job?: RunJob;
  readonly machineCreateMilliseconds: number;
  readonly metricsText?: string;
  readonly provider: string;
  readonly quiet?: boolean;
  readonly status: number;
},): Promise<void> {
  if (metricsText === undefined)
    return;
  /**
   Guest metrics the pulled text stated.
   */
  const reading = parseGuestMetrics(metricsText,);
  if (reading === NO_GUEST_METRICS)
    return;
  /**
   Usage the guest reading stated.
   */
  const usage = runUsageFromGuestMetrics({
    machineCreateSeconds: machineCreateMilliseconds / MILLISECONDS_PER_SECOND,
    reading,
  },);
  /**
   Memory of the machine that ran, when its create knew it.
   */
  const memoryGiB = created
    .size
    ?.memoryGiB;
  /**
   Plain memory-kill line, printed even under `--no-run-report`.
   */
  const killLine = memoryKillLineIfAny({
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    memoryKills: usage.memoryKills,
  },);
  if ((typeof killLine) === 'string') {
    process.stderr
      .write(`${killLine}\n`,);
  }
  if (quiet || (job === undefined))
    return;
  await emitRunReport({
    ...buildRunReportFromUsage({
      created,
      job,
      provider,
      status,
      usage,
    },),
  },);
}

//endregion Metrics and report
