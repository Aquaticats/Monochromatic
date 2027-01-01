/**
 Tests that the diagnostic walks handle unbounded input depth without
 overflowing the call stack: rendering a deeply nested value,
 keying one, comparing two, and formatting a deep cause chain.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  createEntryKeyRegistry,
  entryKey,
  formatErrorDeep,
  renderValue,
  valueDifferenceLines,
} from '@monochromatic-dev/test-harness-core-diagnostic';

/**
 Depth exercised for render and key walks; well past the call stack the
 recursive walks used to exhaust.
 */
const DEEP_VALUE_DEPTH = 20_000;

/**
 Depth exercised for comparing two nested records; well past the call stack
 the recursive walk used to exhaust.
 */
const DEEP_COMPARISON_DEPTH = 8_000;

/**
 Depth exercised for formatting a cause chain; well past the call stack the
 recursive formatter used to exhaust.
 */
const DEEP_CAUSE_DEPTH = 10_000;

/**
 Builds a nested array spine ending in the supplied leaf, bottom-up.
 
 @param depth - array nesting levels
 
 @param leaf - value at the deepest position
 
 @returns outermost array
 */
function buildDeepArray({
  depth,
  leaf,
}: {
  readonly depth: number;
  readonly leaf: unknown;
},): unknown {
  let value: unknown = leaf;
  for (let level = 0; level < depth; level += 1)
    value = [value,];
  return value;
}

/**
 Builds a nested record spine with one key per level, bottom-up.
 
 @param depth - record nesting levels
 
 @param leaf - value at the deepest position
 
 @returns outermost record
 */
function buildDeepRecord({
  depth,
  leaf,
}: {
  readonly depth: number;
  readonly leaf: unknown;
},): unknown {
  let value: unknown = leaf;
  for (let level = 0; level < depth; level += 1)
    value = { k: value, };
  return value;
}

/**
 Builds a cause chain of distinct errors, outermost first.
 
 @param depth - number of wrapper errors around the leaf error
 
 @returns outermost error
 */
function buildDeepCauseChain({ depth, }: { readonly depth: number; },): Error {
  let error = new Error('leaf',);
  for (let level = 0; level < depth; level += 1)
    error = new Error(`level-${String(level,)}`, { cause: error, },);
  return error;
}

await describe({
  name: 'deep input diagnostics',
  children: [
    it({
      name: 'renders a deeply nested value instead of giving up on it',
      fn: async () => {
        const deepValue = buildDeepArray({
          depth: DEEP_VALUE_DEPTH,
          leaf: 'leaf',
        },);
        const rendered = renderValue(deepValue,);
        expect(rendered.startsWith('[ ',),).toBe(true,);
        expect(rendered.endsWith(' ]',),).toBe(true,);
        expect(rendered,).toContain('"leaf"',);
      },
    },),
    it({
      name: 'keys a deeply nested value without overflowing and keeps different leaves apart',
      fn: async () => {
        const registry = createEntryKeyRegistry();
        const first = entryKey({
          value: buildDeepArray({
            depth: DEEP_VALUE_DEPTH,
            leaf: 'first',
          },),
          registry,
        },);
        const second = entryKey({
          value: buildDeepArray({
            depth: DEEP_VALUE_DEPTH,
            leaf: 'second',
          },),
          registry,
        },);
        expect(first.startsWith('A:[',),).toBe(true,);
        expect(first,).toContain('s:"first"',);
        expect(second,).not.toBe(first,);
      },
    },),
    it({
      name: 'compares deeply nested records without overflowing',
      fn: async () => {
        const lines = valueDifferenceLines({
          actual: buildDeepRecord({
            depth: DEEP_COMPARISON_DEPTH,
            leaf: 1,
          },),
          expected: buildDeepRecord({
            depth: DEEP_COMPARISON_DEPTH,
            leaf: 2,
          },),
        },);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('key "k": ',);
        expect(lines[0],).toContain('actual 1 and expected 2',);
      },
    },),
    it({
      name: 'formats a deep cause chain without overflowing',
      fn: async () => {
        const lines = await formatErrorDeep(buildDeepCauseChain({
          depth: DEEP_CAUSE_DEPTH,
        },),);
        expect(lines,).toHaveLength(DEEP_CAUSE_DEPTH + 1,);
        expect(lines[0],).toContain(`Error: level-${String(DEEP_CAUSE_DEPTH - 1,)}`,);
        expect(lines.at(-1,),).toContain('Error: leaf',);
      },
    },),
  ],
},);
