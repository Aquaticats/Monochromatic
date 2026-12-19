/**
 Tests for writing the list of captures: the repository's linter breaks a sentence after each break-point character and
 changes nothing else, a list that already holds its breaks comes back unchanged, and a finding its fix cannot repair is
 refused.

 These cases run the real `monochromatic-lint`, which the package task puts on the search path from the repository's
 toolchain, because the rule they check is that program's.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import { wrapAtSemanticLineBreaks, } from './captures-document.ts';
import { galleryPaths, } from './gallery-paths.ts';

/**
 A paragraph written the way the renderer writes one: a whole sentence of several clauses on one line.
 */
const ONE_LINE_PARAGRAPH = '# What the gallery captures\n\n'
  + 'Captured from the release build in the nested compositor, headless, with a private portal; '
  + 'every image below was written by the capture task: it drives the app and strips each screenshot.\n';

/**
 A pipe table, which the repository's Markdown rules refuse at severity error and no fix rewrites.
 */
const PIPE_TABLE = '# What the gallery captures\n\n| image | bytes |\n| --- | --- |\n| one | 1 |\n';

/**
 The text without its spaces and line feeds, the only characters a wrap changes: it turns a space into a line feed and
 the block's continuation prefix.

 @param text - document to strip

 @returns the text's other characters, in order
 */
function withoutWhitespace(text: string,): string {
  /**
   The text without its spaces.
   */
  const withoutSpaces = text.replaceAll(
    ' ',
    '',
  );
  return withoutSpaces.replaceAll(
    '\n',
    '',
  );
}

await describe({
  name: wrapAtSemanticLineBreaks.name,
  children: [
    it({
      name: 'breaks a one-line sentence after its break-point characters and changes nothing but whitespace',
      fn: async () => {
        const wrapped = await wrapAtSemanticLineBreaks({
          markdown: ONE_LINE_PARAGRAPH,
          path: galleryPaths().capturesDocument,
        },);
        expect(withoutWhitespace(wrapped,),).toBe(withoutWhitespace(ONE_LINE_PARAGRAPH,),);
        expect(wrapped.split('\n',).length,).toBeGreaterThan(ONE_LINE_PARAGRAPH.split('\n',).length,);
        expect(wrapped,).toContain('nested compositor,\nheadless,\n',);
        expect(wrapped.endsWith('\n',),).toBe(true,);
        expect(wrapped.endsWith('\n\n',),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'returns a list that already holds its breaks unchanged',
      fn: async () => {
        const once = await wrapAtSemanticLineBreaks({
          markdown: ONE_LINE_PARAGRAPH,
          path: galleryPaths().capturesDocument,
        },);
        const twice = await wrapAtSemanticLineBreaks({
          markdown: once,
          path: galleryPaths().capturesDocument,
        },);
        expect(twice,).toBe(once,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'refuses a list whose finding of severity error the fix cannot repair',
      fn: async () => {
        await expect(wrapAtSemanticLineBreaks({
          markdown: PIPE_TABLE,
          path: galleryPaths().capturesDocument,
        },),).rejects.toThrow(CheckFailureError,);
      },
      timeout: 30_000,
    },),
  ],
},);
