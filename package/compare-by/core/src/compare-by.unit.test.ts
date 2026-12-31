import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { compareBy, } from '../dist/final/neutral/index.mjs';

/**
 One item with a name, a group and a size, for the comparator cases.
 */
type Item = {
  readonly group: string;
  readonly name: string;
  readonly size: number;
};

/**
 Builds one item.

 @param group - group text
 @param name - item name
 @param size - numeric size

 @returns the item
 */
function itemOf(group: string, name: string, size: number,): Item {
  return {
    group,
    name,
    size,
  };
}

await describe({
  name: compareBy.name,
  children: [
    //region Keys and direction

    it({
      name: 'applies numeric keys in order and answers zero on a full tie',
      fn: async () => {
        const compare = compareBy<Item>({
          keys: [
            { select: (item,) => item.size, },
            { select: (item,) => item.name.length, },
          ],
        },);
        const small = itemOf('a', 'aa', 1,);
        const smallSameLength = itemOf('b', 'bb', 1,);
        const large = itemOf('c', 'c', 2,);
        expect([large, smallSameLength, small,].toSorted(compare,),).toEqual([
          smallSameLength,
          small,
          large,
        ],);
        expect(compare(small, itemOf('z', 'zz', 1,),),).toBe(0,);
      },
    },),

    it({
      name: 'gives each key its own direction',
      fn: async () => {
        const compare = compareBy<Item>({
          keys: [
            {
              direction: 'descending',
              select: (item,) => item.name.length,
            },
            {
              select: (item,) => item.name,
              strings: 'locale',
            },
          ],
        },);
        const longest = itemOf('a', 'beta-long', 10,);
        const later = itemOf('a', 'gamma', 1,);
        const earlier = itemOf('a', 'alpha', 1,);
        expect([earlier, later, longest,].toSorted(compare,),).toEqual([
          longest,
          earlier,
          later,
        ],);
      },
    },),

    it({
      name: 'carries the label as its function name',
      fn: async () => {
        const comparator = compareBy<Item>({
          keys: [{ select: (item,) => item.size, },],
          label: 'bySize',
        },);
        expect(comparator.name,).toBe('bySize',);
        expect(compareBy<Item>({ keys: [{ select: (item,) => item.size, },], },).name,).toBe(
          'compareBy',
        );
      },
    },),

    //endregion Keys and direction

    //region String orders

    it({
      name: 'orders text by locale when locale is stated',
      fn: async () => {
        const compare = compareBy<Item>({
          keys: [{
            select: (item,) => item.name,
            strings: 'locale',
          },],
        },);
        const left = 'a';
        const right = 'b';
        expect(
          compare(itemOf('g', left, 0,), itemOf('g', right, 0,),),
        ).toBe(left.localeCompare(right,),);
      },
    },),

    it({
      name: 'orders text by UTF-16 code unit when code-unit is stated',
      fn: async () => {
        const compare = compareBy<Item>({
          keys: [{
            select: (item,) => item.name,
            strings: 'code-unit',
          },],
        },);
        const surrogate = '😀';
        const bmp = '\uE000';
        expect(compare(itemOf('g', surrogate, 0,), itemOf('g', bmp, 0,),),).toBeLessThan(0,);
        expect(compare(itemOf('g', bmp, 0,), itemOf('g', 'a', 0,),),).toBeGreaterThan(0,);
        expect(compare(itemOf('g', 'same', 0,), itemOf('g', 'same', 0,),),).toBe(0,);
        expect(compare(itemOf('g', 'a', 0,), itemOf('g', 'aa', 0,),),).toBeLessThan(0,);
      },
    },),

    it({
      name: 'orders text by code point when code-point is stated',
      fn: async () => {
        const compare = compareBy<Item>({
          keys: [{
            select: (item,) => item.name,
            strings: 'code-point',
          },],
        },);
        const surrogate = '😀';
        const bmp = '\uE000';
        expect(compare(itemOf('g', bmp, 0,), itemOf('g', surrogate, 0,),),).toBeLessThan(0,);
        expect(compare(itemOf('g', 'same', 0,), itemOf('g', 'same', 0,),),).toBe(0,);
        expect(compare(itemOf('g', 'a', 0,), itemOf('g', 'aa', 0,),),).toBeLessThan(0,);
        expect(compare(itemOf('g', 'aa', 0,), itemOf('g', 'a', 0,),),).toBeGreaterThan(0,);
      },
    },),

    it({
      name: 'refuses a string key that leaves out how text is compared',
      fn: async () => {
        const comparator = compareBy<Item>({
          // @ts-expect-error -- a string selector must state its string order
          keys: [{ select: (item,) => item.name, },],
        },);
        expect(comparator,).toBeTypeOf('function',);
      },
    },),

    it({
      name: 'refuses a numeric key that carries a string order',
      fn: async () => {
        const comparator = compareBy<Item>({
          // @ts-expect-error -- a numeric selector takes no string order
          keys: [{ select: (item,) => item.size, strings: 'locale', },],
        },);
        expect(comparator,).toBeTypeOf('function',);
      },
    },),

    //endregion String orders
  ],
},);
