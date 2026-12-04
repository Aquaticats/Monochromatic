/**
 Tests for the site's own not-found page.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  i18n,
  notFoundPage,
} from '../../dist/final/node/index.mjs';

/**
 Canonical URL the fixture page renders into its head.
 */
const CANONICAL_URL = 'https://aquati.cat/404.html';

/**
 English heading the page must carry, read from the label table rather than typed,
 so a wording change moves the page and this test together.
 */
const TITLE = i18n.label(
  'en',
  'notFoundTitle',
);

/**
 English body line the page must carry, for the same reason.
 */
const BODY = i18n.label(
  'en',
  'notFoundBody',
);

await describe({
  name: notFoundPage.name,
  children: [
    it({
      name: 'carries the heading and the body line in English',
      fn: async function carriesEnglishText(): Promise<void> {
        /**
         Rendered not-found page HTML.
         */
        const html = notFoundPage({ canonicalUrl: CANONICAL_URL, },);

        expect(html,).toContain(`<h1>${TITLE}</h1>`,);
        expect(html,).toContain(`<p>${BODY}</p>`,);
        expect(html,).toContain('<html lang="en">',);
      },
    },),
    it({
      name: 'links home',
      fn: async function linksHome(): Promise<void> {
        /**
         Rendered not-found page HTML.
         */
        const html = notFoundPage({ canonicalUrl: CANONICAL_URL, },);

        expect(html,).toContain(`<a href="/">${i18n.label(
          'en',
          'siteName',
        )}</a>`,);
      },
    },),
    it({
      name: 'stays out of the search index',
      fn: async function staysOutOfSearch(): Promise<void> {
        /**
         Rendered not-found page HTML.
         */
        const html = notFoundPage({ canonicalUrl: CANONICAL_URL, },);

        expect(html,).not.toContain('data-pagefind-body',);
      },
    },),
  ],
},);
