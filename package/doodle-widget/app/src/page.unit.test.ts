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
 Locates the JSON text inside a generated data script element.

 @param html - rendered page document

 @param id - id attribute of the data script element

 @returns raw JSON text carried by the data script block
 */
function jsonScriptText(
  html: string,
  id: string,
): string {
  const marker = `id="${id}"`;
  const markerIndex = html.indexOf(marker,);
  if (markerIndex === (-1))
    throw new Error(`rendered page has no ${id} script`,);
  const openTagEnd = html.indexOf('>', markerIndex,);
  if (openTagEnd === (-1))
    throw new Error(`${id} script has no opening tag end`,);
  const closingTag = '</script>';
  const closeIndex = html.indexOf(closingTag, openTagEnd + 1,);
  if (closeIndex === (-1))
    throw new Error(`${id} script has no closing tag`,);
  return html.slice(
    openTagEnd + 1,
    closeIndex,
  );
}

/**
 Finds the opening tag that carries a given element id in rendered markup.
 
 @param html - rendered page document
 
 @param id - exact id attribute value of the element
 
 @returns opening tag text without its closing bracket
 
 @throws when no element carries the id
 */
function openingTagWithId(
  html: string,
  id: string,
): string {
  /**
   Marker locating the id attribute inside its opening tag.
   */
  const idMarker = `id="${id}"`;
  /**
   Offset of the id attribute in the document.
   */
  const idIndex = html.indexOf(idMarker,);
  if (idIndex === (-1))
    throw new Error(`rendered page has no element with id ${id}`,);
  /**
   Start of the opening tag before the id attribute.
   */
  const tagStart = html.lastIndexOf(
    '<',
    idIndex,
  );
  if (tagStart === (-1))
    throw new Error(`element ${id} has no opening tag`,);
  /**
   End of the opening tag after the id attribute.
   */
  const tagEnd = html.indexOf(
    '>',
    idIndex,
  );
  if (tagEnd === (-1))
    throw new Error(`element ${id} has no opening tag end`,);
  return html.slice(
    tagStart,
    tagEnd + 1,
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
            pdfExporterJs: '',
            svgBackgrounds: [background,],
            sourceUrl: 'https://example.com/doodle-widget',
          },);
          const scriptText = jsonScriptText(
            html,
            'page-backgrounds',
          );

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
          pdfExporterJs: '',
          svgBackgrounds: backgrounds,
          sourceUrl: 'https://example.com/doodle-widget',
        },);

        /**
         Parsed background list read from the generated script data block.
         */
        const parsedBackgrounds: unknown = JSON.parse(
          jsonScriptText(
            html,
            'page-backgrounds',
          ),
        );
        expect(parsedBackgrounds,).toEqual(backgrounds,);
      },
    },),
    ...ADVERSARIAL_BACKGROUNDS.map(function adversarialPdfExporterSource(source,) {
      return it({
        name: `keeps PDF exporter source ${JSON.stringify(source,)} parseable without raw script delimiters`,
        fn: async () => {
          const html = renderPage({
            css: '',
            js: '',
            pdfExporterJs: source,
            svgBackgrounds: [],
            sourceUrl: 'https://example.com/doodle-widget',
          },);
          const scriptText = jsonScriptText(
            html,
            'pdf-exporter-source',
          );

          expect(scriptText,).not.toContain('<!--',);
          expect(scriptText.toLowerCase(),).not.toContain('<script',);
          expect(scriptText.toLowerCase(),).not.toContain('</script',);
          expect(JSON.parse(scriptText,),).toBe(source,);
        },
      },);
    },),
    it({
      name: 'gives every toolbar form control a persistent accessible name',
      fn: async () => {
        const html = renderPage({
          css: '',
          js: '',
          pdfExporterJs: '',
          svgBackgrounds: ['', ''],
          sourceUrl: 'https://example.com/doodle-widget',
        },);

        expect(openingTagWithId(html, 'color-picker',),).toContain(
          'aria-label="Stroke color"',
        );
        expect(openingTagWithId(html, 'size-slider',),).toContain(
          'aria-label="Stroke width"',
        );
        expect(openingTagWithId(html, 'format-select',),).toContain(
          'aria-label="Export format"',
        );
        expect(openingTagWithId(html, 'upload-input',),).toContain(
          'aria-label="SVG background file"',
        );
      },
    },),
    it({
      name: 'labels the tool and page radio groups as named groups',
      fn: async () => {
        const html = renderPage({
          css: '',
          js: '',
          pdfExporterJs: '',
          svgBackgrounds: ['', ''],
          sourceUrl: 'https://example.com/doodle-widget',
        },);
        const toolGroup = openingTagWithId(html, 'tool-toggle',);
        const pageGroup = openingTagWithId(html, 'page-toggle',);

        expect(toolGroup,).toContain('role="radiogroup"',);
        expect(toolGroup,).toContain('aria-label="Tool"',);
        expect(pageGroup,).toContain('role="radiogroup"',);
        expect(pageGroup,).toContain('aria-label="Page"',);
      },
    },),
  ],
},);
