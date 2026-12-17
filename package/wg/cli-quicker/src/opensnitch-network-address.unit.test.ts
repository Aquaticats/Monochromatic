import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type IpAddress,
  IPV4_FAMILY,
  IPV6_FAMILY,
  type NetworkCidr,
  networkContains,
  parseIpAddress,
  parseNetworkCidr,
  parseUnsignedDecimal,
} from '../dist/final/node/opensnitch-network-address.mjs';

/**
 Parses an address the test expects to be valid.

 @param text - Address text.

 @returns Parsed address.

 @example
 ```ts
 addressOf('127.0.0.1');
 ```
 */
function addressOf({ text, }: { readonly text: string; }): IpAddress {
  /**
   Parse result.
   */
  const parsed = parseIpAddress({ text, },);
  if (!parsed.ok)
    throw new Error(`expected address ${text} to parse: ${parsed.reason}`,);
  return parsed.address;
}

/**
 Parses a CIDR network the test expects to be valid.

 @param text - CIDR text.

 @returns Parsed network.

 @example
 ```ts
 networkOf('127.0.0.0/8');
 ```
 */
function networkOf({ text, }: { readonly text: string; }): NetworkCidr {
  /**
   Parse result.
   */
  const parsed = parseNetworkCidr({ text, },);
  if (!parsed.ok)
    throw new Error(`expected network ${text} to parse: ${parsed.reason}`,);
  return parsed.network;
}

await describe({
  name: 'OpenSnitch address and network model',
  children: [
    it({
      name: 'parses IPv4 and IPv6 addresses and prints Go net.IP.String() text',
      fn: async () => {
        expect(addressOf({ text: '127.0.0.1', },),).toEqual({
          family: IPV4_FAMILY,
          bytes: [127, 0, 0, 1,],
          text: '127.0.0.1',
        },);
        expect(addressOf({ text: '2001:0db8:0000:0000:0000:0000:0000:0001', },).text,)
          .toBe('2001:db8::1',);
        expect(addressOf({ text: '::', },).text,).toBe('::',);
        expect(addressOf({ text: '::1', },).text,).toBe('::1',);
        expect(addressOf({ text: '2001:db8:0:1:0:0:0:1', },).text,).toBe('2001:db8:0:1::1',);
        /**
         Mapped address prints dotted IPv4, as Go's To4 shortcut does.
         */
        const mapped = addressOf({ text: '::ffff:192.0.2.1', },);
        expect(mapped.family,).toBe(IPV6_FAMILY,);
        expect(mapped.text,).toBe('192.0.2.1',);
        expect(mapped.bytes,).toHaveLength(16,);
      },
    },),
    it({
      name: 'rejects malformed addresses and decimal numbers',
      fn: async () => {
        for (const text of [
          '',
          '127.0.0.256',
          '127.0.0.01',
          '127.0.0',
          'example.test',
          '1::2::3',
          '::1:2:3:4:5:6:7:8',
          'fe80::1%lo',
        ]) {
          expect(parseIpAddress({ text, },).ok,).toBe(false,);
        }
        expect(parseUnsignedDecimal({ text: '443', },),).toBe(443,);
        expect(parseUnsignedDecimal({ text: '0', },),).toBe(0,);
        expect(parseUnsignedDecimal({ text: '0443', },),).toBe(-1,);
        expect(parseUnsignedDecimal({ text: '', },),).toBe(-1,);
        expect(parseUnsignedDecimal({ text: '-1', },),).toBe(-1,);
      },
    },),
    it({
      name: 'parses CIDR text and keeps its masked network bytes',
      fn: async () => {
        expect(networkOf({ text: '127.0.0.0/8', },),).toEqual({
          family: IPV4_FAMILY,
          bytes: [127, 0, 0, 0,],
          prefixBits: 8,
        },);
        expect(networkOf({ text: '10.1.2.3/8', },).bytes,).toEqual([10, 0, 0, 0,],);
        expect(networkOf({ text: '192.0.2.0/31', },).bytes,).toEqual([192, 0, 2, 0,],);
        expect(networkOf({ text: '2001:db8::/32', },).family,).toBe(IPV6_FAMILY,);
        expect(networkOf({ text: '2001:db8::/32', },).bytes,).toHaveLength(16,);
        for (const text of [
          '127.0.0.1',
          '127.0.0.0/33',
          '127.0.0.0/8/9',
          '127.0.0.0/x',
          '2001:db8::/129',
        ]) {
          expect(parseNetworkCidr({ text, },).ok,).toBe(false,);
        }
      },
    },),
    it({
      name: 'reports membership for IPv4 and IPv6 networks',
      fn: async () => {
        /**
         Loopback IPv4 network.
         */
        const loopback = networkOf({ text: '127.0.0.0/8', },);
        expect(networkContains({
          network: loopback,
          address: addressOf({ text: '127.0.0.1', },),
        },),).toBe(true,);
        expect(networkContains({
          network: loopback,
          address: addressOf({ text: '127.255.255.255', },),
        },),).toBe(true,);
        expect(networkContains({
          network: loopback,
          address: addressOf({ text: '128.0.0.0', },),
        },),).toBe(false,);
        /**
         Partial IPv4 network.
         */
        const documentation = networkOf({ text: '192.0.2.0/24', },);
        expect(networkContains({
          network: documentation,
          address: addressOf({ text: '192.0.2.1', },),
        },),).toBe(true,);
        expect(networkContains({
          network: documentation,
          address: addressOf({ text: '192.0.3.1', },),
        },),).toBe(false,);
        /**
         IPv6 network.
         */
        const documentationV6 = networkOf({ text: '2001:db8::/32', },);
        expect(networkContains({
          network: documentationV6,
          address: addressOf({ text: '2001:db8:ffff::1', },),
        },),).toBe(true,);
        expect(networkContains({
          network: documentationV6,
          address: addressOf({ text: '2001:db9::1', },),
        },),).toBe(false,);
        expect(networkContains({
          network: documentationV6,
          address: addressOf({ text: '192.0.2.1', },),
        },),).toBe(false,);
        expect(networkContains({
          network: loopback,
          address: addressOf({ text: '::ffff:127.0.0.1', },),
        },),).toBe(true,);
      },
    },),
  ],
},);
