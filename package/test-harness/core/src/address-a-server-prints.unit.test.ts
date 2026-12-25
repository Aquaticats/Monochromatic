/**
 Tests the wait for a started server's address: the line it takes, the output it keeps reading and the
 refusal when the server ends first.

 @module
 */

import {
  Readable,
} from 'node:stream';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import {
  addressPrintedAfter,
} from './address-a-server-prints.ts';

await describe({
  name: addressPrintedAfter.name,
  children: [
    it({
      name: 'takes the address written after the words and keeps reading what follows',
      fn: async () => {
        const output = Readable.from(['starting\n', '[info] Listening on http://[::]:4321/\n', 'served one\n',],);
        const address = await addressPrintedAfter({ output, words: 'Listening on ', },);
        expect(address.port,).toBe('4321',);
        expect(output.isPaused(),).toBe(false,);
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
