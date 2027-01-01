/**
 Tests for reading and setting what sits inside one element of an array of
 tables, such as the `[[a.b]]` tables of one `[[a]]`. A TOML header leaves
 that element's index out: the header belongs to the `[[a]]` before it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  parseTomlEdit,
  tomlGetValue,
  tomlHas,
  tomlKeys,
  tomlSet,
  tomlStringify,
} from '@monochromatic-dev/toml-edit-core';

/**
 One element of `a` holding two `[[a.b]]` tables.
 */
const ONE_ELEMENT = '[[a]]\nname = "one"\n\n[[a.b]]\nx = 1\n\n[[a.b]]\nx = 2\n';

/**
 Three elements of `a`, each holding its own `[[a.b]]` tables.
 */
const THREE_ELEMENTS = '[[a]]\nname = "one"\n\n[[a.b]]\nx = 1\n\n[[a]]\nname = "two"\n\n[[a.b]]\nx = 2\n\n[[a.b]]\nx = 3\n'
  + '\n[[a]]\nname = "three"\n\n[[a.b]]\nx = 4\n';

await describe({
  name: 'arrays of tables inside one element of another array of tables',
  children: [
    //region Reading

    it({
      name: 'reads the tables and arrays of tables inside each element of a parsed document',
      fn: async () => {
        const edit = parseTomlEdit({ source: '[[a]]\nname = "one"\n[[a.b]]\nx = 1\n[[a]]\n[a.b]\nx = 2\n', },);
        expect(tomlGetValue({ edit, path: ['a',], },),).toEqual([
          { name: 'one', b: [{ x: 1, },], },
          { b: { x: 2, }, },
        ],);
        expect(tomlGetValue({ edit, path: ['a', 0, 'b',], },),).toEqual([{ x: 1, },],);
        expect(tomlGetValue({ edit, path: ['a', 1, 'b',], },),).toEqual({ x: 2, },);
        expect(tomlHas({ edit, path: ['a', 0, 'b', 0, 'x',], },),).toBe(true,);
        expect(tomlKeys({ edit, path: ['a', 0,], },),).toEqual(['name', 'b',],);
      },
    },),

    //endregion Reading

    //region Replacing

    it({
      name: 'replaces the tables of the addressed element and leaves the index out of their headers',
      fn: async () => {
        const updated = tomlSet({
          edit: parseTomlEdit({ source: ONE_ELEMENT, },),
          path: ['a', 0, 'b',],
          value: [{ x: 9, },],
        },);
        // The blank line between the two old tables sits outside both, so it stays.
        expect(tomlStringify({ edit: updated, },),).toBe('[[a]]\nname = "one"\n\n[[a.b]]\nx = 9\n\n',);
      },
    },),
    it({
      name: 'prints the new tables inside the addressed element and leaves the other elements alone',
      fn: async () => {
        const updated = tomlSet({
          edit: parseTomlEdit({ source: THREE_ELEMENTS, },),
          path: ['a', 1, 'b',],
          value: [{ x: 8, }, { x: 9, },],
        },);
        expect(tomlStringify({ edit: updated, },),).toBe(
          '[[a]]\nname = "one"\n\n[[a.b]]\nx = 1\n\n[[a]]\nname = "two"\n\n[[a.b]]\nx = 8\n[[a.b]]\nx = 9\n\n'
            + '\n[[a]]\nname = "three"\n\n[[a.b]]\nx = 4\n',
        );
      },
    },),
    it({
      name: 'reads the set value back, before and after printing and parsing again',
      fn: async () => {
        const value = [{ x: 8, label: 'eight', }, { x: 9, label: 'nine', },];
        const path = ['a', 1, 'b',] as const;
        const updated = tomlSet({ edit: parseTomlEdit({ source: THREE_ELEMENTS, },), path, value, },);
        expect(tomlGetValue({ edit: updated, path, },),).toEqual(value,);
        const reparsed = parseTomlEdit({ source: tomlStringify({ edit: updated, },), },);
        expect(tomlGetValue({ edit: reparsed, path, },),).toEqual(value,);
        expect(tomlGetValue({ edit: reparsed, path: ['a',], },),).toEqual([
          { name: 'one', b: [{ x: 1, },], },
          { name: 'two', b: value, },
          { name: 'three', b: [{ x: 4, },], },
        ],);
      },
    },),
    it({
      name: 'clears only the tables of the addressed element for an empty array',
      fn: async () => {
        const source = '[[a]]\nname = "one"\n\n[[a.b]]\nx = 1\n\n[[a]]\nname = "two"\n\n[[a.b]]\nx = 2\n';
        const updated = tomlSet({ edit: parseTomlEdit({ source, },), path: ['a', 0, 'b',], value: [], },);
        const printed = tomlStringify({ edit: updated, },);
        expect(printed,).toBe('[[a]]\nname = "one"\n\n\n[[a]]\nname = "two"\n\n[[a.b]]\nx = 2\n',);
        expect(tomlGetValue({ edit: parseTomlEdit({ source: printed, },), path: ['a',], },),).toEqual([
          { name: 'one', },
          { name: 'two', b: [{ x: 2, },], },
        ],);
      },
    },),
    it({
      name: 'keeps the comments and spacing of everything it does not replace',
      fn: async () => {
        const before = '# the list\n[[a]]  # first\nname  =  "one"   # spaced by hand\n\n# about b\n';
        const after = '\n# between the elements\n[[a]]\nname = \'two\'\n\n  [[a.b]]  # of the second\n  x = 2\n'
          + '\n[other]\ny   = [1,   2]\n';
        const updated = tomlSet({
          edit: parseTomlEdit({ source: `${before}[[a.b]]\nx = 1  # goes with its table\n${after}`, },),
          path: ['a', 0, 'b',],
          value: [{ x: 9, },],
        },);
        expect(tomlStringify({ edit: updated, },),).toBe(`${before}[[a.b]]\nx = 9\n${after}`,);
      },
    },),
    it({
      name: 'replaces an array of tables nested inside elements at two levels',
      fn: async () => {
        const source = '[[a]]\n[[a.b]]\n[[a.b.c]]\ny = 1\n[[a.b]]\n[[a.b.c]]\ny = 2\n';
        const path = ['a', 0, 'b', 1, 'c',] as const;
        const updated = tomlSet({ edit: parseTomlEdit({ source, },), path, value: [{ y: 9, },], },);
        const printed = tomlStringify({ edit: updated, },);
        expect(printed,).toBe('[[a]]\n[[a.b]]\n[[a.b.c]]\ny = 1\n[[a.b]]\n[[a.b.c]]\ny = 9\n',);
        expect(tomlGetValue({ edit: parseTomlEdit({ source: printed, },), path, },),).toEqual([{ y: 9, },],);
      },
    },),
    it({
      name: 'lets later sets address the new tables by the same element index',
      fn: async () => {
        const path = ['a', 1, 'b',] as const;
        const once = tomlSet({ edit: parseTomlEdit({ source: THREE_ELEMENTS, },), path, value: [{ x: 8, },], },);
        const inside = tomlSet({ edit: once, path: [...path, 0, 'x',], value: 5, },);
        expect(tomlGetValue({ edit: inside, path, },),).toEqual([{ x: 5, },],);
        const twice = tomlSet({ edit: inside, path, value: [{ x: 6, },], },);
        const reparsed = parseTomlEdit({ source: tomlStringify({ edit: twice, },), },);
        expect(tomlGetValue({ edit: reparsed, path, },),).toEqual([{ x: 6, },],);
        expect(tomlGetValue({ edit: reparsed, path: ['a', 0, 'b',], },),).toEqual([{ x: 1, },],);
        expect(tomlGetValue({ edit: reparsed, path: ['a', 2, 'b',], },),).toEqual([{ x: 4, },],);
      },
    },),

    //endregion Replacing
  ],
},);
