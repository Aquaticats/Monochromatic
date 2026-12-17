import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  buildConnectionQuestion,
  connectionSubjectFields,
  DEFAULT_DESTINATION_PORT,
  DEFAULT_DESTINATION_PROTOCOL,
  DEFAULT_PUBLIC_ADDRESS,
  describeQuestion,
  parseDestinationPort,
  parseDestinationProtocol,
} from '../dist/final/node/opensnitch-question.mjs';

await describe({
  name: 'OpenSnitch connection question',
  children: [
    it({
      name: 'defaults to TCP to a public address on port 443 by the asking account',
      fn: async () => {
        /**
         Default question with a test account.
         */
        const question = buildConnectionQuestion({
          options: {
            userId: '1000',
            accountName: 'tester',
          },
        },);
        expect(question.baseProtocol,).toBe(DEFAULT_DESTINATION_PROTOCOL,);
        expect(question.port,).toBe(DEFAULT_DESTINATION_PORT,);
        expect(question.protocols,).toEqual(['tcp4',],);
        expect(question.address?.text,).toBe(DEFAULT_PUBLIC_ADDRESS,);
        expect(question.host,).toBeUndefined();
        expect(describeQuestion({ question, },),)
          .toBe(`question: tcp4 to ${DEFAULT_PUBLIC_ADDRESS}:${String(DEFAULT_DESTINATION_PORT,)} as uid 1000`,);
        expect(connectionSubjectFields({ question, },),).toEqual({
          protocols: ['tcp4',],
          destPort: DEFAULT_DESTINATION_PORT,
          destHost: '',
          destAddress: question.address,
          userId: '1000',
          accountName: 'tester',
        },);
      },
    },),
    it({
      name: 'uses named port, address, host and protocol words',
      fn: async () => {
        /**
         IPv4 question with every word given.
         */
        const explicit = buildConnectionQuestion({
          options: {
            port: 8_443,
            address: '2001:0db8::1',
            host: 'example.test',
            protocol: 'udp',
            userId: '7',
            accountName: 'seven',
          },
        },);
        expect(explicit.port,).toBe(8_443,);
        expect(explicit.address?.text,).toBe('2001:db8::1',);
        expect(explicit.protocols,).toEqual(['udp6',],);
        expect(
          describeQuestion({ question: explicit, },),
        ).toBe('question: udp6 to example.test ([2001:db8::1]):8443 as uid 7',);
        /**
         Host-only question leaves the address and family undecided.
         */
        const hostOnly = buildConnectionQuestion({
          options: {
            host: 'example.test',
            userId: '7',
            accountName: 'seven',
          },
        },);
        expect(hostOnly.address,).toBeUndefined();
        expect(hostOnly.protocols,).toEqual(['tcp4', 'tcp6',],);
        expect(hostOnly.host,).toBe('example.test',);
        expect(
          describeQuestion({ question: hostOnly, },),
        ).toBe('question: tcp4/tcp6 to example.test (address not resolved):443 as uid 7',);
        /**
         ICMP question has no port and no family suffix on IPv4.
         */
        const icmp = buildConnectionQuestion({
          options: {
            protocol: 'icmp',
            address: '198.51.100.1',
            userId: '7',
            accountName: 'seven',
          },
        },);
        expect(icmp.port,).toBe(0,);
        expect(icmp.protocols,).toEqual(['icmp',],);
        expect(
          describeQuestion({ question: icmp, },),
        ).toBe('question: icmp to 198.51.100.1 as uid 7',);
        expect(
          buildConnectionQuestion({
            options: {
              protocol: 'icmp',
              address: '2001:db8::1',
              userId: '7',
              accountName: 'seven',
            },
          },).protocols,
        ).toEqual(['icmp6',],);
      },
    },),
    it({
      name: 'rejects bad port, protocol, address and ICMP port combinations',
      fn: async () => {
        expect(() => buildConnectionQuestion({
          options: {
            port: -1, userId: '1', accountName: 'a',
          },
        },),).toThrow('--port',);
        expect(() => buildConnectionQuestion({
          options: {
            port: 65_536, userId: '1', accountName: 'a',
          },
        },),).toThrow('--port',);
        expect(() => buildConnectionQuestion({
          options: {
            protocol: 'http', userId: '1', accountName: 'a',
          },
        },),).toThrow('--protocol',);
        expect(() => buildConnectionQuestion({
          options: {
            address: 'not-an-address', userId: '1', accountName: 'a',
          },
        },),).toThrow('--address',);
        expect(() => buildConnectionQuestion({
          options: {
            host: '', userId: '1', accountName: 'a',
          },
        },),).toThrow('--host',);
        expect(() => buildConnectionQuestion({
          options: {
            protocol: 'icmp', port: 443, userId: '1', accountName: 'a',
          },
        },),).toThrow('--port',);
        expect(parseDestinationPort({ text: '65535', },),).toEqual({
          ok: true,
          port: 65_535,
        },);
        expect(parseDestinationPort({ text: '0443', },).ok,).toBe(false,);
        expect(parseDestinationProtocol({ text: 'sctp', },),).toEqual({ ok: true, },);
        expect(parseDestinationProtocol({ text: 'TCP', },).ok,).toBe(false,);
      },
    },),
  ],
},);
