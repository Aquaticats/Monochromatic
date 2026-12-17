/**
 Tests for `expect` matchers.
 
 @module
 */

/* oxlint-disable no-restricted-syntax/no-regex -- this file tests `.toMatch` and `.toThrow` with regex inputs; every test that exercises the regex branch must construct a regex literal. The regex sites here ARE the test fixtures. */

import { spy, } from 'sinon';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expect, } from '@monochromatic-dev/test-harness-core-expect';

/**
 Predicate fixture for `toSatisfyAll` tests: true only for odd numbers. Uses an
 early return so the type guard and the modulo check never mix operators in one
 expression.
 
 @param value - candidate array element of unknown type
 
 @returns whether value is an odd number
 
 @example
 ```ts
 expect([1, 3, 5]).toSatisfyAll(isOddNumber);
 ```
 */
function isOddNumber(value: unknown,): boolean {
  if ((typeof value) !== 'number') {
    return false;
  }
  return (value % 2) === 1;
}

/**
 Creates a rejected promise whose rejection reason is preserved exactly as given.

 @param reason - Arbitrary rejection value the matcher under test must preserve.

 @returns promise rejected with exactly `reason`.

 @example
 ```ts
 await rejectionOf(undefined);
 ```
 */
function rejectionOf(reason: unknown,): Promise<never> {
  // oxlint-disable-next-line eslint/prefer-promise-reject-errors, typescript/prefer-promise-reject-errors -- The rejection reason is the value under test and may be any value; the matcher must preserve its identity.
  return Promise.reject(reason,);
}

await describe({
  // oxlint-disable-next-line no-restricted-syntax/prefer-describe-function-ref-name -- harness self-test; the function under test IS the local binding, so `expect.name` is circular
  name: 'expect',
  children: [
    //region toBe (strict equality)

    it({
      name: 'toBe passes for identical primitives',
      fn: async () => {
        expect(1,).toBe(1,);
        expect('hello',).toBe('hello',);
        expect(true,).toBe(true,);
        expect(null,).toBe(null,);
        expect(undefined,).toBe(undefined,);
      },
    },),

    it({
      name: 'toBe fails for different object references',
      fails: true,
      fn: async () => {
        const a = { x: 1, };
        const b = { x: 1, };
        expect(a,).toBe(b,);
      },
    },),

    it({
      name: 'toBe passes for same object reference',
      fn: async () => {
        const obj = { x: 1, };
        expect(obj,).toBe(obj,);
      },
    },),

    //endregion toBe (strict equality)

    //region toEqual (deep equality)

    it({
      name: 'toEqual passes for deep-equal objects',
      fn: async () => {
        expect({ a: 1, b: [2, 3,], },).toEqual({ a: 1, b: [2, 3,], },);
      },
    },),

    it({
      name: 'toEqual passes for nested structures',
      fn: async () => {
        expect({ a: { b: { c: 1, }, }, },).toEqual({ a: { b: { c: 1, }, }, },);
      },
    },),

    //endregion toEqual (deep equality)

    //region toContain

    it({
      name: 'toContain passes for array element',
      fn: async () => {
        expect([1, 2, 3,],).toContain(2,);
      },
    },),

    it({
      name: 'toContain passes for substring',
      fn: async () => {
        expect('hello world',).toContain('world',);
      },
    },),

    //endregion toContain

    //region toThrow

    it({
      name: 'toThrow passes for throwing function',
      fn: async () => {
        expect(() => {
          throw new Error('boom',);
        },)
          .toThrow();
      },
    },),

    it({
      name: 'toThrow matches error message',
      fn: async () => {
        expect(() => {
          throw new Error('specific error',);
        },)
          .toThrow('specific error',);
      },
    },),

    it({
      name: 'toThrow matches error class',
      fn: async () => {
        expect(() => {
          throw new TypeError('type issue',);
        },)
          .toThrow(TypeError,);
      },
    },),

    it({
      name: 'toThrow matches regex',
      fn: async () => {
        expect(() => {
          throw new Error('something went wrong',);
        },)
          .toThrow(/went wrong/u,);
      },
    },),

    //endregion toThrow

    //region Numeric comparisons

    it({
      name: 'toBeGreaterThan works',
      fn: async () => {
        expect(5,).toBeGreaterThan(3,);
      },
    },),

    it({
      name: 'toBeGreaterThanOrEqual works',
      fn: async () => {
        expect(5,).toBeGreaterThanOrEqual(5,);
        expect(6,).toBeGreaterThanOrEqual(5,);
      },
    },),

    it({
      name: 'toBeLessThan works',
      fn: async () => {
        expect(3,).toBeLessThan(5,);
      },
    },),

    it({
      name: 'toBeLessThanOrEqual works',
      fn: async () => {
        expect(5,).toBeLessThanOrEqual(5,);
        expect(4,).toBeLessThanOrEqual(5,);
      },
    },),

    it({
      name: 'toBeCloseTo works with default precision',
      fn: async () => {
        expect(0.1 + 0.2,).toBeCloseTo(0.3,);
      },
    },),

    it({
      name: 'toBeCloseTo works with custom precision',
      fn: async () => {
        expect(1.005,).toBeCloseTo(1, 0,);
        expect(1.005,).toBeCloseTo(1.01, 1,);
      },
    },),

    it({
      name: 'toBeCloseTo fails exactly on the tolerance boundary like Vitest',
      fails: true,
      fn: async () => {
        expect(1.5,).toBeCloseTo(1, 0,);
      },
    },),

    it({
      name: 'toBeCloseTo passes just inside the tolerance boundary',
      fn: async () => {
        expect(1.4,).toBeCloseTo(1, 0,);
      },
    },),

    //endregion Numeric comparisons

    //region Type checks

    it({
      name: 'toBeUndefined works',
      fn: async () => {
        expect(undefined,).toBeUndefined();
      },
    },),

    it({
      name: 'toBeNull works',
      fn: async () => {
        expect(null,).toBeNull();
      },
    },),

    it({
      name: 'toBeTruthy works',
      fn: async () => {
        expect(1,).toBeTruthy();
        expect('yes',).toBeTruthy();
        expect({},).toBeTruthy();
      },
    },),

    it({
      name: 'toBeFalsy works',
      fn: async () => {
        expect(0,).toBeFalsy();
        expect('',).toBeFalsy();
        expect(null,).toBeFalsy();
        expect(undefined,).toBeFalsy();
      },
    },),

    it({
      name: 'toBeInstanceOf works',
      fn: async () => {
        expect(new Error('test',),).toBeInstanceOf(Error,);
        expect(new TypeError('test',),).toBeInstanceOf(Error,);
      },
    },),

    it({
      name: 'toBeDefined works',
      fn: async () => {
        expect(1,).toBeDefined();
        expect('hello',).toBeDefined();
        expect(null,).toBeDefined();
      },
    },),

    it({
      name: 'toBeDefined fails for undefined',
      fails: true,
      fn: async () => {
        expect(undefined,).toBeDefined();
      },
    },),

    it({
      name: 'toBeNaN works',
      fn: async () => {
        expect(Number.NaN,).toBeNaN();
      },
    },),

    it({
      name: 'toBeNaN fails for numbers',
      fails: true,
      fn: async () => {
        expect(42,).toBeNaN();
      },
    },),

    //endregion Type checks

    //region Collection matchers

    it({
      name: 'toHaveLength works',
      fn: async () => {
        expect([1, 2, 3,],).toHaveLength(3,);
        expect('hello',).toHaveLength(5,);
      },
    },),

    it({
      name: 'toHaveProperty works without value',
      fn: async () => {
        expect({ a: 1, },).toHaveProperty('a',);
      },
    },),

    it({
      name: 'toHaveProperty works with value',
      fn: async () => {
        expect({ a: 1, },).toHaveProperty('a', 1,);
      },
    },),

    it({
      name: 'toHaveProperty fails when an explicit undefined value meets a present value',
      fails: true,
      fn: async () => {
        expect({ a: 1, },).toHaveProperty('a', undefined,);
      },
    },),

    it({
      name: 'toHaveProperty passes when an explicit undefined value matches an undefined property',
      fn: async () => {
        expect({ a: undefined, },).toHaveProperty('a', undefined,);
      },
    },),

    it({
      name: 'toMatch works with regex',
      fn: async () => {
        expect('hello world',).toMatch(/world/u,);
      },
    },),

    it({
      name: 'toMatch works with string',
      fn: async () => {
        expect('hello world',).toMatch('world',);
      },
    },),

    it({
      name: 'toMatchObject works',
      fn: async () => {
        expect({ a: 1, b: 2, c: 3, },).toMatchObject({ a: 1, b: 2, },);
      },
    },),

    //endregion Collection matchers

    //region sinon matchers

    it({
      name: 'toHaveBeenCalledWith fails when the call has extra trailing arguments',
      fails: true,
      fn: async () => {
        const spyFn = spy();
        spyFn(1, 2,);
        expect(spyFn,).toHaveBeenCalledWith(1,);
      },
    },),

    it({
      name: 'toHaveBeenCalledWith passes when the call arguments match exactly',
      fn: async () => {
        const spyFn = spy();
        spyFn(1, 2,);
        expect(spyFn,).toHaveBeenCalledWith(1, 2,);
      },
    },),

    it({
      name: 'toHaveBeenCalledWith keeps asymmetric matcher support with exact arity',
      fn: async () => {
        const spyFn = spy();
        spyFn('hello world', { id: 1, },);
        expect(spyFn,).toHaveBeenCalledWith(
          expect.stringContaining('hello',),
          expect.objectContaining({ id: 1, },),
        );
      },
    },),

    //endregion sinon matchers

    //region not (negation)

    it({
      name: 'not.toBe works',
      fn: async () => {
        expect(1,).not.toBe(2,);
      },
    },),

    it({
      name: 'not.toBeUndefined works',
      fn: async () => {
        expect(1,).not.toBeUndefined();
      },
    },),

    it({
      name: 'not.toContain works',
      fn: async () => {
        expect([1, 2, 3,],).not.toContain(4,);
      },
    },),

    //endregion not (negation)

    //region rejects

    it({
      name: 'rejects.toThrow passes for rejected promise (no args)',
      fn: async () => {
        await expect(
          Promise.reject(new Error('boom',),),
        ).rejects.toThrow();
      },
    },),

    it({
      name: 'rejects.toThrow matches error message string',
      fn: async () => {
        await expect(
          Promise.reject(new Error('specific failure',),),
        ).rejects.toThrow(
          'specific',
        );
      },
    },),

    it({
      name: 'rejects.toThrow matches regex',
      fn: async () => {
        await expect(
          Promise.reject(new Error('code 42 failed',),),
        ).rejects.toThrow(
          /code \d+ failed/u,
        );
      },
    },),

    it({
      name: 'rejects.toThrow matches error class',
      fn: async () => {
        await expect(
          Promise.reject(new TypeError('bad type',),),
        ).rejects.toThrow(
          TypeError,
        );
      },
    },),

    it({
      name: 'rejects.toThrow fails on message mismatch',
      fails: true,
      fn: async () => {
        await expect(
          Promise.reject(new Error('actual message',),),
        ).rejects.toThrow(
          'completely different',
        );
      },
    },),

    it({
      name: 'rejects.toThrow fails when promise resolves',
      fails: true,
      fn: async () => {
        await expect(Promise.resolve('ok',),).rejects.toThrow();
      },
    },),

    it({
      name: 'rejects.toBeInstanceOf works',
      fn: async () => {
        await expect(
          Promise.reject(new TypeError('x',),),
        ).rejects.toBeInstanceOf(
          TypeError,
        );
      },
    },),

    it({
      name: 'rejects.toHaveProperty checks error properties',
      fn: async () => {
        await expect(
          Promise.reject(new Error('msg',),),
        ).rejects.toHaveProperty(
          'message',
          'msg',
        );
      },
    },),

    it({
      name: 'rejects.toBe keeps an ordinary Error and undefined rejection reasons by identity',
      fn: async () => {
        /**
         Ordinary Error rejection reason identity to preserve.
         */
        const error = new Error('ordinary',);
        await expect(rejectionOf(error,),).rejects.toBe(error,);
        await expect(rejectionOf(undefined,),).rejects.toBe(undefined,);
      },
    },),

    it({
      name: 'rejects.toBe keeps a rejected Promise object as the rejection reason',
      fn: async () => {
        /**
         Thenable rejection reason whose adoption would replace it with its fulfillment value.
         */
        const reason = Promise.resolve('adopted fixture value',);
        await expect(rejectionOf(reason,),).rejects.toBe(reason,);
      },
    },),

    it({
      name: 'rejects.toBe keeps a revoked proxy rejection reason',
      fn: async () => {
        /**
         Revocable proxy whose identity a native rejected promise preserves.
         */
        const { proxy, revoke, } = Proxy.revocable({}, {},);
        revoke();
        await expect(rejectionOf(proxy,),).rejects.toBe(proxy,);
      },
    },),

    it({
      name: 'rejects.toBe keeps a thenable rejection reason without reading its then property',
      fn: async () => {
        /**
         How many times Promise resolution read the rejection reason's then property.
         */
        let thenReads = 0;
        /**
         Rejection reason that records any protocol access by Promise resolution.
         */
        const reason = {
          // oxlint-disable-next-line unicorn/no-thenable -- The rejection reason is deliberately a thenable so the matcher must not adopt it or read its then property.
          get then(): undefined {
            thenReads += 1;
            return undefined;
          },
        };
        await expect(rejectionOf(reason,),).rejects.toBe(reason,);
        expect(thenReads,).toBe(0,);
      },
    },),

    //endregion rejects

    //region resolves

    it({
      name: 'resolves.toBe works for resolved value',
      fn: async () => {
        await expect(Promise.resolve(42,),).resolves.toBe(42,);
      },
    },),

    it({
      name: 'resolves.toEqual works for deep equality',
      fn: async () => {
        await expect(Promise.resolve({ a: 1, },),).resolves.toEqual({ a: 1, },);
      },
    },),

    it({
      name: 'resolves.toContain works for substrings',
      fn: async () => {
        await expect(Promise.resolve('hello world',),).resolves.toContain('world',);
      },
    },),

    it({
      name: 'resolves refuses a non-promise instead of asserting on the raw value',
      fn: async () => {
        let thrown: unknown;
        try {
          await expect(5,).resolves.toBe(5,);
        }
        catch (error) {
          thrown = error;
        }
        expect(thrown,).toBeInstanceOf(TypeError,);
        expect((thrown as Error).message,).toContain('requires a promise',);
      },
    },),

    it({
      name: 'rejects refuses a non-promise instead of reporting a resolved promise',
      fn: async () => {
        let thrown: unknown;
        try {
          await expect(5,).rejects.toBe(5,);
        }
        catch (error) {
          thrown = error;
        }
        expect(thrown,).toBeInstanceOf(TypeError,);
        expect((thrown as Error).message,).toContain('requires a promise',);
      },
    },),
    //endregion resolves

    //region async matcher surface

    it({
      name: 'rejects and resolves expose every sync matcher method',
      fn: async () => {
        /**
         Sync matcher names: the full `MatcherSet` surface, since `.not` reuses the same builders.
         */
        const syncMatcherNames = Object.keys(expect(1,).not,)
          .toSorted();
        /**
         Async matcher names must match, or a matcher omitted from the shared key list would be missing on these accessors.
         */
        expect(
          Object.keys(expect(1,).rejects,)
            .toSorted(),
        ).toEqual(syncMatcherNames,);
        expect(
          Object.keys(expect(1,).resolves,)
            .toSorted(),
        ).toEqual(syncMatcherNames,);
      },
    },),

    //endregion async matcher surface
  ],
},);

/* oxlint-enable no-restricted-syntax/no-regex */

await describe({
  name: 'collection matchers',
  children: [
    //region toAllBe (strict, all equal)

    it({
      name: 'toAllBe passes when every element strictly equals the first',
      fn: async () => {
        expect(['/repo', '/repo', '/repo',],).toAllBe();
        expect([1, 1, 1, 1,],).toAllBe();
      },
    },),

    it({
      name: 'toAllBe fails when one element diverges',
      fails: true,
      fn: async () => {
        expect(['/repo', '/repo', '/other',],).toAllBe();
      },
    },),

    it({
      name: 'toAllBe fails for NaN like toBe (=== semantics)',
      fails: true,
      fn: async () => {
        expect([Number.NaN, Number.NaN,],).toAllBe();
      },
    },),

    it({
      name: 'toAllBe fails for structurally-equal distinct object references',
      fails: true,
      fn: async () => {
        expect([{ x: 1, }, { x: 1, },],).toAllBe();
      },
    },),

    it({
      name: 'not.toAllBe passes when an element diverges',
      fn: async () => {
        expect(['/repo', '/repo', '/other',],).not.toAllBe();
      },
    },),

    it({
      name: 'not.toAllBe fails when every element is equal',
      fails: true,
      fn: async () => {
        expect(['/repo', '/repo',],).not.toAllBe();
      },
    },),

    it({
      name: 'toAllBe throws on a non-array actual',
      fails: true,
      fn: async () => {
        expect('/repo',).toAllBe();
      },
    },),

    it({
      name: 'toAllBe throws on fewer than two values',
      fails: true,
      fn: async () => {
        expect(['/repo',],).toAllBe();
      },
    },),

    //endregion toAllBe (strict, all equal)

    //region toAllEqual (deep, all equal)

    it({
      name: 'toAllEqual passes for structurally-equal distinct references',
      fn: async () => {
        expect([{ x: 1, }, { x: 1, }, { x: 1, },],).toAllEqual();
        expect([[1, 2,], [1, 2,],],).toAllEqual();
      },
    },),

    it({
      name: 'toAllEqual fails when one element differs deeply',
      fails: true,
      fn: async () => {
        expect([{ x: 1, }, { x: 2, },],).toAllEqual();
      },
    },),

    it({
      name: 'not.toAllEqual passes when an element differs deeply',
      fn: async () => {
        expect([{ x: 1, }, { x: 2, },],).not.toAllEqual();
      },
    },),

    it({
      name: 'toAllEqual throws on fewer than two values',
      fails: true,
      fn: async () => {
        expect([{ x: 1, },],).toAllEqual();
      },
    },),

    //endregion toAllEqual (deep, all equal)

    //region toSatisfyAll (predicate over every element)

    it({
      name: 'toSatisfyAll passes when the predicate holds for every element',
      fn: async () => {
        expect([1, 3, 5, 7,],).toSatisfyAll(isOddNumber,);
      },
    },),

    it({
      name: 'toSatisfyAll passes vacuously for an empty array',
      fn: async () => {
        expect([],).toSatisfyAll(() => false,);
      },
    },),

    it({
      name: 'toSatisfyAll fails when one element breaks the predicate',
      fails: true,
      fn: async () => {
        expect([1, 3, 4, 7,],).toSatisfyAll(isOddNumber,);
      },
    },),

    it({
      name: 'not.toSatisfyAll passes when one element breaks the predicate',
      fn: async () => {
        expect([1, 3, 4, 7,],).not.toSatisfyAll(isOddNumber,);
      },
    },),

    it({
      name: 'toSatisfyAll throws on a non-function predicate',
      fails: true,
      fn: async () => {
        expect([1, 2,],)
          .toSatisfyAll('not a function' as unknown as (value: unknown,) => boolean,);
      },
    },),

    //endregion toSatisfyAll (predicate over every element)

    //region async wrapping

    it({
      name: 'resolves.toAllBe works for a resolved array',
      fn: async () => {
        await expect(Promise.resolve(['/repo', '/repo',],),).resolves.toAllBe();
      },
    },),

    //endregion async wrapping
  ],
},);
