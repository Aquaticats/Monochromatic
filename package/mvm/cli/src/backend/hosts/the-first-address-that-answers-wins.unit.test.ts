/**
 The address probe tries every address of a name beside each other, answers with
 the first that stands, asks the name again while no address stands, and gives
 up at its deadline. The addresses and the connector are stand-ins; no socket is
 opened here.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  answeringAddressOfName,
  lookupHostAddresses,
  NO_HOST_ADDRESS_ANSWERED,
  type HostAddressAttempt,
  type HostAddressPlan,
} from '../../../dist/final/node/index.mjs';

//region Constants

/**
 Milliseconds the living address case allows: far below the deadline the dead
 addresses would hold a probe that tried them one after another.
 */
const LIVING_ANSWER_MOST_WAIT_MS = 1_500;

/**
 Milliseconds the no-answer case gives the probe.
 */
const NO_ANSWER_DEADLINE_MS = 200;

/**
 Milliseconds by which a timer may fire early on a loaded computer before the
 probe is counted as giving up too soon.
 */
const TIMER_SLACK_MS = 20;

/**
 Milliseconds the no-answer case allows for the timer to fire on a loaded
 computer.
 */
const NO_ANSWER_MOST_WAIT_MS = 3_000;

/**
 Milliseconds the re-asked-name case allows, enough for one re-ask interval.
 */
const RE_ASK_MOST_WAIT_MS = 3_000;

/**
 Plan the probe is asked with: a name with no configured key alias on port 2222.
 */
const TEST_PLAN: HostAddressPlan = {
  hostKeyAlias: '',
  hostname: 'a-test-name',
  port: 2_222,
};

/**
 Addresses that never answer in this file, all loopback addresses of this
 computer.
 */
const DEAD_ADDRESSES: readonly string[] = [
  '127.0.0.2',
  '127.0.0.3',
  '127.0.0.4',
  '127.0.0.5',
];

/**
 Loopback address that answers in this file.
 */
const LIVING_ADDRESS = '127.0.0.1';

/**
 The IPv4 address family number.
 */
const ADDRESS_FAMILY_IPV4 = 4;

/**
 The IPv6 address family number.
 */
const ADDRESS_FAMILY_IPV6 = 6;

//endregion Constants

//region Helpers

/**
 A promise that stays pending, standing for an address that never answers.

 @returns its promise

 @example
 ```ts
 await neverAnswers();
 ```
 */
function neverAnswers(): Promise<void> {
  return Promise.withResolvers<void>().promise;
}

/**
 Builds a lookup that always answers the same addresses.

 @param options - addresses the name has

 @returns the lookup

 @example
 ```ts
 const lookup = constantLookup({ addresses: [LIVING_ADDRESS] });
 ```
 */
function constantLookup({ addresses, }: { readonly addresses: readonly string[]; },): (
  hostname: string,
) => Promise<readonly string[]> {
  return async function lookup(): Promise<readonly string[]> {
    return addresses;
  };
}

//endregion Helpers

await describe({
  name: 'the first address that answers wins',
  children: [
    it({
      name: 'answers from the living address without waiting for dead addresses that never answer',
      fn: async () => {
        /**
         Addresses whose connection was started, in start order.
         */
        const started: string[] = [];
        /**
         When the probe started.
         */
        const startedAt = Date.now();
        /**
         The address the probe answered.
         */
        const found = await answeringAddressOfName({
          deadlineMs: 5_000,
          lookup: constantLookup({
            addresses: [
              ...DEAD_ADDRESSES,
              LIVING_ADDRESS,
            ],
          },),
          open: async function open(attempt: HostAddressAttempt,): Promise<void> {
            started.push(attempt.address,);
            if (attempt.address === LIVING_ADDRESS)
              return;
            await neverAnswers();
          },
          plan: TEST_PLAN,
        },);
        /**
         Milliseconds the probe took.
         */
        const elapsed = Date.now() - startedAt;
        expect(found,).toBe(LIVING_ADDRESS,);
        expect(elapsed,).toBeLessThanOrEqual(LIVING_ANSWER_MOST_WAIT_MS,);
        expect(started,).toContain(DEAD_ADDRESSES[0],);
        expect(started,).toContain(DEAD_ADDRESSES[1],);
        expect(started,).toContain(DEAD_ADDRESSES[2],);
        expect(started,).toContain(DEAD_ADDRESSES[3],);
        expect(started,).toContain(LIVING_ADDRESS,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'gives up at its deadline when no address answers',
      fn: async () => {
        /**
         When the probe started.
         */
        const startedAt = Date.now();
        /**
         The address the probe answered, or the no-answer sentinel.
         */
        const found = await answeringAddressOfName({
          deadlineMs: NO_ANSWER_DEADLINE_MS,
          lookup: constantLookup({ addresses: DEAD_ADDRESSES, },),
          open: async function open(attempt: HostAddressAttempt,): Promise<void> {
            throw new Error(`no listener at ${attempt.address}`,);
          },
          plan: TEST_PLAN,
        },);
        /**
         Milliseconds the probe took.
         */
        const elapsed = Date.now() - startedAt;
        expect(found,).toBe(NO_HOST_ADDRESS_ANSWERED,);
        expect(elapsed,).toBeGreaterThanOrEqual(NO_ANSWER_DEADLINE_MS - TIMER_SLACK_MS,);
        expect(elapsed,).toBeLessThanOrEqual(NO_ANSWER_MOST_WAIT_MS,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'asks the name again and uses the address a later answer gives',
      fn: async () => {
        /**
         Number of times the name was asked.
         */
        const asked = { count: 0, };
        /**
         When the probe started.
         */
        const startedAt = Date.now();
        /**
         The address the probe answered.
         */
        const found = await answeringAddressOfName({
          deadlineMs: 3_000,
          lookup: async function lookup(): Promise<readonly string[]> {
            asked.count += 1;
            return (asked.count === 1) ? DEAD_ADDRESSES.slice(
              0,
              1,
            ) : [LIVING_ADDRESS,];
          },
          open: async function open(attempt: HostAddressAttempt,): Promise<void> {
            if (attempt.address === LIVING_ADDRESS)
              return;
            throw new Error(`no listener at ${attempt.address}`,);
          },
          plan: TEST_PLAN,
        },);
        /**
         Milliseconds the probe took.
         */
        const elapsed = Date.now() - startedAt;
        expect(found,).toBe(LIVING_ADDRESS,);
        expect(asked.count,).toBeGreaterThanOrEqual(2,);
        expect(elapsed,).toBeLessThanOrEqual(RE_ASK_MOST_WAIT_MS,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'hands on no address that is valid only together with a network card',
      fn: async () => {
        /**
         Addresses a connection was opened to.
         */
        const opened: string[] = [];
        /**
         What the wave answered for a name with an address of one card and one other address.
         */
        const answer = await answeringAddressOfName({
          deadlineMs: 5_000,
          lookup: constantLookup({
            addresses: [
              'fe80::1',
              'febf::2',
              LIVING_ADDRESS,
            ],
          },),
          open: async function open(attempt: HostAddressAttempt,): Promise<void> {
            opened.push(attempt.address,);
            await Promise.resolve();
          },
          plan: TEST_PLAN,
        },);
        expect(answer,).toBe(LIVING_ADDRESS,);
        expect(opened,).toEqual([LIVING_ADDRESS,],);
        /**
         What it answered for a name with nothing but an address of one card.
         */
        const alone = await answeringAddressOfName({
          deadlineMs: 5_000,
          lookup: constantLookup({ addresses: ['fe80::1',], },),
          open: async function open(): Promise<void> {
            await Promise.resolve();
          },
          plan: TEST_PLAN,
        },);
        expect(String(alone,),).toContain('goes to ssh as it is today',);
      },
    },),
    it({
      name: 'asks the resolver for both address families of a name',
      fn: async () => {
        /**
         Address families the resolver was asked for.
         */
        const asked = new Set<typeof ADDRESS_FAMILY_IPV4 | typeof ADDRESS_FAMILY_IPV6>();
        /**
         Addresses the name answers.
         */
        const addresses = await lookupHostAddresses({
          hostname: 'localhost',
          lookup: async function lookup(_hostname: string, options: { readonly family?: typeof ADDRESS_FAMILY_IPV4 | typeof ADDRESS_FAMILY_IPV6 },) {
            if (options.family !== undefined) asked.add(options.family,);
            return (options.family === ADDRESS_FAMILY_IPV6) ? [{ address: '::1', },] : [{ address: '127.0.0.1', },];
          },
        },);
        expect(addresses,).toContain('127.0.0.1',);
        expect(addresses,).toContain('::1',);
        expect(asked.has(ADDRESS_FAMILY_IPV4,),).toBe(true,);
        expect(asked.has(ADDRESS_FAMILY_IPV6,),).toBe(true,);
      },
      timeout: 30_000,
    },),
  ],
},);
