/**
 Tests for the page of other people's sites.

 The page is written once per locale from one list, so each case runs in every
 locale the site builds and reads its expectations from that list and the label
 table rather than typing them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  i18n,
  INTERESTING_SITES,
  INTERESTING_SITES_PAGE_NAME,
  interestingSitesPage,
  locales,
  type Locale,
  PostNamedLikeTheSitesPageError,
  refusePostNamedLikeTheSitesPage,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Origin the fixture pages render their canonical URLs under.
 */
const SITE_ORIGIN = 'https://aquati.cat';

/**
 Renders the page of one locale the way the build does.

 @param lang - locale to render

 @returns rendered page HTML
 */
function pageIn(lang: Locale,): string {
  return interestingSitesPage({
    lang,
    canonicalUrl: `${SITE_ORIGIN}/${lang}/${INTERESTING_SITES_PAGE_NAME}`,
  },);
}

/**
 Writes text the way the page's markup escapes it, so a line with an apostrophe
 matches its rendered form.

 @param text - text as the site list holds it

 @returns the same text with the characters markup escapes replaced
 */
function escapedText(text: string,): string {
  return text
    .replaceAll('&', '&amp;',)
    .replaceAll('<', '&lt;',)
    .replaceAll('>', '&gt;',)
    .replaceAll('"', '&quot;',)
    .replaceAll("'", '&#39;',);
}

/**
 Runs a call that is expected to refuse and returns what it threw.

 @param call - call expected to throw

 @returns the thrown value, or `undefined` when the call returned
 */
function thrownBy(call: () => void,): unknown {
  try {
    call();
  }
  catch (error) {
    return error;
  }

  return undefined;
}

//endregion Fixtures

await describe({
  name: interestingSitesPage.name,
  children: [
    ...locales.map(function headingCase(lang,) {
      return it({
        name: `carries the heading and the intro of ${lang}, in ${lang}`,
        fn: async function carriesLocaleText(): Promise<void> {
          /**
           Rendered page HTML.
           */
          const html = pageIn(lang,);

          expect(html,).toContain(`<h1>${i18n.label(
            lang,
            'interestingSitesTitle',
          )}</h1>`,);
          expect(html,).toContain(`<p>${i18n.label(
            lang,
            'interestingSitesIntro',
          )}</p>`,);
          expect(html,).toContain(`<html lang="${lang}">`,);
        },
      },);
    },),
    ...locales.map(function sitesCase(lang,) {
      return it({
        name: `links every site by its own name, in its own language, with its line in ${lang} and its host`,
        fn: async function linksEverySite(): Promise<void> {
          /**
           Rendered page HTML.
           */
          const html = pageIn(lang,);

          for (const site of INTERESTING_SITES) {
            expect(html,).toContain(`<a href="${site.url}" lang="${site.nameLang}">${site.name}</a>`,);
            expect(html,).toContain(`<p class="description">${escapedText(site.descriptions[lang],)}</p>`,);
            expect(html,).toContain(`<p class="host">${new URL(site.url,).host}</p>`,);
          }
        },
      },);
    },),
    it({
      name: 'lists the sites in the order the list gives them',
      fn: async function keepsTheOrder(): Promise<void> {
        /**
         Where each site's link starts in the English page, in list order.
         */
        const positions = INTERESTING_SITES.map(function positionOf(site,) {
          return pageIn('en',)
            .indexOf(`href="${site.url}"`,);
        },);

        expect(positions,).toEqual(positions.toSorted(function ascending(
          one,
          other,
        ) {
          return one - other;
        },),);
        expect(positions,).not.toContain(-1,);
      },
    },),
    ...locales.map(function switcherCase(lang,) {
      return it({
        name: `points the language switcher at every locale's own copy, from ${lang}`,
        fn: async function switchesToTheSamePage(): Promise<void> {
          /**
           Rendered page HTML.
           */
          const html = pageIn(lang,);

          for (const target of locales) {
            expect(html,).toContain(`href="/${target}/${INTERESTING_SITES_PAGE_NAME}"`,);
          }
        },
      },);
    },),
    it({
      name: 'stays out of the search index',
      fn: async function staysOutOfSearch(): Promise<void> {
        expect(pageIn('en',),).not.toContain('data-pagefind-body',);
      },
    },),
  ],
},);

await describe({
  name: refusePostNamedLikeTheSitesPage.name,
  children: [
    it({
      name: 'refuses posts that include one named like the page',
      fn: async function refusesTheCollision(): Promise<void> {
        /**
         The refusal, captured so its type and the name it carries can be asserted.
         */
        const caught = thrownBy(function collides() {
          refusePostNamedLikeTheSitesPage([
            'about',
            INTERESTING_SITES_PAGE_NAME,
          ],);
        },);

        expect(caught,).toBeInstanceOf(PostNamedLikeTheSitesPageError,);
        expect((caught as PostNamedLikeTheSitesPageError).postName,).toBe(INTERESTING_SITES_PAGE_NAME,);
      },
    },),
    it({
      name: 'lets posts with other names through',
      fn: async function letsOthersThrough(): Promise<void> {
        expect(thrownBy(function noCollision() {
          refusePostNamedLikeTheSitesPage([
            'about',
            `${INTERESTING_SITES_PAGE_NAME}-and-more`,
          ],);
        },),).toBeUndefined();
      },
    },),
  ],
},);
