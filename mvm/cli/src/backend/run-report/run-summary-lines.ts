/**
 Formatting the one summary line after a run and the optional size-advice line.

 @module
 */

import type { RunMachineSize, } from './machine-facts.ts';
import type { RunUsage, } from './run-usage.ts';
import type { MachineKind, } from '../machine-kind.ts';
import type { CreatedMachine, } from '../types.ts';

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
 Seconds after the command is named on the summary line when its wrapper
 spent at least this long finishing: the measured sync and wrapper span after
 a command was 0.02 to 0.63 s in three prepared-template runs on 2026-12-26.
 */
export const AFTER_COMMAND_NOTABLE_SECONDS = 1;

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
 fixed({ value: 1.5, decimals: 2 }); // '1.50'
 ```
 */
function fixed({
  decimals,
  value,
}: {
  readonly decimals: number;
  readonly value: number;
},): string {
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
  return `${fixed({
    decimals,
    value: cost.amount,
  },)} ${cost.currency}`;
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
 Picks the longest measured setup part.

 @param usage - measured usage

 @returns label and seconds of the longest part, both absent when setup did not exceed command

 @example
 ```ts
 longestSetupPartOf(usage);
 ```
 */
function longestSetupPartOf(usage: RunUsage,): {
  readonly label?: string;
  readonly seconds?: number;
} {
  if (usage.setupSeconds <= usage.commandSeconds)
    return {};
  /**
   Measured parts, omitting those the guest did not mark.
   */
  const parts: readonly (readonly [
    string,
    number
  ])[] = [
    [
      'asking, booting and first connection',
      usage.machineCreateSeconds,
    ],
    ...((usage.checkoutSeconds === undefined)
      ? []
      : [[
        'checkout',
        usage.checkoutSeconds,
      ] as const]),
    ...((usage.toolsSeconds === undefined)
      ? []
      : [[
        'tools',
        usage.toolsSeconds,
      ] as const]),
  ];
  /**
   Part with the largest measured duration.
   */
  const longest = parts.reduce<readonly [
    string,
    number
  ]>(
    function longest(
      best,
      part,
    ): readonly [
      string,
      number
    ] {
      return (part[1] > best[1]) ? part : best;
    },
    [
      'setup',
      0,
    ],
  );
  return {
    label: longest[0],
    seconds: longest[1],
  };
}

/**
 Builds the one summary line after a run.

 @param cost - cost amount and currency, when the create knew a price

 @param created - machine facts the create answered

 @param provider - provider that ran the machine

 @param usage - measured usage

 @returns one line, without its trailing newline

 @example
 ```ts
 buildRunSummaryLine({ created, provider: 'beam', usage });
 ```
 */
export function buildRunSummaryLine({
  cost,
  created,
  provider,
  usage,
}: {
  readonly cost?: {
    readonly amount: number;
    readonly currency: string
  };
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
    ...((size.memoryGiB === undefined)
      ? []
      : [`${fixed({
        decimals: MEMORY_DECIMALS,
        value: size.memoryGiB,
      },)} GiB`]),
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
   Longest measured setup part, both fields absent when setup did not exceed command.
   */
  const longestSetupPart = longestSetupPartOf(usage,);
  /**
   Clause naming that longest setup part, empty when there is none.
   */
  const longestSetupClause = ((longestSetupPart.label === undefined) || (longestSetupPart.seconds === undefined))
    ? ''
    : `; longest setup part: ${longestSetupPart.label} ${
      fixed({
        decimals: SECOND_DECIMALS,
        value: longestSetupPart.seconds,
      },)
    } s`;
  /**
   Clause naming a notable span after the command ended, such as a slow sync.
   */
  const afterCommandClause = ((usage.syncSeconds !== undefined)
    && (usage.syncSeconds >= AFTER_COMMAND_NOTABLE_SECONDS))
    ? `; sync before template save ${
      fixed({
        decimals: SECOND_DECIMALS,
        value: usage.syncSeconds,
      },)
    } s`
    : ((usage.afterCommandSeconds === undefined)
      || (usage.afterCommandSeconds < AFTER_COMMAND_NOTABLE_SECONDS))
      ? ''
      : `; after command ${
        fixed({
          decimals: SECOND_DECIMALS,
          value: usage.afterCommandSeconds,
        },)
      } s`;
  return `mvm: ran on ${provider}: ${kind}${
    (created.rental === undefined) ? '' : `, rented as ${created.rental}`
  }${
    (sizeWords === '') ? '' : `, ${sizeWords}`
  }; setup ${fixed({
    decimals: SECOND_DECIMALS,
    value: usage.setupSeconds,
  },)} s, command ${
    fixed({
      decimals: SECOND_DECIMALS,
      value: usage.commandSeconds,
    },)
  } s${afterCommandClause}; cost ${
    (cost === undefined) ? 'unknown' : formatCost(cost,)
  }; processors average ${
    fixed({
      decimals: PROCESSOR_DECIMALS,
      value: usage.averageProcessors,
    },)
  }${rentedWords}, highest over a minute ${
    fixed({
      decimals: PROCESSOR_DECIMALS,
      value: usage.highestProcessors,
    },)
  }${rentedWords}; peak memory ${fixed({
    decimals: MEMORY_DECIMALS,
    value: peakGiB,
  },)} GiB${longestSetupClause}`;
}

/**
 Builds the optional second line naming the size to try next time, when the
 numbers justify one.

 @param size - size facts of the machine that ran

 @param usage - measured usage

 @returns line when the numbers suggest a size change, absent otherwise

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
},): {
  readonly line?: string;
} {
  /**
   Rented processor count, absent when unknown.
   */
  const vcpus = size?.vcpus;
  if ((vcpus === undefined) || (vcpus < 1))
    return {};
  if (usage.averageProcessors >= (vcpus * LARGER_SIZE_AVERAGE_SHARE)) {
    /**
     Next larger virtual CPU count to try.
     */
    const larger = vcpus * 2;
    return {
      line: `mvm: try a larger size next time (about ${String(larger,)} vCPUs): the command kept nearly all ${String(vcpus,)} rented vCPUs busy for most of its time, so a larger size would likely cost no more; one run at one size is no proof`,
    };
  }
  if ((usage.highestProcessors <= (vcpus * SMALLER_SIZE_HIGHEST_SHARE)) && (vcpus > 1)) {
    /**
     Next smaller virtual CPU count to try.
     */
    const smaller = Math.max(
      1,
      Math.floor(vcpus / 2,),
    );
    return {
      line: `mvm: try a smaller size next time (about ${String(smaller,)} vCPUs): at most half of the ${String(vcpus,)} rented vCPUs were ever busy, so a smaller size would cost less; one run at one size is no proof`,
    };
  }
  return {};
}

//endregion Formatting
