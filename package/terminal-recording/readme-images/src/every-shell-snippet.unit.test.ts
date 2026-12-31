/**
 Checks for the README text of a scenario recorded in every shell.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  everyShellSnippet,
  findSnippets,
  README_SHELLS,
} from './every-shell-snippet.ts';
import {
  escapeHtmlAttribute,
  unescapeHtmlAttribute,
} from './html-text.ts';
import { lastScreenTime, } from './last-screen-time.ts';
import { renderReadmePictureSnippet, } from './snippet.ts';

/**
 Path of a cast of the example package.
 */
function castPath(stem: string,): string {
  return `package/example/cli/asset/readme/${stem}.cast`;
}

/**
 Snippet of one example picture.
 */
function snippetOf(stem: string,): string {
  return renderReadmePictureSnippet({
    castPath: castPath(stem,),
    stem,
    altText: `shows "${stem}"`,
    width: 10,
    height: 10,
  },);
}

/**
 README text of the example scenario in every shell.
 */
const EVERY_SHELL = everyShellSnippet(README_SHELLS.map(({ ending, },) => snippetOf(`demo${ending}`,)),);

await describe({
  name: '',
  children: [
    it({
      name: 'shows zsh directly and every other shell in a collapsed section',
      fn: async () => {
        const [direct = '', collapsed = '',] = EVERY_SHELL.split('<details>',);
        expect(direct,).toContain('demo-in-zsh.cast',);
        for (const { ending, label, } of README_SHELLS.slice(1,)) {
          expect(direct,).not.toContain(ending,);
          expect(collapsed,).toContain(`In ${label}:\n\n<a href=`,);
          expect(collapsed,).toContain(`demo${ending}.cast`,);
        }
        expect(collapsed.endsWith('</details>',),).toBe(true,);
      },
    },),
    it({
      name: 'finds the whole text again, so that a second run replaces it and adds nothing',
      fn: async () => {
        const readme = `before\n\n${EVERY_SHELL}\n\nafter\n`;
        const [found,] = findSnippets({ readme, castPaths: [castPath('demo-in-zsh',),], },);
        expect(readme.slice(found?.start, found?.end,),).toBe(EVERY_SHELL,);
        expect(unescapeHtmlAttribute(found?.escapedAlt ?? '',),).toBe('shows "demo-in-zsh"',);
      },
    },),
    it({
      name: 'finds a snippet from before every shell was recorded and leaves its neighbor',
      fn: async () => {
        const readme = `${snippetOf('demo',)}\n\n${snippetOf('demo-two',)}\n`;
        const found = findSnippets({ readme, castPaths: [castPath('demo-in-zsh',), castPath('demo',),], },);
        expect(found.map(({ start, end, },) => readme.slice(start, end,)),).toStrictEqual([snippetOf('demo',),],);
      },
    },),
    it({
      name: 'reads an escaped text back, also one that looks escaped itself',
      fn: async () => {
        for (const text of ['a "b" <c> & \'d\'', '&lt;', '&amp;quot;',])
          expect(
            unescapeHtmlAttribute(escapeHtmlAttribute(text,),),
          ).toBe(text,);
      },
    },),
    it({
      name: 'takes the last screen just before the last reading pause ends',
      fn: async () => {
        expect(
          lastScreenTime([
            '{"version":3}',
            '[0.5, "o", "a"]',
            '[1.5, "o", "b"]',
            '[2, "o", "e"]',
            '[0.04, "o", "x"]',
            '[0.3, "x", "0"]',
            '',
          ].join('\n',),),
        ).toBe(3.95,);
        expect(() => lastScreenTime('{"version":3}\n[0.5, "o", "a"]\n',)).toThrow('no pause',);
      },
    },),
  ],
},);
