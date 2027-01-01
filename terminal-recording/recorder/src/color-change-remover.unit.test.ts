/**
 Tests for keeping color changes out of the text a scenario waits for.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { createColorChangeRemover, } from '../dist/final/node/index.mjs';

/**
 Colored prompt as bash prints it.
 */
const COLORED_PROMPT = '\u001B[1;32mrecorder@recording\u001B[0m:\u001B[1;34m~\u001B[m$ ';

/**
 Same prompt as a viewer reads it.
 */
const READ_PROMPT = 'recorder@recording:~$ ';

await describe({
  name: createColorChangeRemover.name,
  children: [
    it({
      name: 'joins the words of a colored prompt',
      fn: async () => {
        expect(createColorChangeRemover()(COLORED_PROMPT,),).toBe(READ_PROMPT,);
      },
    },),
    it({
      name: 'reads the same words wherever the output is cut in two',
      fn: async () => {
        for (let cut = 0; cut <= COLORED_PROMPT.length; cut += 1) {
          const removeColorChanges = createColorChangeRemover();
          expect(
            removeColorChanges(COLORED_PROMPT.slice(0, cut,),)
              + removeColorChanges(COLORED_PROMPT.slice(cut,),),
          ).toBe(READ_PROMPT,);
        }
      },
    },),
    it({
      name: 'removes colors written with colons',
      fn: async () => {
        expect(createColorChangeRemover()('\u001B[38:5:12mblue',),).toBe('blue',);
      },
    },),
    it({
      name: 'joins a match that grep colors and erases behind',
      fn: async () => {
        expect(createColorChangeRemover()('\u001B[01;31m\u001B[K"bins"\u001B[m\u001B[K: 1',),).toBe('"bins": 1',);
      },
    },),
    it({
      name: 'keeps cursor moves, terminal modes, titles and keyboard settings',
      fn: async () => {
        for (const sequence of [
          '\u001B[2C',
          '\u001B[?2004h',
          '\u001B]0;title\u0007',
          '\u001B[>4;1m',
          '\u001B7',
          '\u001B\u001B[A',
        ]) {
          /**
           Sequence between ordinary words.
           */
          const text = `before${sequence}after`;
          expect(createColorChangeRemover()(text,),).toBe(text,);
        }
      },
    },),
  ],
},);
