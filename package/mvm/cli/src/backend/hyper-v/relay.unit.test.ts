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
        expect(script,).toContain('System.Net.IPAddress.Loopback, 0',);
        expect(script,).toContain('RELAY_LISTENING',);
      },
    },),
    it({
      name: 'relayScript bounds every guest connect and serves connections on their own task',
      fn: async () => {
        const script = relayScript({ guestAddress: '172.25.208.250', },);
        expect(script,).toContain('ConnectAsync(',);
        expect(script,).toContain(String(RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,),);
        expect(script,).toContain('Task.Run(',);
        expect(script,).toContain('listener.Pending()',);
        expect(script,).toContain('Poll(0',);
        expect(script,).toContain('task ->',);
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
