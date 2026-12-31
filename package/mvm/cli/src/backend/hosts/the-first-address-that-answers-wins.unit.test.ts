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
  type HostAddress,
  type HostAddressAttempt,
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
 Addresses that never answer in this file, all loopback addresses of this
 computer.
 */
const DEAD_ADDRESSES: readonly HostAddress[] = [
  { address: '127.0.0.2', family: 4, },
  { address: '127.0.0.3', family: 4, },
  { address: '127.0.0.4', family: 4, },
  { address: '127.0.0.5', family: 4, },
];

/**
Loopback address that answers in this file.
 */
const LIVING_ADDRESS: HostAddress = { address: '127.0.0.1', family: 4, };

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

 @param addresses - addresses the name has

 @returns the lookup

 @example
 ```ts
 const lookup = constantLookup([LIVING_ADDRESS]);
 ```
 */
function constantLookup({ addresses, }: { readonly addresses: readonly HostAddress[]; },): (
  hostname: string,
) => Promise<readonly HostAddress[]> {
  return async function lookup(): Promise<readonly HostAddress[]> {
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
          hostname: 'a-test-name',
          lookup: constantLookup({
            addresses: [
              ...DEAD_ADDRESSES,
              LIVING_ADDRESS,
            ],
          },),
          open: async function open(attempt: HostAddressAttempt,): Promise<void> {
            started.push(attempt.address,);
            if (attempt.address === LIVING_ADDRESS.address)
              return;
            await neverAnswers();
          },
          port: 2_222,
        },);
        /**
         Milliseconds the probe took.
         */
        const elapsed = Date.now() - startedAt;
        expect(found,).toBe(LIVING_ADDRESS.address,);
        expect(elapsed,).toBeLessThanOrEqual(LIVING_ANSWER_MOST_WAIT_MS,);
        expect(started,).toContain(DEAD_ADDRESSES[0]?.address,);
        expect(started,).toContain(DEAD_ADDRESSES[1]?.address,);
        expect(started,).toContain(DEAD_ADDRESSES[2]?.address,);
        expect(started,).toContain(DEAD_ADDRESSES[3]?.address,);
        expect(started,).toContain(LIVING_ADDRESS.address,);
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
          hostname: 'a-test-name',
          lookup: constantLookup({ addresses: DEAD_ADDRESSES, },),
          open: neverAnswers,
          port: 2_222,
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
          hostname: 'a-test-name',
          lookup: async function lookup(): Promise<readonly HostAddress[]> {
            asked.count += 1;
            return (asked.count === 1) ? DEAD_ADDRESSES.slice(
              0,
              1,
            ) : [LIVING_ADDRESS,];
          },
          open: async function open(attempt: HostAddressAttempt,): Promise<void> {
            if (attempt.address === LIVING_ADDRESS.address)
              return;
            throw new Error(`no listener at ${attempt.address}`,);
          },
          port: 2_222,
        },);
        /**
         Milliseconds the probe took.
         */
        const elapsed = Date.now() - startedAt;
        expect(found,).toBe(LIVING_ADDRESS.address,);
        expect(asked.count,).toBeGreaterThanOrEqual(2,);
        expect(elapsed,).toBeLessThanOrEqual(RE_ASK_MOST_WAIT_MS,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'finds this computer\'s loopback addresses for localhost',
      fn: async () => {
        /**
         Addresses the name answers.
         */
        const addresses = await lookupHostAddresses({ hostname: 'localhost', },);
        /**
         Address texts found.
         */
        const texts = addresses.map(function text(address,) {
          return address.address;
        },);
        expect(texts,).toContain('127.0.0.1',);
        expect(texts,).toContain('::1',);
      },
      timeout: 30_000,
    },),
  ],
},);
