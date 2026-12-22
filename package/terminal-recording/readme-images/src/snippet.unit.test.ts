/**
 Snippet, alternative text escaping and SVG dimension checks.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  escapeHtmlAttribute,
  normalizeDescription,
} from './html-text.ts';
import {
  pictureFileNames,
  PLAYER_PAGE_URL,
  renderReadmePictureSnippet,
  svgDimensions,
} from './snippet.ts';

/**
 Cast path used by snippet examples.
 */
const CAST_PATH = 'package/example/cli/asset/readme/demo.cast';

/**
 Hostile description covering markup, quotes, delimiters and a control
 character.
 */
const HOSTILE_DESCRIPTION = 'run "demo" </picture> <script>alert(1)</script> & \'x\' ]]> \n line';

/**
 Snippet host with harmless facts for dimension checks.
 */
const SAMPLE_SVG = '<svg xmlns="http://www.w3.org/2000/svg" width="240" height="66" viewBox="0 0 240 66"><rect width="240" height="66" fill="#fdf6e3"/></svg>';

await describe({
  name: '',
  children: [
    it({
      name: 'names the animated and still pictures in both color schemes',
      fn: async () => {
        expect(pictureFileNames('demo',),).toStrictEqual({
          animatedLight: 'demo-animated-light.svg',
          animatedDark: 'demo-animated-dark.svg',
          stillLight: 'demo-still-light.svg',
          stillDark: 'demo-still-dark.svg',
        },);
      },
    },),
    it({
      name: 'escapes markup, quotes, delimiters and control characters in the description',
      fn: async () => {
        /**
         Normalized hostile alternative text.
         */
        const normalized = normalizeDescription(HOSTILE_DESCRIPTION,);
        expect(normalized,).not.toContain('\n',);
        /**
         Snippet carrying the hostile description.
         */
        const snippet = renderReadmePictureSnippet({
          castPath: CAST_PATH,
          stem: 'demo',
          altText: normalized,
          width: 240,
          height: 66,
        },);
        expect(snippet,).toContain(`href="${PLAYER_PAGE_URL}?recording=${CAST_PATH}"`,);
        expect(snippet,).toContain('&quot;demo&quot;',);
        expect(snippet,).toContain('&lt;/picture&gt;',);
        expect(snippet,).toContain('&lt;script&gt;alert(1)&lt;/script&gt;',);
        expect(snippet,).toContain('&amp;',);
        expect(snippet,).toContain('&#39;x&#39;',);
        expect(snippet,).toContain(']]&gt;',);
        expect(snippet,).not.toContain('<script',);
        expect(snippet,).not.toContain('</picture> <script',);
        expect(snippet,).toContain('width="240" height="66"',);
      },
    },),
    it({
      name: 'orders the picture sources so reduced motion picks the still image first',
      fn: async () => {
        /**
         Snippet text.
         */
        const snippet = renderReadmePictureSnippet({
          castPath: CAST_PATH,
          stem: 'demo',
          altText: 'Running the demo',
          width: 240,
          height: 66,
        },);
        /**
         Positions of the four file references in the snippet.
         */
        const stillDark = snippet.indexOf('demo-still-dark.svg',);
        const animatedDark = snippet.indexOf('demo-animated-dark.svg',);
        const stillLight = snippet.indexOf('demo-still-light.svg',);
        const animatedLight = snippet.indexOf('demo-animated-light.svg',);
        expect(stillDark,).toBeGreaterThan(-1,);
        expect(animatedDark,).toBeGreaterThan(stillDark,);
        expect(stillLight,).toBeGreaterThan(animatedDark,);
        expect(animatedLight,).toBeGreaterThan(stillLight,);
        expect(snippet,).toContain('(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)',);
        expect(snippet,).toContain('<source media="(prefers-color-scheme: dark)"',);
        expect(snippet,).toContain('<source media="(prefers-reduced-motion: reduce)"',);
      },
    },),
    it({
      name: 'reads positive width and height from the asg root tag',
      fn: async () => {
        expect(svgDimensions(SAMPLE_SVG,),).toStrictEqual({
          width: 240,
          height: 66,
        },);
      },
    },),
    it({
      name: 'refuses SVG text without positive dimensions',
      fn: async () => {
        for (const svg of [
          '<div width="10" height="10"></div>',
          '<svg xmlns="http://www.w3.org/2000/svg" width="0" height="10"></svg>',
          '<svg xmlns="http://www.w3.org/2000/svg" width="abc" height="10"></svg>',
          '<svg xmlns="http://www.w3.org/2000/svg" height="10"></svg>',
        ]) {
          let caught: unknown;
          try {
            svgDimensions(svg,);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
        }
      },
    },),
    it({
      name: 'refuses a blank description and escapes independently of normalization',
      fn: async () => {
        expect(() => normalizeDescription(' \t\n ',),).toThrow();
        expect(escapeHtmlAttribute('<&>'),).toBe('&lt;&amp;&gt;',);
      },
    },),
  ],
},);
