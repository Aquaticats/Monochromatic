/**
 The site's own not-found page.

 One page serves every missing address on every name the site answers at,
 so it is written once, in English, and contains no path-specific text:
 a heading, one line saying the page is not here, and a link home.
 */
import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';

import { i18n, } from '../i18n/index.ts';

import { pageLayout, } from '../template/layout.ts';

/**
 Locale the single not-found page is written in.

 Every other page is written once per locale, but a missing address is served
 to a reader whose language the server does not know, and one page cannot be
 written in three languages, so the site's own choice is English.
 */
export const NOT_FOUND_PAGE_LANG = 'en' as const;

/**
 Generates the not-found page the server answers a missing address with.

 @param canonicalUrl - canonical URL written into the page's head

 @returns complete HTML document for `dist/404.html`

 @example
 ```ts
 const html = notFoundPage({ canonicalUrl: 'https://aquati.cat/404.html' });
 ```
 */
export function notFoundPage(
  { canonicalUrl, }: { readonly canonicalUrl: string; },
): string {
  /**
   Locale this page is written in; see {@link NOT_FOUND_PAGE_LANG}.
   */
  const lang = NOT_FOUND_PAGE_LANG;

  /**
   Heading naming what happened, and the page's title.
   */
  const title = i18n.label(
    lang,
    'notFoundTitle',
  );

  /**
   Body line explaining the missing page.
   */
  const body = i18n.label(
    lang,
    'notFoundBody',
  );

  /**
   Main element tree composed before the page layout wraps it with `<head>` and friends.
   */
  const content = h({
    tag: 'main',
    children: [
      h({
        tag: 'h1',
        text: title,
      },),
      h({
        tag: 'p',
        text: body,
      },),
      h({
        tag: 'p',
        children: [h({
          tag: 'a',
          attrs: { href: '/', },
          text: i18n.label(
            lang,
            'siteName',
          ),
        },),],
      },),
    ],
  },);

  return pageLayout({
    title,
    lang,
    content,
    description: body,
    canonicalUrl,
  },);
}
