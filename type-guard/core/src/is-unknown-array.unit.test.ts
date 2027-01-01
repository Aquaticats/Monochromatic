/**
 `isUnknownArray` accepts every array and nothing else, narrowing to a read-only
 view.

 The copies it replaces were spelled `Array.isArray(value)`, so the suite pins
 the accepted set (empty, populated and nested arrays) and the rejected
 set (`null`, records, strings, numbers, booleans, functions, sets, maps and
 typed arrays), then checks that the narrowed value is `readonly unknown[]`.
 */
import {
  describe,
  expect,
  expectTypeOf,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isUnknownArray, } from '../dist/final/neutral/index.mjs';

//region Fixtures

/**
 Accepted values, each paired with the name the assertion reports.
 */
const acceptedValues: readonly { readonly name: string; readonly value: unknown }[] = [
  {
    name: 'an empty array',
    value: [],
  },
  {
    name: 'an array of numbers',
    value: [1, 2,],
  },
  {
    name: 'an array of mixed values',
    value: [
      1,
      'two',
      null,
      { three: 3, },
      [4,],
    ],
  },
];

/**
 Rejected values, each paired with the name the assertion reports.
 */
const rejectedValues: readonly { readonly name: string; readonly value: unknown }[] = [
  {
    name: 'null',
    value: null,
  },
  {
    name: 'undefined',
    value: undefined,
  },
  {
    name: 'an empty record',
    value: {},
  },
  {
    name: 'a record holding an array field',
    value: { items: [1,], },
  },
  {
    name: 'a string',
    value: 'array',
  },
  {
    name: 'an empty string',
    value: '',
  },
  {
    name: 'a number',
    value: 0,
  },
  {
    name: 'a boolean',
    value: false,
  },
  {
    name: 'a bigint',
    value: 0n,
  },
  {
    name: 'a symbol',
    value: Symbol('symbol value used by the rejection fixture',),
  },
  {
    name: 'a function',
    value: function declaredFunction(): readonly unknown[] {
      return [];
    },
  },
  {
    name: 'a Set',
    value: new Set([1,],),
  },
  {
    name: 'a Map',
    value: new Map(),
  },
  {
    name: 'an Int32Array, which Array.isArray refuses',
    value: new Int32Array(1,),
  },
];

//endregion Fixtures

await describe({
  name: isUnknownArray.name,
  children: [
    //region Accepted values

    ...acceptedValues.map(function acceptedCase(fixture,) {
      return it({
        name: `accepts ${fixture.name}`,
        fn: async () => {
          expect(isUnknownArray(fixture.value,),).toBe(true,);
        },
      },);
    },),

    //endregion Accepted values

    //region Rejected values

    ...rejectedValues.map(function rejectedCase(fixture,) {
      return it({
        name: `rejects ${fixture.name}`,
        fn: async () => {
          expect(isUnknownArray(fixture.value,),).toBe(false,);
        },
      },);
    },),

    //endregion Rejected values

    //region Narrowing

    it({
      name: 'narrows an unknown value so its elements are readable as readonly unknown[]',
      fn: async () => {
        /**
         Value as a caller holds it before the guard runs.
         */
        const value: unknown = ['first', 'second',];
        if (!isUnknownArray(value,))
          throw new Error('the fixture is an array',);
        expect(value[0],).toBe('first',);
        expect(value.length,).toBe(2,);
        expectTypeOf(value,).toEqualTypeOf<readonly unknown[]>();
      },
    },),

    //endregion Narrowing
  ],
},);
