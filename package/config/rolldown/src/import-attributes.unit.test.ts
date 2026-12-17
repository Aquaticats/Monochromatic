/**
 Checks that every shipped rolldown flavor enables native import attributes,
 so `with { type: 'text' }` resolves without a repository plugin.
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { clientConfig, } from '../dist/final/node/index.client.mjs';
import { nodeConfig, } from '../dist/final/node/index.node.mjs';
import neutralConfig from '../dist/final/node/index.mjs';

await describe({
  name: 'import attributes',
  children: [
    it({
      name: 'are enabled in the client flavor',
      fn: async () => {
        expect(clientConfig().experimental?.importAttributes,).toBe(true,);
      },
    },),
    it({
      name: 'are enabled in the node flavor',
      fn: async () => {
        expect(nodeConfig().experimental?.importAttributes,).toBe(true,);
      },
    },),
    it({
      name: 'are enabled in the neutral flavor',
      fn: async () => {
        expect(neutralConfig.experimental?.importAttributes,).toBe(true,);
      },
    },),
  ],
},);
