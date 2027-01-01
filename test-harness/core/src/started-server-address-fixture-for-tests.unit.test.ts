/**
 Tests the wait for a started server's address: the line it takes, the output it keeps reading and the
 refusal when the server ends first.

 @module
 */

import {
  PassThrough,
  Readable,
} from 'node:stream';
import {
  setImmediate as nextTurn,
} from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import {
  addressPrintedAfter,
} from './started-server-address-fixture-for-tests.ts';

await describe({
  name: addressPrintedAfter.name,
  children: [
    it({
      name: 'takes the address written after the words and keeps reading what follows',
      fn: async () => {
        const output = new PassThrough();
        const waiting = addressPrintedAfter({ output, words: 'Listening on ', },);
        output.write('starting\n[info] Listening on http://[::]:4321/\n',);
        const address = await waiting;
        output.write('served one\n',);
        await nextTurn();
        expect(address.port,).toBe('4321',);
        expect(output.readableLength,).toBe(0,);
        output.end();
      },
    },),
    it({
      name: 'names the line it read when what follows the words is no address',
      fn: async () => {
        const output = Readable.from(['starting\n', 'Listening on undefined\n',],);
        let refusal = '';
        try {
          await addressPrintedAfter({ output, words: 'Listening on ', },);
        }
        catch (error) {
          refusal = String(error,);
        }
        expect(refusal,).toContain('Listening on undefined',);
      },
    },),
    it({
      name: 'refuses with everything printed when the output ends first',
      fn: async () => {
        const output = Readable.from(['starting\n', 'no port for you\n',],);
        let refusal = '';
        try {
          await addressPrintedAfter({ output, words: 'Listening on ', },);
        }
        catch (error) {
          refusal = String(error,);
        }
        expect(refusal,).toContain('starting\nno port for you',);
      },
    },),
  ],
},);
