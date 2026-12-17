import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { shellQuote, } from '../dist/final/node/shell-quote.mjs';
import { ADVERSARIAL, } from './fixture.shell-quote-adversarial.ts';

await describe({
  name: shellQuote.name,
  children: [
    it({
      name: 'prints a value of safe characters as it is, and an empty value as two quotes',
      fn: async () => {
        expect(shellQuote({ value: 'fr-par-fr1', },),).toBe('fr-par-fr1',);
        expect(shellQuote({ value: '/run/wg-quicker/interface-0123.json', },),).toBe('/run/wg-quicker/interface-0123.json',);
        expect(shellQuote({ value: '', },),).toBe('\'\'',);
      },
    },),
    it({
      name: 'prints no control character and no line break for any value, so a message line is one line and cannot rewrite the terminal',
      fn: async () => {
        for (const value of ADVERSARIAL) {
          /**
           What is printed for the value.
           */
          const printed = shellQuote({ value, },);
          expect(Array.from(printed,).some((character,) => {
            /**
             Code point of the character.
             */
            const code = character.codePointAt(0,) ?? 0;
            return (code < 0x20) || ((code >= 0x7F) && (code <= 0x9F));
          },),).toBe(false,);
        }
      },
    },),
  ],
},);
