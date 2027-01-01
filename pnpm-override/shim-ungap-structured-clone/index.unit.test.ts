/**
 Runtime behavior of the structured-clone shim: its export is the runtime's own `structuredClone`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import shimStructuredClone from './index.cjs';

await describe({
  name: 'runtime export',
  children: [
    it({
      name: 'is the platform structuredClone itself',
      fn: async () => {
        expect(shimStructuredClone,).toBe(globalThis.structuredClone,);
      },
    },),
    it({
      name: 'clones a nested object into one that is equal and shares none of its objects',
      fn: async () => {
        /**
         Object nesting an array, a plain object, a date and a map.
         */
        const original = {
          list: [1, { name: 'two', },],
          when: new Date(0,),
          byName: new Map([['first', { deep: true, },],],),
        };
        /**
         Clone made through the shim.
         */
        const copy = shimStructuredClone(original,);
        expect(copy,).toEqual(original,);
        expect(copy,).not.toBe(original,);
        expect(copy.list,).not.toBe(original.list,);
        expect(copy.list[1],).not.toBe(original.list[1],);
        expect(copy.when,).not.toBe(original.when,);
        expect(copy.byName,).not.toBe(original.byName,);
        expect(copy.byName.get('first',),).not.toBe(original.byName.get('first',),);
      },
    },),
  ],
},);
