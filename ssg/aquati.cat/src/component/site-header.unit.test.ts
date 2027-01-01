/**
 Tests for the site header's link to the page of other people's sites, and for the
 header controls' touch targets.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  i18n,
  INTERESTING_SITES_PAGE_NAME,
  locales,
  siteHeaderHtml,
  siteHeaderStyles,
  themeToggleStyles,
} from '../../dist/final/node/index.mjs';

/**
 Body of the first rule a stylesheet writes for one selector.

 @param css - stylesheet text

 @param selector - selector whose rule body to read

 @returns declarations between the rule's braces, or the empty string when absent
 */
function ruleBody(
  {
    css,
    selector,
  }: {
    readonly css: string;
    readonly selector: string;
  },
): string {
  /**
   Offset of the selector's opening brace, or `-1` when the stylesheet has no such rule.
   */
  const open = css.indexOf(`${selector}{`,);
  if (open === (-1)) return '';
  /**
   Offset of the first declaration.
   */
  const start = open + selector.length + 1;
  return css.slice(
    start,
    css.indexOf(
      '}',
      start,
    ),
  );
}

await describe({
  name: 'site header',
  children: [
    ...locales.map(function linkCase(lang,) {
      return it({
        name: `links the interesting-sites page of ${lang}, named in ${lang}`,
        fn: async function linksThePage(): Promise<void> {
          /**
           The page's heading, which names the icon link for screen readers and on hover.
           */
          const label = i18n.label(
            lang,
            'interestingSitesTitle',
          );

          expect(siteHeaderHtml({ lang, },),).toContain(
            `<a class="interesting-sites-link" href="/${lang}/${INTERESTING_SITES_PAGE_NAME}" aria-label="${label}" title="${label}">`,
          );
        },
      },);
    },),
    it({
      name: 'hides the link glyph from screen readers, which read the link by its name',
      fn: async function hidesTheGlyph(): Promise<void> {
        /**
         Rendered header HTML.
         */
        const html = siteHeaderHtml({ lang: 'en', },);
        /**
         The link's markup, from its class to its closing tag.
         */
        const link = html.slice(
          html.indexOf('class="interesting-sites-link"',),
          html.indexOf(
            '</a>',
            html.indexOf('class="interesting-sites-link"',),
          ),
        );

        expect(link,).toContain('<span class="material-symbols-outlined" aria-hidden="true">',);
      },
    },),
    it({
      name: 'wraps the nav to a line of its own rather than shrinking a control',
      fn: async function wrapsTheNav(): Promise<void> {
        /**
         Declarations of the header bar.
         */
        const header = ruleBody({
          css: siteHeaderStyles(),
          selector: 'site-header header',
        },);

        expect(header,).toContain('flex-wrap:wrap',);
        expect(ruleBody({
          css: siteHeaderStyles(),
          selector: 'site-header nav',
        },),).toContain('margin-inline-start:auto',);
      },
    },),
    it({
      name: 'gives the interesting-sites link and the theme toggle a touch target in each direction',
      fn: async function sizesTheTargets(): Promise<void> {
        for (const body of [
          ruleBody({
            css: siteHeaderStyles(),
            selector: 'site-header .interesting-sites-link',
          },),
          ruleBody({
            css: themeToggleStyles(),
            selector: 'theme-toggle label',
          },),
        ]) {
          expect(body,).toContain('min-inline-size:',);
          expect(body,).toContain('min-block-size:',);
        }
      },
    },),
  ],
},);
