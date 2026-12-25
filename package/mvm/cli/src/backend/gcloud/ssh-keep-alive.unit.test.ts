/**
 The OpenSSH options a Google Cloud connection passes keep a silent command's
 session from looking idle to a relay on the way: `ServerAliveInterval` and
 `ServerAliveCountMax` stand beside `ConnectTimeout`.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { it, } from '../../fixture.test-limits.ts';

import {
  gcloudOpenSshOptionTokens,
} from '../../../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    it({
      name: 'passes ServerAliveInterval and ServerAliveCountMax beside ConnectTimeout',
      fn: async () => {
        const tokens = gcloudOpenSshOptionTokens({
          keyPath: '/d/id_ed25519',
          knownHostsPath: '/d/known_hosts',
        },);
        expect(tokens,).toContain('ConnectTimeout=10',);
        expect(tokens,).toContain('ServerAliveInterval=15',);
        expect(tokens,).toContain('ServerAliveCountMax=3',);
      },
    },),
  ],
},);
