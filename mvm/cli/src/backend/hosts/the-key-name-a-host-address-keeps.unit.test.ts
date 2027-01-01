/**
 The name `ssh` looks a host key up under when `mvm` hands it another address:
 the configured `HostKeyAlias`, or the host name alone for port 22 and
 `[hostname]:port` for any other port.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { hostKeyLookupName, } from '../../../dist/final/node/index.mjs';

await describe({
  name: hostKeyLookupName.name,
  children: [
    it({
      name: 'names the host alone for port 22',
      fn: async () => {
        expect(hostKeyLookupName({
          hostKeyAlias: '',
          hostname: 'a-host',
          port: 22,
        },),).toBe('a-host',);
      },
    },),
    it({
      name: 'names the host with its port for another port',
      fn: async () => {
        expect(hostKeyLookupName({
          hostKeyAlias: '',
          hostname: 'a-host',
          port: 2_222,
        },),).toBe('[a-host]:2222',);
      },
    },),
    it({
      name: 'keeps a configured HostKeyAlias as it is for any port',
      fn: async () => {
        expect(hostKeyLookupName({
          hostKeyAlias: 'kept-key-alias',
          hostname: 'a-host',
          port: 2_222,
        },),).toBe('kept-key-alias',);
      },
    },),
  ],
},);
