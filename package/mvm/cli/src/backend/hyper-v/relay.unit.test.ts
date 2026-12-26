/**
 The Hyper-V relay's own program: an operating-system-chosen loopback port,
 stopping on a failed start, a bounded guest connect, concurrent connections,
 and the first line that names its port and host process.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  parseRelayListening,
  relayScript,
  RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
} from '../../../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    it({
      name: 'relayScript listens on port zero and stops on a failed start',
      fn: async () => {
        const script = relayScript({ guestAddress: '172.25.208.250', },);
        expect(script,).toContain("$ErrorActionPreference = 'Stop'",);
        const source = Buffer.from(/FromBase64String\('([^']*)'\)/u.exec(script)?.[1] ?? '', 'base64').toString('utf8');
        expect(source,).toContain('System.Net.IPAddress.Loopback, 0',);
        expect(source,).toContain('RELAY_LISTENING',);
      },
    },),
    it({
      name: 'relayScript bounds every guest connect and serves connections on their own task',
      fn: async () => {
        const script = relayScript({ guestAddress: '172.25.208.250', },);
        const source = Buffer.from(/FromBase64String\('([^']*)'\)/u.exec(script)?.[1] ?? '', 'base64').toString('utf8');
        expect(source,).toContain('ConnectAsync(',);
        expect(source,).toContain(String(RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,),);
        expect(source,).toContain('Task.Run(',);
        expect(source,).toContain('listener.Pending()',);
        expect(source,).toContain('Poll(0',);
      },
    },),
    it({
      name: 'parseRelayListening reads the port and process among other output',
      fn: async () => {
        expect(parseRelayListening('noise\nRELAY_LISTENING 43210 9876\n',),).toEqual({
          pid: 9876,
          port: 43210,
        },);
        expect(parseRelayListening('RELAY_LISTENING 43210',),).toBeUndefined();
        expect(parseRelayListening('',),).toBeUndefined();
      },
    },),
  ],
},);
