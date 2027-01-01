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
  NO_RELAY_LISTENING,
  parseRelayListening,
  relayScript,
  RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
} from '../../../dist/final/node/index.mjs';

/**
 Reads the C# relay source out of the PowerShell program.

 @param script - PowerShell relay script

 @returns C# source text
 */
function relaySource(script: string,): string {
  /**
   Marker before the base64 payload.
   */
  const marker = "FromBase64String('";
  /**
   Start of the payload.
   */
  const from = script.indexOf(marker,) + marker.length;
  /**
   End of the payload.
   */
  const to = script.indexOf("')", from,);
  return Buffer.from(
    script.slice(from, to,),
    'base64',
  )
    .toString('utf8',);
}

await describe({
  name: '',
  children: [
    it({
      name: 'relayScript listens on port zero and stops on a failed start',
      fn: async () => {
        const script = relayScript({ guestAddress: '172.25.208.250', },);
        expect(script,).toContain("$ErrorActionPreference = 'Stop'",);
        const source = relaySource(script,);
        expect(source,).toContain('System.Net.IPAddress.Loopback, 0',);
        expect(source,).toContain('RELAY_LISTENING',);
      },
    },),
    it({
      name: 'relayScript bounds every guest connect and serves connections on their own task',
      fn: async () => {
        const script = relayScript({ guestAddress: '172.25.208.250', },);
        const source = relaySource(script,);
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
          pid: 9_876,
          port: 43_210,
        },);
        expect(parseRelayListening('RELAY_LISTENING 43210',),).toBe(NO_RELAY_LISTENING,);
        expect(parseRelayListening('',),).toBe(NO_RELAY_LISTENING,);
      },
    },),
  ],
},);
