import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isTsdocBlock, } from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: isTsdocBlock.name,
      children: [
        it({
          name: 'accepts a block comment whose body starts with an asterisk',
          fn: async () => {
            expect(isTsdocBlock({
              type: 'Block',
              value: '* comment ',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'rejects a block comment whose body does not start with an asterisk',
          fn: async () => {
            expect(isTsdocBlock({
              type: 'Block',
              value: ' comment ',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'rejects a line comment starting with an asterisk',
          fn: async () => {
            expect(isTsdocBlock({
              type: 'Line',
              value: '* comment',
            },),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
