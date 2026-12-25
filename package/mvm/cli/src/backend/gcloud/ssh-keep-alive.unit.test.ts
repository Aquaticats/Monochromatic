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
  streamSshKeepAliveOptions,
} from '../../../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    it({
      name: 'passes ServerAliveInterval and ServerAliveCountMax beside ConnectTimeout',
      fn: async () => {
        const tokens = streamSshKeepAliveOptions();
        expect(tokens,).toContain('ServerAliveInterval=15',);
        expect(tokens,).toContain('ServerAliveCountMax=3',);
      },
    },),
  ],
},);
