/**
 Regression coverage for issue 4035: the embedded backgrounds script was parsed
 and only `Array.isArray`-checked, so a non-string element was narrowed to
 `readonly string[]` without a runtime signal.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { parsePageBackgrounds, } from '../../dist/final/node/index.mjs';

/**
 JSON documents carrying a non-string element that must be rejected rather than
 narrowed into the background string array.
 */
const NON_STRING_BACKGROUNDS_JSON: readonly string[] = [
  '["<svg></svg>", 42]',
  '["<svg></svg>", null]',
  '["<svg></svg>", {"path":"M0 0"}]',
];

/**
 Message the parser throws when an element is not a string.
 */
const NON_STRING_ELEMENT_ERROR = 'Page backgrounds data contains a non-string entry';

await describe({
  name: parsePageBackgrounds.name,
  children: [
    it({
      name: 'returns the string backgrounds from a valid data block',
      fn: async () => {
        const backgrounds = parsePageBackgrounds('["<svg></svg>","<svg><path></path></svg>"]',);

        expect(backgrounds,).toEqual([
          '<svg></svg>',
          '<svg><path></path></svg>',
        ],);
      },
    },),
    it({
      name: 'rejects a data block that is not an array',
      fn: async () => {
        expect(function parseObject() {
          parsePageBackgrounds('{"pages":[]}',);
        },).toThrow('Page backgrounds data is not an array',);
      },
    },),
    ...NON_STRING_BACKGROUNDS_JSON.map(function nonStringCase(json,) {
      return it({
        name: `rejects non-string element in ${json}`,
        fn: async () => {
          expect(function parseNonString() {
            parsePageBackgrounds(json,);
          },).toThrow(NON_STRING_ELEMENT_ERROR,);
        },
      },);
    },),
  ],
},);
