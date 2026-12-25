/**
 Time to generate `AllowedIPs` text grows with the input entries, not with
 their square.

 Each input line becomes a network and the two sets are subtracted and merged,
 so each timing generates one input at two sizes in turns on this thread's
 processor time and checks the ratio of the two, never an absolute time. Work
 in proportion to the entries measures near 2 and work in proportion to their
 square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import { generateAllowedIpsWithLookup, } from '../dist/final/node/generate-with-lookup.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.96 to 2.07
 for this shape.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Input entries the smaller size has in each of the allowed and disallowed
 lists, so parsing and merging both grow with the size.
 */
const ENTRIES = 4_000;

/**
 Loopback CIDRs the disallowed input always carries, so generation does not
 warn about uncovered loopback space on every round.
 */
const LOOPBACK_DISALLOWED = '127.0.0.0/8\n::1/128\n';

//endregion Bound

/**
 Refuses a resolver call the shape should never make, so an accidental domain
 or ASN entry fails the test instead of reaching the network.

 @throws Error always
 */
function refuseLookup(): never {
  throw new Error('the growth shape uses only explicit addresses and CIDRs',);
}

/**
 Writes one list of distinct IPv4 host routes, picking every other address so
 the two lists never overlap.

 @param entries - Addresses in the list

 @param parity - Zero for the allowed list's addresses, one for the disallowed list's

 @returns One CIDR per line, each on its own address
 */
function hostRoutes({
  entries,
  parity,
}: {
  readonly entries: number;
  readonly parity: 0 | 1;
},): string {
  return `${Array.from(
    { length: entries, },
    function routeAt(_unused, index,) {
      /**
       Distinguishable address number for this list's entry.
       */
      const number = (index * 2) + parity;
      /**
       Second octet within the documentation block.
       */
      const second = (number >>> 16) & 0xFF;
      /**
       Third octet within the documentation block.
       */
      const third = (number >>> 8) & 0xFF;
      /**
       Last octet within the documentation block.
       */
      const fourth = number & 0xFF;
      return `10.${String(second,)}.${String(third,)}.${String(fourth,)}/32`;
    },
  )
    .join('\n',)}\n`;
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: generateAllowedIpsWithLookup.name,
  concurrency: 1,
  children: [
    it({
      name: 'subtracts many allowed and disallowed routes in time that grows with their number',
      fn: async () => {
        // Thousands of allowed host routes and thousands of disallowed ones:
        // parsing every line and merging both interval sets is proportional to
        // the entries, while subtracting each allowed route against each
        // disallowed one would take the square.
        /**
         Inputs already made, by size.
         */
        const made = new Map<number, {
          readonly allowedText: string;
          readonly disallowedText: string;
        }>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (entries,) => {
            /**
             Input of this size, made on the first round that asks.
             */
            const input = made.get(entries,) ?? {
              allowedText: hostRoutes({
                entries,
                parity: 0,
              },),
              disallowedText: `${LOOPBACK_DISALLOWED}${
                hostRoutes({
                  entries,
                  parity: 1,
                },)
              }`,
            };
            made.set(
              entries,
              input,
            );
            return input;
          },
          run: async ({
            allowedText,
            disallowedText,
          },) => {
            /**
             Minimized allowed network text from this input.
             */
            const result = await generateAllowedIpsWithLookup({
              allowedText,
              disallowedText,
              lookupAddresses: refuseLookup,
              lookupAsnNetworks: refuseLookup,
            },);
            expect(result.endsWith('\n',),).toBe(true,);
          },
          size: ENTRIES,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'allowed and disallowed routes',
          measurement,
        },);
      },
    },),
  ],
},);
