/**
 Regression coverage for issue 4031: the embedded backgrounds JSON escaped only
 `</`, so SVG text carrying `<!--` or a nested `<script` sequence could open
 script-data states and swallow the page's following script element.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { renderPage, } from '../dist/final/node/index.mjs';

/**
 Background markups that carry HTML script-data delimiters in adversarial
 positions, each of which must stay plain JSON text inside the data block.
 */
const ADVERSARIAL_BACKGROUNDS: readonly string[] = [
  '</script><script>window.__mark=1</script>',
  '<!--',
  '<script>',
  '<!--<script>',
  '<!--<script></script>',
  '<!--<SCRIPT>window.__mark=1</SCRIPT>',
  '<svg><!--<script>--></script></svg>',
];

/**
 Locates the JSON text inside the generated page-backgrounds script element.

 @param html - rendered page document

 @returns raw JSON text carried by the data script block
 */
function backgroundsJsonText(html: string,): string {
  const marker = 'id="page-backgrounds"';
  const markerIndex = html.indexOf(marker,);
  if (markerIndex === (-1))
    throw new Error('rendered page has no page-backgrounds script',);
  const openTagEnd = html.indexOf('>', markerIndex,);
  if (openTagEnd === (-1))
    throw new Error('page-backgrounds script has no opening tag end',);
  const closingTag = '</script>';
  const closeIndex = html.indexOf(closingTag, openTagEnd + 1,);
  if (closeIndex === (-1))
    throw new Error('page-backgrounds script has no closing tag',);
  return html.slice(
    openTagEnd + 1,
    closeIndex,
  );
}

await describe({
  name: renderPage.name,
  children: [
    ...ADVERSARIAL_BACKGROUNDS.map(function adversarialRoundTrip(background,) {
      return it({
        name: `keeps ${JSON.stringify(background,)} inside parseable JSON without raw script delimiters`,
        fn: async () => {
          const html = renderPage({
            css: '',
            js: '',
            svgBackgrounds: [background,],
            sourceUrl: 'https://example.com/doodle-widget',
          },);
          const scriptText = backgroundsJsonText(html,);

          expect(scriptText,).not.toContain('<!--',);
          expect(scriptText.toLowerCase(),).not.toContain('<script',);
          expect(scriptText.toLowerCase(),).not.toContain('</script',);
          expect(JSON.parse(scriptText,),).toEqual([background,],);
        },
      },);
    },),
    it({
      name: 'round-trips ordinary SVG backgrounds unchanged',
      fn: async () => {
        const backgrounds = [
          '<svg><path d="M0 0"></path></svg>',
          '<svg><rect width="1" height="1"></rect></svg>',
        ];
        const html = renderPage({
          css: '',
          js: '',
          svgBackgrounds: backgrounds,
          sourceUrl: 'https://example.com/doodle-widget',
        },);

        /**
         Parsed background list read from the generated script data block.
         */
        const parsedBackgrounds: unknown = JSON.parse(backgroundsJsonText(html,),);
        expect(parsedBackgrounds,).toEqual(backgrounds,);
      },
    },),
  ],
},);
