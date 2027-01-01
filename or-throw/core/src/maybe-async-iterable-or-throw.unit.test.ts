/**
 Tests for `maybeAsyncIterableOrThrow`.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { maybeAsyncIterableOrThrow, } from '@monochromatic-dev/or-throw-core';

await describe({
  name: maybeAsyncIterableOrThrow.name,
  children: [
    it({
      name: 'returns sync-iterable values unchanged',
      fn: async () => {
        expect(maybeAsyncIterableOrThrow('abc',),).toBe('abc',);
        const arr = [1, 2,];
        expect(maybeAsyncIterableOrThrow(arr,),).toBe(arr,);
        const set = new Set();
        expect(maybeAsyncIterableOrThrow(set,),).toBe(set,);
      },
    },),

    it({
      name: 'returns async-iterable values unchanged',
      fn: async () => {
        const gen = (async function* yieldOne() {
          yield 1;
        })();
        expect(maybeAsyncIterableOrThrow(gen,),).toBe(gen,);
      },
    },),

    it({
      name: 'returns functions carrying either protocol symbol unchanged',
      fn: async () => {
        const syncCallable = Object.assign(
          function syncCallable() {},
          {
            *[Symbol.iterator]() {
              yield 1;
            },
          },
        );
        const asyncCallable = Object.assign(
          function asyncCallable() {},
          {
            async *[Symbol.asyncIterator]() {
              yield 1;
            },
          },
        );
        expect(maybeAsyncIterableOrThrow(syncCallable,),).toBe(syncCallable,);
        expect(maybeAsyncIterableOrThrow(asyncCallable,),).toBe(asyncCallable,);
      },
    },),

    it({
      name: 'throws on a plain function without either protocol symbol',
      fn: async () => {
        expect(() => maybeAsyncIterableOrThrow(function plainFunction() {},)).toThrow(
          'iterable',
        );
      },
    },),

    it({
      name: 'throws when protocol symbols are present but not callable',
      fn: async () => {
        expect(() => maybeAsyncIterableOrThrow({ [Symbol.iterator]: 42, },),).toThrow('iterable',);
        expect(() => maybeAsyncIterableOrThrow({ [Symbol.asyncIterator]: 42, },),).toThrow(
          'iterable',
        );
        expect(() => maybeAsyncIterableOrThrow({
          [Symbol.iterator]: 42,
          [Symbol.asyncIterator]: null,
        },),).toThrow('iterable',);
      },
    },),

    it({
      name: 'accepts a callable async protocol when the sync symbol is not callable',
      fn: async () => {
        const asyncIterable = {
          [Symbol.iterator]: 42,
          async *[Symbol.asyncIterator]() {
            yield 1;
          },
        };
        expect(maybeAsyncIterableOrThrow(asyncIterable,),).toBe(asyncIterable,);
      },
    },),

    it({
      name: 'throws on values that implement neither protocol',
      fn: async () => {
        expect(() => maybeAsyncIterableOrThrow(42,)).toThrow('iterable',);
        expect(() => maybeAsyncIterableOrThrow(null,)).toThrow('iterable',);
        expect(() => maybeAsyncIterableOrThrow(undefined,)).toThrow('iterable',);
        expect(() => maybeAsyncIterableOrThrow({ a: 1, },)).toThrow('iterable',);
      },
    },),
  ],
},);
