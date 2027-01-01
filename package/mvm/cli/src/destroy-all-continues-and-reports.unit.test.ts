/**
 What `mvm destroy --all --prefix` does when one machine's destroy fails or one
 provider's listing cannot be read: it ends the machines it can, then fails naming
 each machine that may still stand and any listing it could not read.

 The backends here are stand-ins: no provider or machine exists anywhere.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type Backend,
  IncompleteListingError,
  runDestroy,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Builds a backend carrying only the two operations these cases drive.

 @param destroy - operation ending one named machine

 @param list - operation listing the backend's machines

 @returns backend the destroy command can drive

 @example
 ```ts
 const backend = standInBackend({ destroy, list });
 ```
 */
function standInBackend({
  destroy,
  list,
}: {
  readonly destroy: Backend['destroy'];
  readonly list: Backend['list'];
},): Backend {
  return {
    destroy,
    list,
  } as unknown as Backend;
}

/**
 Awaits an operation expected to fail and returns its message.

 @param operation - call expected to reject

 @returns the failure's text

 @throws Error when the call does not fail

 @example
 ```ts
 const message = await errorFrom(() => runDestroy({ args, backend }));
 ```
 */
async function errorFrom(operation: () => Promise<void>,): Promise<string> {
  try {
    await operation();
  }
  catch (error: unknown) {
    return caughtValueText(error,);
  }
  throw new Error('expected the call to fail',);
}

//endregion Fixtures

await describe({
  name: 'destroy --all continues past a failure and reports what may stand',
  concurrency: 1,
  children: [
    it({
      name: 'ends the other machines when one destroy fails, and names every machine that may still stand with the provider\'s words',
      fn: async () => {
        /**
         Machine names whose destroy was asked for.
         */
        const attempted: string[] = [];
        /**
         Backend whose first and third destroy fail.
         */
        const backend = standInBackend({
          destroy: async function destroy({ word, },) {
            attempted.push(word,);
            if (word === 'mvm-yd-01')
              throw new Error('Hetzner action 70 failed: the stand-in says the delete action failed',);
            if (word === 'mvm-yd-03')
              throw new Error('Hetzner action 71 failed: another provider sentence',);
          },
          list: async function list() {
            return [
              { name: 'mvm-yd-01', state: 'running', },
              { name: 'mvm-yd-02', state: 'running', },
              { name: 'mvm-yd-03', state: 'running', },
            ];
          },
        },);

        const message = await errorFrom(() => runDestroy({
          args: {
            all: true,
            cmd: 'destroy',
            prefix: 'yd-',
          },
          backend,
        },),);

        expect(attempted,).toStrictEqual([
          'mvm-yd-01',
          'mvm-yd-02',
          'mvm-yd-03',
        ],);
        expect(message,).toContain('mvm-yd-01',);
        expect(message,).toContain('the stand-in says the delete action failed',);
        expect(message,).toContain('mvm-yd-03',);
        expect(message,).toContain('another provider sentence',);
        expect(message,).not.toContain('mvm-yd-02',);
      },
    },),

    it({
      name: 'ends the machines it could list when one provider\'s listing fails, then names the missing listing',
      fn: async () => {
        /**
         Machine names whose destroy was asked for.
         */
        const attempted: string[] = [];
        /**
         Backend whose listing carried two rounds' machines before one provider failed.
         */
        const backend = standInBackend({
          destroy: async function destroy({ word, },) {
            attempted.push(word,);
          },
          list: async function list() {
            throw new IncompleteListingError({
              machines: [
                { name: 'mvm-yd-01', state: 'running', },
                { name: 'mvm-yz-02', state: 'running', },
              ],
              unavailable: 'Mac (utm)',
            },);
          },
        },);

        const message = await errorFrom(() => runDestroy({
          args: {
            all: true,
            cmd: 'destroy',
            prefix: 'yd-',
          },
          backend,
        },),);

        expect(attempted,).toStrictEqual(['mvm-yd-01',],);
        expect(message,).toContain('Mac (utm)',);
        expect(message,).toContain('may still stand',);
      },
    },),

    it({
      name: 'fails when a prefix matches nothing and a listing was incomplete',
      fn: async () => {
        /**
         Machine names whose destroy was asked for.
         */
        const attempted: string[] = [];
        /**
         Backend whose incomplete listing holds another round's machine only.
         */
        const backend = standInBackend({
          destroy: async function destroy({ word, },) {
            attempted.push(word,);
          },
          list: async function list() {
            throw new IncompleteListingError({
              machines: [{ name: 'mvm-yz-02', state: 'running', },],
              unavailable: 'Mac (utm)',
            },);
          },
        },);

        const message = await errorFrom(() => runDestroy({
          args: {
            all: true,
            cmd: 'destroy',
            prefix: 'yd-',
          },
          backend,
        },),);

        expect(attempted,).toStrictEqual([],);
        expect(message,).toContain('Mac (utm)',);
      },
    },),
  ],
},);
