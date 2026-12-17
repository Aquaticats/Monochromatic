/**
 Shape validation and fill-in selection tests for keys that name inherited
 object properties.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  parseDecryptedValues,
  selectFillInValues,
} from '../dist/final/node/testing.mjs';

await describe({
  name: 'store shape keys',
  children: [
    it({
      name: 'keeps a __proto__ store key as an own property without changing Object.prototype',
      fn: async () => {
        const store = parseDecryptedValues({
          content: '{"__proto__":"stored","A":"value"}',
          path: '/unused/store.json',
        },);

        expect(Object.getPrototypeOf(store,),).toBeNull();
        expect(Object.hasOwn(store, '__proto__',),).toBe(true,);
        expect(Reflect.get(
          store,
          '__proto__',
        ),).toBe('stored',);
        expect(store.A,).toBe('value',);
        expect(Reflect.get(
          {},
          'stored',
        ),).toBeUndefined();
      },
    },),

    it({
      name: 'keeps a requested __proto__ fill-in as an own property',
      fn: async () => {
        const values = selectFillInValues({
          keys: ['__proto__',],
          env: {},
          store: Object.fromEntries([[
            '__proto__',
            'stored',
          ],]),
        },);

        expect(Object.getPrototypeOf(values,),).toBeNull();
        expect(Object.hasOwn(values, '__proto__',),).toBe(true,);
        expect(Reflect.get(
          values,
          '__proto__',
        ),).toBe('stored',);
      },
    },),
  ],
},);
