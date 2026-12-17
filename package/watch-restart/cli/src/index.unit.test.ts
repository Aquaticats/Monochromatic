/**
 Public library surface tests for the filters the README documents.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import * as packageEntry from '../dist/final/node/index.mjs';

await describe({
  name: 'public library entry',
  children: ([
    'gitignoreFilter',
    'hiddenFilter',
    'regexFilter',
  ] as const).map(function documentedFilter(name,) {
    return it({
      name: `exports ${name} as a function`,
      fn: async () => {
        expect(typeof packageEntry[name],).toBe('function',);
      },
    },);
  },),
},);
