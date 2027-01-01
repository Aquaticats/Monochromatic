/**
 Building the report lines and record of one finished run, and saving it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { RunJob, } from './job.ts';
import {
  RUN_RECORD_VERSION,
  saveRunRecord,
  type RunRecord,
} from './run-record-store.ts';
import {
  buildRunSizeAdviceLine,
  buildRunSummaryLine,
  formatCost,
  LARGER_SIZE_AVERAGE_SHARE,
  SMALLER_SIZE_HIGHEST_SHARE,
} from './run-summary-lines.ts';
import {
  NO_GUEST_METRICS,
  parseGuestMetrics,
  runUsageFromGuestMetrics,
  type RunUsage,
} from './run-usage.ts';
import type { CreatedMachine, } from '../types.ts';

export {
  AFTER_COMMAND_NOTABLE_SECONDS,
  buildRunSizeAdviceLine,
  buildRunSummaryLine,
  formatCost,
  LARGER_SIZE_AVERAGE_SHARE,
  SMALLER_SIZE_HIGHEST_SHARE,
} from './run-summary-lines.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds in one second, the unit host create timings are measured in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//region Constants

/**
 Seconds in an hour, the unit hourly prices are stated in.
 */
const SECONDS_PER_HOUR = 3_600;

/**
 Providers whose machines are containers, for a created machine that named no
 kind itself.
 */
const CONTAINER_PROVIDERS: ReadonlySet<string> = new Set([
  'beam-container',
  'gcloud-run',
  'podman',
],);

//endregion Constants

//region Reporting

/**
 Everything one report is built from.
 */
export type RunReportInput = {
  readonly created: CreatedMachine;
  readonly job: RunJob;
  readonly machineCreateMilliseconds: number;
  readonly metricsText: string;
  readonly provider: string;
  readonly status: number;
  readonly date?: string;
};

/**
 One built report: its printed lines and saved record.
 */
export type BuiltRunReport = {
  readonly adviceLine?: string;
  readonly record: RunRecord;
  readonly summaryLine: string;
};

/**
 Names the kind of machine a provider makes when the created machine named none.

 @param provider - provider word

 @returns machine kind

 @example
 ```ts
 kindOfProvider('podman'); // 'container'
 ```
 */
function kindOfProvider(provider: string,): 'container' | 'virtual-machine' {
  return CONTAINER_PROVIDERS.has(provider,)
    ? 'container'
    : 'virtual-machine';
}

/**
 Builds the report lines and record from the guest metrics and host facts.

 @param created - machine facts the create answered

 @param date - ISO 8601 moment to record, defaulting to now

 @param job - job identity the run belonged to

 @param machineCreateMilliseconds - host time spent making and connecting the machine

 @param metricsText - guest metrics file contents

 @param provider - provider that ran the machine

 @param status - command exit status the run carried

 @returns built report, or an empty object when the metrics text was unreadable

 @example
 ```ts
 const built = buildRunReport({ ... });
 ```
 */
export function buildRunReport({
  created,
  date,
  job,
  machineCreateMilliseconds,
  metricsText,
  provider,
  status,
}: RunReportInput,): {
  readonly report?: BuiltRunReport;
} {
  /**
   Guest metrics the text stated.
   */
  const reading = parseGuestMetrics(metricsText,);
  if (reading === NO_GUEST_METRICS)
    return {};
  /**
   Measured usage after combining guest metrics and host create time.
   */
  const usage = runUsageFromGuestMetrics({
    machineCreateSeconds: machineCreateMilliseconds / MILLISECONDS_PER_SECOND,
    reading,
  },);
  return {
    report: buildRunReportFromUsage({
      created,
      ...(date === undefined ? {} : { date, }),
      job,
      provider,
      status,
      usage,
    },),
  };
}

/**
 Builds the report lines and record from usage the run already combined.

 @param created - machine facts the create answered

 @param date - ISO 8601 moment to record, defaulting to now

 @param job - job identity the run belonged to

 @param provider - provider that ran the machine

 @param status - command exit status the run carried

 @param usage - measured usage

 @returns the built report

 @example
 ```ts
 const built = buildRunReportFromUsage({ ... });
 ```
 */
export function buildRunReportFromUsage({
  created,
  date,
  job,
  provider,
  status,
  usage,
}: {
  readonly created: CreatedMachine;
  readonly date?: string;
  readonly job: RunJob;
  readonly provider: string;
  readonly status: number;
  readonly usage: RunUsage;
},): BuiltRunReport {
  /**
   Size facts the create knew.
   */
  const {size} = created;
  /**
   Seconds billed: setup, command and the span after the command.
   */
  const billableSeconds = usage.setupSeconds
    + usage.commandSeconds
    + (usage.afterCommandSeconds ?? 0);
  /**
   Cost at the create's hourly price for setup, command and after-command time.
   */
  const cost = (size?.hourlyPrice === undefined)
    ? undefined
    : {
      amount: size.hourlyPrice
        .amount
        * (billableSeconds / SECONDS_PER_HOUR),
      currency: size.hourlyPrice
        .currency,
    };
  /**
   One summary line the run prints.
   */
  const summaryLine = buildRunSummaryLine({
    ...(cost === undefined ? {} : { cost, }),
    created,
    provider,
    usage,
  },);
  /**
   Optional size advice line.
   */
  const { line: adviceLine, } = buildRunSizeAdviceLine({
    ...(size === undefined ? {} : { size, }),
    usage,
  },);
  return {
    ...(adviceLine === undefined ? {} : { adviceLine, }),
    record: {
      commandSeconds: usage.commandSeconds,
      ...(cost === undefined ? {} : { cost, }),
      date: date ?? new Date()
        .toISOString(),
      job,
      kind: created.machineKind ?? kindOfProvider(provider,),
      provider,
      ...(created.rental === undefined ? {} : { rental: created.rental, }),
      ...(size === undefined
        ? {}
        : {
          size: {
            ...(size.vcpus === undefined ? {} : { vcpus: size.vcpus, }),
            ...(size.memoryGiB === undefined ? {} : { memoryGiB: size.memoryGiB, }),
            ...(size.name === undefined ? {} : { name: size.name, }),
          },
        }),
      setupSeconds: usage.setupSeconds,
      status,
      usage,
      version: RUN_RECORD_VERSION,
    },
    summaryLine,
  };
}

/**
 Builds, prints and saves the report of one finished run, never throwing into
 the run's own answer.

 @param adviceLine - optional second line suggesting another size

 @param quiet - whether to leave the lines off standard error

 @param record - record to save

 @param recordsDir - folder to save records in, defaulting to the store's folder

 @param stderr - stream the lines go to

 @param summaryLine - summary line to write

 @example
 ```ts
 await emitRunReport({ ...built });
 ```
 */
export async function emitRunReport({
  adviceLine,
  quiet = false,
  record,
  recordsDir,
  stderr = process.stderr,
  summaryLine,
}: BuiltRunReport & {
  readonly quiet?: boolean;
  readonly recordsDir?: string;
  readonly stderr?: { readonly write: (chunk: string,) => boolean; };
},): Promise<void> {
  if (!quiet) {
    stderr.write(`${summaryLine}\n`,);
    if (adviceLine !== undefined)
      stderr.write(`${adviceLine}\n`,);
  }
  try {
    await saveRunRecord({
      ...(recordsDir === undefined ? {} : { dir: recordsDir, }),
      record,
    },);
  }
  catch (error: unknown) {
    tagged({
      tag: emitRunReport.name,
      l,
    },)
      .debug(`could not save the run record: ${caughtValueText(error,)}`,);
  }
}

/**
 Parses metrics text, builds the report and prints and saves it, doing nothing
 when the text is absent or unreadable.

 @param input - facts of the finished run

 @example
 ```ts
 await reportRunIfMeasured({ ... });
 ```
 */
export async function reportRunIfMeasured(input: RunReportInput,): Promise<void> {
  /**
   Built report, absent when no readable metrics came back.
   */
  const { report, } = buildRunReport(input,);
  if (report === undefined)
    return;
  await emitRunReport(report,);
}

//endregion Reporting
