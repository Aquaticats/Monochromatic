/**
 Tests that running text and its dates stop running off a narrow screen.
 
 Three findings share this cause. A Figma address in the MagicBread posts has no
 break point and pushed the page 253px sideways at 320px; the Catalan compound
 `dissenyador/desenvolupador` in a `/ca/web-resources` heading pushed it 28px;
 and a post page's date broke inside itself, reading `Updated: Jul` then
 `15, 2026` (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`, findings
 D5 and D10).
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  generateSiteCss,
  prettyDate,
  prettyDateRun,
  siteFooterHtml,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Heading selector the prose wrapping rules are written for.
 */
const HEADING_RULE_MARKER = ':where(h1, h2, h3, h4, h5, h6){';

/**
 Tail of the prose link selector, which ends the selector of the rule a link in
 running text is styled by.
 */
const PROSE_LINK_RULE_MARKER = 'summary) a{';

/**
 Date the date fixtures render.
 */
const FIXTURE_DATE = new Date('2026-04-16T10:01:43.000Z',);

//endregion Fixtures

//region Helpers

/**
 The declaration block of the first rule whose selector starts with a marker.
 
 @param styles - generated stylesheet
 
 @param marker - text that opens the rule, ending at its `{`
 
 @returns declarations between that `{` and the rule's `}`, or the empty string
 
 @example
 ```ts
 declarationsOf('p{color:red}', 'p{'); // 'color:red'
 ```
 */
function declarationsOf(
  styles: string,
  marker: string,
): string {
  /**
   Offset where the marker opens the rule, or `-1` when absent.
   */
  const open = styles.indexOf(marker,);
  if (open === (-1))
    return '';
  /**
   Offset of the `}` that closes the rule's own block, not a nested one.
   */
  const close = styles.indexOf('}', open,);

  return styles.slice(open + marker.length, close,);
}

//endregion Helpers

await describe({
  name: 'prose wrapping',
  children: [
    it({
      name: 'lets a long address in running text break instead of widening the page',
      fn: async function breaksALongAddress(): Promise<void> {
        expect(
          declarationsOf(
            generateSiteCss(),
            PROSE_LINK_RULE_MARKER,
          ),
        ).toContain('overflow-wrap:anywhere',);
      },
    },),
    it({
      name: 'hyphenates a heading and breaks a word that cannot hyphenate',
      fn: async function hyphenatesAndBreaksHeadings(): Promise<void> {
        /**
         Declarations of the heading rule.
         */
        const heading = declarationsOf(
          generateSiteCss(),
          HEADING_RULE_MARKER,
        );

        expect(heading,).toContain('hyphens:auto',);
        expect(heading,).toContain('overflow-wrap:break-word',);
      },
    },),
    it({
      name: 'paints the footer from the page it sits on, so this sheet is the whole site',
      fn: async function sheetCoversTheSite(): Promise<void> {
        expect(siteFooterHtml('ca',),).toContain('<site-footer',);
      },
    },),
    it({
      name: 'renders a date as one unbreakable run',
      fn: async function rendersADateAsOneRun(): Promise<void> {
        expect(
          prettyDateRun({
            date: FIXTURE_DATE,
            lang: 'en',
          },),
        ).toBe(
          `<span class="date-run"><time datetime="2026-04-16T10:01:43.000Z">Apr 16, 2026</time></span>`,
        );
      },
    },),
    it({
      name: 'keeps the label with the date it names',
      fn: async function keepsTheLabelWithTheDate(): Promise<void> {
        expect(
          prettyDateRun({
            label: 'Updated',
            date: FIXTURE_DATE,
            lang: 'en',
          },),
        ).toBe(
          `<span class="date-run">Updated: <time datetime="2026-04-16T10:01:43.000Z">Apr 16, 2026</time></span>`,
        );
      },
    },),
    it({
      name: 'declares the run unbreakable in the stylesheet the site ships',
      fn: async function declaresTheRunUnbreakable(): Promise<void> {
        expect(generateSiteCss(),).toContain('.date-run{white-space:nowrap}',);
      },
    },),
    it({
      name: 'leaves the bare time element for callers that place it themselves',
      fn: async function keepsBareTime(): Promise<void> {
        expect(
          prettyDate({
            date: FIXTURE_DATE,
            lang: 'en',
          },),
        ).toBe(
          `<time datetime="2026-04-16T10:01:43.000Z">Apr 16, 2026</time>`,
        );
      },
    },),
  ],
},);
