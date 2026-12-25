/**
 Writing the one summary line after a run, the optional size-advice line, and
 saving the run's record.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { RunJob, } from './job.ts';
import type { RunMachineSize, } from './machine-facts.ts';
import type {
  RunRecord,
} from './run-record-store.ts';
import {
  RUN_RECORD_VERSION,
  saveRunRecord,
} from './run-record-store.ts';
import {
  parseGuestMetrics,
  runUsageFromGuestMetrics,
  type RunUsage,
} from './run-usage.ts';
import type { MachineKind, } from '../machine-kind.ts';
import type { CreatedMachine, } from '../types.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Share of the rented processors the command's average must reach for a larger
 size to be offered as likely costing no more: the owner's "kept nearly all
 processors busy for most of its time".
 */
export const LARGER_SIZE_AVERAGE_SHARE = 0.8;

/**
 Share of the rented processors the highest use must stay at or below for a
 smaller size to be offered as costing less: the owner's "at most half were ever
 busy".
 */
export const SMALLER_SIZE_HIGHEST_SHARE = 0.5;

/**
 Decimals the summary prints seconds with.
 */
const SECOND_DECIMALS = 2;

/**
 Decimals the summary prints processor counts with.
 */
const PROCESSOR_DECIMALS = 2;

/**
 Decimals the summary prints gibibytes of memory with.
 */
const MEMORY_DECIMALS = 2;

/**
 Bytes in one gibibyte, for the summary's memory clause.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 Dollars the summary prints costs with when they are small.
 */
const COST_DECIMALS = 6;

/**
 Dollars the summary prints costs with when they are at least one cent.
 */
const LARGE_COST_DECIMALS = 4;

/**
 Cost amount below which the summary prints more decimals.
 */
const SMALL_COST_USD = 0.01;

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

//region Formatting

/**
 Formats one amount with a fixed number of decimals.

 @param value - number to print

 @param decimals - digits after the decimal point

 @returns printed number

 @example
 ```ts
 fixed(value, 2); // '1.50'
 ```
 */
function fixed(value: number, decimals: number,): string {
  return value.toFixed(decimals,);
}

/**
 Formats a cost amount in the currency it was priced in.

 @param cost - amount and currency

 @returns printed cost clause

 @example
 ```ts
 formatCost({ amount: 0.0042, currency: 'USD' }); // '0.004200 USD'
 ```
 */
export function formatCost(cost: {
  readonly amount: number;
  readonly currency: string;
},): string {
  /**
   Decimals kept for this amount.
   */
  const decimals = ((cost.amount > 0) && (cost.amount < SMALL_COST_USD))
    ? COST_DECIMALS
    : LARGE_COST_DECIMALS;
  return `${fixed(cost.amount, decimals,)} ${cost.currency}`;
}

/**
 Names the kind of machine a provider makes when the created machine named none.

 @param provider - provider word

 @returns machine kind

 @example
 ```ts
 kindOfProvider('podman'); // 'container'
 ```
 */
function kindOfProvider(provider: string,): MachineKind {
  return CONTAINER_PROVIDERS.has(provider,)
    ? 'container'
    : 'virtual-machine';
}

/**
 Builds the one summary line after a run.

 @param input - machine facts, provider, usage and cost

 @returns one line, without its trailing newline

 @example
 ```ts
 buildRunSummaryLine({ ... });
 ```
 */
export function buildRunSummaryLine({
  cost,
  created,
  provider,
  usage,
}: {
  readonly cost?: { readonly amount: number; readonly currency: string; };
  readonly created: CreatedMachine;
  readonly provider: string;
  readonly usage: RunUsage;
},): string {
  /**
   Kind of machine the run used.
   */
  const kind = created.machineKind ?? kindOfProvider(provider,);
  /**
   Size facts the create knew.
   */
  const size: RunMachineSize = created.size ?? {};
  /**
   Size words, naming every number the create knew.
   */
  const sizeWords = [
    ...((size.vcpus === undefined) ? [] : [`${String(size.vcpus,)} vCPUs`]),
    ...((size.memoryGiB === undefined) ? [] : [`${fixed(size.memoryGiB, MEMORY_DECIMALS,)} GiB`]),
    ...((size.name === undefined) ? [] : [size.name]),
  ].join(', ',);
  /**
   Processors clause, naming the rented count when known.
   */
  const rentedWords = (size.vcpus === undefined) ? '' : ` of ${String(size.vcpus,)}`;
  /**
   Memory peak in gibibytes.
   */
  const peakGiB = usage.peakMemoryBytes / BYTES_PER_GIBIBYTE;
  /**
   Longest measured setup part named when setup took longer than command.
   */
  const setupParts: readonly (readonly [string, number | undefined])[] = [
    ['asking, booting and first connection', usage.machineCreateSeconds,],
    ['checkout', usage.checkoutSeconds,],
    ['tools', usage.toolsSeconds,],
  ];
  /**
   Part with the largest measured duration, or undefined when setup was not
   longer than command.
   */
  const longestSetupPart = (usage.setupSeconds <= usage.commandSeconds)
    ? undefined
    : setupParts.reduce<readonly [string, number]>(
      (best, part,) => (part[1] !== undefined) && (part[1] > best[1])
        ? [part[0], part[1],]
        : best,
      ['setup', 0,],
    );
  return `mvm: ran on ${provider}: ${kind}${
    (sizeWords === '') ? '' : `, ${sizeWords}`
  }; setup ${fixed(usage.setupSeconds, SECOND_DECIMALS,)} s, command ${
    fixed(usage.commandSeconds, SECOND_DECIMALS,)
  } s; cost ${
    (cost === undefined) ? 'unknown' : formatCost(cost,)
  }; processors average ${
    fixed(usage.averageProcessors, PROCESSOR_DECIMALS,)
  }${rentedWords}, highest over a minute ${
    fixed(usage.highestProcessors, PROCESSOR_DECIMALS,)
  }${rentedWords}; peak memory ${fixed(peakGiB, MEMORY_DECIMALS,)} GiB${
    (longestSetupPart === undefined) ? '' : `; longest setup part: ${longestSetupPart[0]} ${
      fixed(longestSetupPart[1], SECOND_DECIMALS,)
    } s`
  }`;
}

/**
 Builds the optional second line naming the size to try next time, when the
 numbers justify one.

 @param size - size facts of the machine that ran

 @param usage - measured usage

 @returns one line, or undefined when the numbers suggest no size change

 @example
 ```ts
 buildRunSizeAdviceLine({ size: { vcpus: 4 }, usage });
 ```
 */
export function buildRunSizeAdviceLine({
  size,
  usage,
}: {
  readonly size?: RunMachineSize;
  readonly usage: RunUsage;
},): string | undefined {
  /**
   Rented processor count, absent when unknown.
   */
  const vcpus = size?.vcpus;
  if ((vcpus === undefined) || (vcpus < 1))
    return undefined;
  if (usage.averageProcessors >= (vcpus * LARGER_SIZE_AVERAGE_SHARE)) {
    /**
     Next larger virtual CPU count to try.
     */
    const larger = vcpus * 2;
    return `mvm: try a larger size next time (about ${String(larger,)} vCPUs): the command kept nearly all ${String(vcpus,)} rented vCPUs busy for most of its time, so a larger size would likely cost no more; one run at one size is no proof`;
  }
  if ((usage.highestProcessors <= (vcpus * SMALLER_SIZE_HIGHEST_SHARE)) && (vcpus > 1)) {
    /**
     Next smaller virtual CPU count to try.
     */
    const smaller = Math.max(
      1,
      Math.floor(vcpus / 2,),
    );
    return `mvm: try a smaller size next time (about ${String(smaller,)} vCPUs): at most half of the ${String(vcpus,)} rented vCPUs were ever busy, so a smaller size would cost less; one run at one size is no proof`;
  }
  return undefined;
}

//endregion Formatting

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
 Builds the report lines and record from the guest metrics and host facts.

 @param input - facts of the finished run

 @returns the built report, or undefined when the metrics text was unreadable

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
}: RunReportInput,): BuiltRunReport | undefined {
  /**
   Guest metrics the text stated.
   */
  const reading = parseGuestMetrics(metricsText,);
  if (reading === undefined)
    return undefined;
  /**
   Measured usage after combining guest metrics and host create time.
   */
  const usage = runUsageFromGuestMetrics({
    machineCreateSeconds: machineCreateMilliseconds / 1_000,
    reading,
  },);
  return buildRunReportFromUsage({
    created,
    ...(date === undefined ? {} : { date, }),
    job,
    provider,
    status,
    usage,
  },);
}

/**
 Builds the report lines and record from usage the run already combined.

 @param input - machine facts, job, provider, status and measured usage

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
  const size = created.size;
  /**
   Cost at the create's hourly price for setup plus command time.
   */
  const cost = (size?.hourlyPrice === undefined)
    ? undefined
    : {
      amount: size.hourlyPrice.amount
        * ((usage.setupSeconds + usage.commandSeconds) / SECONDS_PER_HOUR),
      currency: size.hourlyPrice.currency,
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
  const adviceLine = buildRunSizeAdviceLine({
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

 @param input - facts of the finished run

 @param options - sink the lines go to, and record folder override

 @example
 ```ts
 await emitRunReport({ ... });
 ```
 */
export async function emitRunReport({
  adviceLine,
  record,
  summaryLine,
}: BuiltRunReport, {
  quiet = false,
  recordsDir,
  stderr = process.stderr,
}: {
  readonly quiet?: boolean;
  readonly recordsDir?: string;
  readonly stderr?: { readonly write: (chunk: string,) => boolean; };
} = {},): Promise<void> {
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
  const built = buildRunReport(input,);
  if (built === undefined)
    return;
  await emitRunReport(built,);
}

//endregion Reporting
