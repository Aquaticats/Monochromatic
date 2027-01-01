/**
 Beam's published tier prices, read from Beam's own pricing page copy at
 `https://www.beam.cloud/pricing.md` or from a dated copy of it.

 The parser reads the "CPU pricing tiers" table rows for `spot`, `shared` and
 `performance`, taking each tier's vCPU-hour and GiB-hour price. No rate is
 written into this code.

 @module
 */

import type { BeamTier, } from '../beam/config.ts';
import {
  fetchPriceListText,
  readDatedPriceList,
} from './dated-price-copy.ts';
import {
  NO_PRICE_RATE,
  type PriceListRead,
} from './price-list-types.ts';

//region Constants

/**
 Beam's machine-readable price list URL.
 */
export const BEAM_PRICE_LIST_URL: string = 'https://www.beam.cloud/pricing.md';

/**
 File name stem of Beam's dated price copy.
 */
export const BEAM_PRICE_LIST_NAME: string = 'beam';

/**
 Tiers Beam publishes prices for, in the table's own spelling.
 */
const PUBLISHED_TIERS: readonly BeamTier[] = [
  'spot',
  'shared',
  'performance',
];

/**
 Fewest cells a CPU pricing tiers table row carries before its price columns.
 */
const TIER_ROW_MIN_CELLS: number = 3;

//endregion Constants

//region Types

/**
 One tier's published rates.

 @example
 ```ts
 const rates: BeamTierRates = { cpuPerHour: 0.0063, memoryGiBHour: 0.00135 };
 ```
 */
export type BeamTierRates = {
  /**
   USD per vCPU-hour, excluding tax.
   */
  readonly cpuPerHour: number;
  /**
   USD per GiB-hour, excluding tax.
   */
  readonly memoryGiBHour: number;
};

/**
 Published rates for every Beam tier.
 */
export type BeamTierRatesMap = Readonly<Record<BeamTier, BeamTierRates>>;

/**
 What Beam's price list reader answers.
 */
export type BeamPriceListRead = PriceListRead<BeamTierRatesMap>;

//endregion Types

//region Parsing

/**
 Whether a cell's lower-cased text names one of Beam's published tiers.

 @param value - lower-cased first table cell

 @returns whether the value is a published tier

 @example
 ```ts
 isBeamTier('spot'); // true
 ```
 */
function isBeamTier(value: string,): value is BeamTier {
  return (value === 'spot') || (value === 'shared')
    || (value === 'performance');
}

/**
 Strips a dollar sign, spaces and commas from one price cell and reads its
 number.

 @param cell - table cell holding a dollar amount

 @returns USD amount, or NaN when the cell holds no number

 @example
 ```ts
 parseDollarCell('$0.0063'); // 0.0063
 ```
 */
function parseDollarCell(cell: string,): number {
  /**
   Cell with its dollar sign and separators removed.
   */
  const cleaned = cell
    .trim()
    .replaceAll(
    '$',
    '',
    )
    .replaceAll(
    ',',
    ''
    );
  if (cleaned === '')
    return Number.NaN;
  return Number(cleaned,);
}

/**
 Parses Beam's pricing Markdown into its per-tier CPU and memory rates.

 @param markdown - contents of `https://www.beam.cloud/pricing.md`

 @returns every tier's rates

 @throws Error when a tier row is missing or a price cell is not a number

 @example
 ```ts
 const rates = parseBeamPricingMarkdown('| spot | $0.0063 | $0.00135 | $0.036 | ... |');
 ```
 */
export function parseBeamPricingMarkdown(markdown: string,): BeamTierRatesMap {
  /**
   Rates found in the table, keyed by tier.
   */
  const found = new Map<BeamTier, BeamTierRates>();
  for (const line of markdown.split('\n',)) {
    /**
     Trimmed table row.
     */
    const row = line.trim();
    if (!row.startsWith('|',))
      continue;
    /**
     Table cells with the empty ends dropped.
     */
    const cells = row.split('|',)
      .map(function trimCell(cell,) {
        return cell.trim();
      },)
      .filter(function nonEmpty(cell,) {
        return cell !== '';
      },);
    if (cells.length < TIER_ROW_MIN_CELLS)
      continue;
    /**
     Tier named in the first cell.
     */
    const tierName = (cells[0] ?? '').toLowerCase();
    if (!isBeamTier(tierName,))
      continue;
    /**
     Hourly vCPU rate in the second column.
     */
    const cpuPerHour = parseDollarCell(cells[1] ?? '',);
    /**
     Hourly GiB rate in the third column.
     */
    const memoryGiBHour = parseDollarCell(cells[2] ?? '',);
    if ((!Number.isFinite(cpuPerHour,)) || (!Number.isFinite(memoryGiBHour,))) {
      throw new Error(
        `Beam's price list row for ${tierName} holds no numeric per-hour prices: ${row}`,
      );
    }
    found.set(
      tierName,
      {
        cpuPerHour,
        memoryGiBHour,
      },
    );
  }
  for (const tier of PUBLISHED_TIERS) {
    if (!found.has(tier,)) {
      throw new Error(
        `Beam's price list holds no ${tier} tier row in its CPU pricing tiers table`,
      );
    }
  }
  /**
   Performance tier rates, present after the completeness check above.
   */
  const performance = found.get('performance',);
  /**
   Shared tier rates, present after the completeness check above.
   */
  const shared = found.get('shared',);
  /**
   Spot tier rates, present after the completeness check above.
   */
  const spot = found.get('spot',);
  if ((performance === undefined) || (shared === undefined)
    || (spot === undefined)) {
    throw new Error('Beam price list completeness check passed without every tier rate',);
  }
  return {
    performance,
    shared,
    spot,
  };
}

/**
 Whether a parsed value is every tier's rate map.

 @param value - parsed cache entries

 @returns whether all three tier rate records are present with numeric rates

 @example
 ```ts
 isBeamTierRatesMap(rates); // true
 ```
 */
export function isBeamTierRatesMap(value: unknown,): value is BeamTierRatesMap {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  for (const tier of PUBLISHED_TIERS) {
    if (!(tier in value))
      return false;
    /**
     Candidate rate record of one tier.
     */
    const rates: unknown = Reflect.get(
      value,
      tier,
    );
    if (((typeof rates) !== 'object') || (rates === null))
      return false;
    if ((!(('cpuPerHour' in rates) && ((typeof rates.cpuPerHour) === 'number')
      && Number.isFinite(rates.cpuPerHour,)))
      || (!(('memoryGiBHour' in rates) && ((typeof rates.memoryGiBHour) === 'number')
        && Number.isFinite(rates.memoryGiBHour,))))
      return false;
  }
  return true;
}

//endregion Parsing

//region Reading

/**
 Reads Beam's published tier rates from the dated copy or from Beam's own
 pricing list when the copy is missing or stale.

 @param dir - dated price-list folder, or the configured one when omitted

 @param now - moment of this read

 @param fetchText - reads the pricing Markdown, replaceable in tests

 @returns current rates, stale rates with their old read date, or the unavailable reason

 @example
 ```ts
 const prices = await readBeamPriceList();
 ```
 */
export async function readBeamPriceList({
  dir,
  fetchText = fetchPriceListText,
  now,
}: {
  readonly dir?: string;
  readonly fetchText?: (input: { readonly url: string; }) => Promise<string>;
  readonly now?: Date;
} = {},): Promise<BeamPriceListRead> {
  return await readDatedPriceList({
    ...((dir === undefined) ? {} : { dir, }),
    fetchEntries: async function fetchRates(): Promise<BeamTierRatesMap> {
      return parseBeamPricingMarkdown(await fetchText({ url: BEAM_PRICE_LIST_URL, },),);
    },
    isEntries: isBeamTierRatesMap,
    name: BEAM_PRICE_LIST_NAME,
    ...((now === undefined) ? {} : { now, }),
    source: BEAM_PRICE_LIST_URL,
  },);
}

//endregion Reading

//region Price of one machine

/**
 Computes what an hour of one Beam machine costs at the published rates.

 @param prices - Beam price list answer, whose entries must be present

 @param memoryGiB - memory in gibibytes

 @param tier - capacity tier

 @param vcpus - virtual CPUs

 @returns USD per hour, or {@link NO_PRICE_RATE} when the price list was unavailable

 @example
 ```ts
 beamPriceUsd({ memoryGiB: 8, prices, tier: 'spot', vcpus: 4 }); // 0.036
 ```
 */
export function beamPriceUsd({
  memoryGiB,
  prices,
  tier,
  vcpus,
}: {
  readonly memoryGiB: number;
  readonly prices: BeamPriceListRead;
  readonly tier: BeamTier;
  readonly vcpus: number;
},): number | typeof NO_PRICE_RATE {
  if (prices.entries === undefined)
    return NO_PRICE_RATE;
  /**
   Published rates of this tier.
   */
  const rates = prices.entries[tier];
  return (vcpus * rates.cpuPerHour) + (memoryGiB * rates.memoryGiBHour);
}

//endregion Price of one machine

export { priceListsDir, } from './dated-price-copy.ts';
