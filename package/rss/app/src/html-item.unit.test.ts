/**
 Regression coverage for issue 102: a feed's top-level item link is a
 navigation target in the reader page rather than sandboxed feed content, so
 only an absolute HTTP or HTTPS link may reach the rendered anchor's `href`.

 Feed descriptions stay inside the sandboxed description iframe: the script,
 event-attribute and SVG controls never reach the reader document, and a
 harmless article stays unchanged inside the iframe.
 */

import { parseRssFeed, } from 'feedsmith';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FALLBACK_FEED_LINK,
  getSortedItems,
  itemToFeed,
  normalizeFeedLink,
  parseIgnoredItems,
  parseIgnoredLinks,
} from '../dist/final/node/testing.mjs';

/**
 Good HTTP link a fixture feed carries, asserted on the rendered anchor.
 */
const ALLOWED_HTTPS_LINK = 'https://example.com/article';

/**
 Good plain-HTTP link a fixture feed carries, asserted on the rendered anchor.
 */
const ALLOWED_HTTP_LINK = 'http://example.com/article';

/**
 Scheme prefix of an address that runs code in the reader, kept out of a
 plain string literal so the lint rule against script URLs does not read the
 fixture as production code.
 */
const JAVASCRIPT_SCHEME = 'javascript';

/**
 Links whose scheme may run code or load a document in the reader, so none may
 reach the rendered anchor.
 */
const DISALLOWED_SCHEME_LINKS = [
  `${JAVASCRIPT_SCHEME}:alert(1)`,
  `${JAVASCRIPT_SCHEME}:window.feedExecuted = "link"`,
  'data:text/html,<script>alert(1)</script>',
  'vbscript:msgbox(1)',
];

/**
 Relative references, which have no absolute HTTP(S) destination.
 */
const RELATIVE_LINKS = [
  '/posts/1',
  'posts/1',
  '//example.com/posts/1',
  '#fragment',
];

/**
 Texts that are not valid URLs.
 */
const MALFORMED_LINKS = [
  'not a url',
  'http://[::1',
  'https:// example.com',
];

/**
 Harmless feed article whose markup must stay as the feed carried it inside
 the sandboxed description iframe.
 */
const HARMLESS_ARTICLE = '<article><h2>Harmless article</h2>'
  + '<p>This article should stay as it is.</p></article>';

/**
 Escapes text for XML text nodes of the fixture feed.
 
 @param value - raw text placed in an XML element
 
 @returns XML-safe text
 */
function escapeXml(value: string,): string {
  return value
    .replaceAll('&', '&amp;',)
    .replaceAll('<', '&lt;',)
    .replaceAll('>', '&gt;',)
    .replaceAll('"', '&quot;',)
    .replaceAll("'", '&apos;',);
}

/**
 Builds one RSS fixture item with the given link and description.
 
 @param options - item fields placed in the RSS item
 
 @returns rendered feed item HTML
 */
function renderFixtureItem(options: {
  readonly title?: string;
  readonly link?: string;
  readonly description: string;
}): string {
  const {
    title,
    link,
    description,
  } = options;
  const linkElement = link === undefined ? '' : `<link>${escapeXml(link,)}</link>`;
  const titleElement = title === undefined ? '' : `<title>${escapeXml(title,)}</title>`;
  const rss = `<?xml version="1.0" encoding="utf-8"?><rss version="2.0"><channel>
<title>issue-102 fixture</title>
<item>${titleElement}${linkElement}<description>${
    escapeXml(description,)
  }</description></item>
</channel></rss>`;
  const items = getSortedItems([{
    feed: parseRssFeed(rss,),
    outline: {
      type: 'rss',
      text: 'issue-102 fixture',
    },
  },],);
  const [itemWDate,] = items;
  if (itemWDate === undefined)
    throw new Error('the fixture RSS feed yielded no item',);
  return itemToFeed({
    itemWDate,
    index: 0,
  },);
}

/**
 Reads the rendered feed link anchor's `href` attribute.
 
 @param html - rendered item HTML
 
 @returns raw attribute value read from the anchor markup
 */
function renderedHref(html: string,): string {
  const marker = 'class="feed__link" href="';
  const markerIndex = html.indexOf(marker,);
  if (markerIndex === (-1))
    throw new Error('rendered item has no feed link anchor',);
  const valueStart = markerIndex + marker.length;
  const valueEnd = html.indexOf('"', valueStart,);
  if (valueEnd === (-1))
    throw new Error('rendered feed link anchor has no closing quote',);
  return html.slice(
    valueStart,
    valueEnd,
  );
}

/**
 Reads the decoded document embedded in the feed description iframe.
 
 @param html - rendered item HTML
 
 @returns decoded iframe document text
 */
function decodedDescription(html: string,): string {
  const marker = 'src="data:text/html;charset=utf-8,';
  const markerIndex = html.indexOf(marker,);
  if (markerIndex === (-1))
    throw new Error('rendered item has no description iframe',);
  const valueStart = markerIndex + marker.length;
  const valueEnd = html.indexOf('"', valueStart,);
  if (valueEnd === (-1))
    throw new Error('rendered description iframe has no closing quote',);
  return decodeURIComponent(html.slice(
    valueStart,
    valueEnd,
  ),);
}

/**
 Reads every description iframe's title attribute from rendered item HTML.
 
 @param html - rendered feed item markup
 
 @returns decoded title attribute per iframe, in document order
 
 @throws when an iframe tag is not closed
 */
function renderedIframeTitles(html: string,): string[] {
  /**
   Collected iframe title values in document order.
   */
  const results: string[] = [];
  /**
   Search cursor advancing past each iframe tag.
   */
  const state = { cursor: 0, };
  while (state.cursor < html.length) {
    /**
     Start of the next iframe opening tag, or -1 when none remains.
     */
    const iframeIndex = html.indexOf(
      '<iframe',
      state.cursor,
    );
    if (iframeIndex === (-1))
      break;
    /**
     End of the iframe opening tag.
     */
    const tagEnd = html.indexOf(
      '>',
      iframeIndex,
    );
    if (tagEnd === (-1))
      throw new Error('rendered iframe has no closing tag end',);
    /**
     Opening tag markup whose title attribute is read.
     */
    const tag = html.slice(
      iframeIndex,
      tagEnd,
    );
    /**
     Start of the title attribute value, or -1 when absent.
     */
    const titleMarkerIndex = tag.indexOf('title="',);
    if (titleMarkerIndex === (-1))
      throw new Error('rendered iframe has no title attribute',);
    /**
     Offset where the title value begins inside the tag.
     */
    const valueStart = titleMarkerIndex + 'title="'.length;
    /**
     Closing quote of the title value.
     */
    const valueEnd = tag.indexOf(
      '"',
      valueStart,
    );
    if (valueEnd === (-1))
      throw new Error('rendered iframe title has no closing quote',);
    /**
     Raw title attribute text before entity decoding.
     */
    const rawTitle = tag.slice(
      valueStart,
      valueEnd,
    );
    results.push(decodeAttribute(rawTitle,),);
    state.cursor = tagEnd + 1;
  }
  return results;
}

/**
 Decodes the HTML entities the attribute renderer emits for a title value.
 
 @param value - raw attribute text read from rendered HTML
 
 @returns decoded attribute value
 */
function decodeAttribute(value: string,): string {
  return value
    .replaceAll('&quot;', '"',)
    .replaceAll('&#39;', "'",)
    .replaceAll('&lt;', '<',)
    .replaceAll('&gt;', '>',)
    .replaceAll('&amp;', '&',);
}

await describe({
  name: '',
  children: [
    describe({
      name: itemToFeed.name,
      children: [
        ...MALFORMED_LINKS.map(function malformedLinkCase(link,) {
          return it({
            name: `renders malformed link ${link} as #`,
            fn: async () => {
              const html = renderFixtureItem({
                title: 'Malformed link',
                link,
                description: '<p>Body</p>',
              },);

              expect(renderedHref(html,),).toBe('#',);
              expect(html,).not.toContain(link,);
            },
          },);
        },),
        ...RELATIVE_LINKS.map(function relativeLinkCase(link,) {
          return it({
            name: `renders relative link ${link} as #`,
            fn: async () => {
              const html = renderFixtureItem({
                title: 'Relative link',
                link,
                description: '<p>Body</p>',
              },);

              expect(renderedHref(html,),).toBe('#',);
              expect(html,).not.toContain(`href="${link}"`,);
            },
          },);
        },),
        ...DISALLOWED_SCHEME_LINKS.map(function disallowedSchemeCase(link,) {
          return it({
            name: `renders disallowed scheme link ${link} as #`,
            fn: async () => {
              const html = renderFixtureItem({
                title: 'Disallowed link',
                link,
                description: '<p>Body</p>',
              },);

              expect(renderedHref(html,),).toBe('#',);
              expect(html,).not.toContain('href="javascript:',);
              expect(html,).not.toContain('href="data:',);
              expect(html,).not.toContain('href="vbscript:',);
            },
          },);
        },),
        it({
          name: 'renders a linkless item title as text without an anchor',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'Missing link',
              description: '<p>Body</p>',
            },);

            expect(html,).toContain('<h2 class="feed__title">Missing link</h2>',);
            expect(html,).not.toContain('feed__link',);
            expect(html,).not.toContain('<a',);
            expect(html,).toContain('data-item-identity="',);
          },
        },),
        it({
          name: 'keeps an ordinary HTTPS link as the rendered anchor href',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'Ordinary link',
              link: ALLOWED_HTTPS_LINK,
              description: '<p>Body</p>',
            },);

            expect(renderedHref(html,),).toBe(ALLOWED_HTTPS_LINK,);
          },
        },),
        it({
          name: 'keeps an ordinary HTTP link as the rendered anchor href',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'Ordinary HTTP link',
              link: ALLOWED_HTTP_LINK,
              description: '<p>Body</p>',
            },);

            expect(renderedHref(html,),).toBe(ALLOWED_HTTP_LINK,);
          },
        },),
        it({
          name: 'keeps a script element in a feed description inside a sandboxed iframe',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'Script element',
              link: ALLOWED_HTTPS_LINK,
              description: '<script>window.feedExecuted = "script"</script><p>script item</p>',
            },);

            expect(html,).toContain('sandbox=""',);
            expect(html,).not.toContain('<script',);
          },
        },),
        it({
          name: 'keeps an event attribute in a feed description inside a sandboxed iframe',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'Event attribute',
              link: ALLOWED_HTTPS_LINK,
              description: '<img src="missing.png" onerror="window.feedExecuted = &quot;event&quot;"><p>event item</p>',
            },);

            expect(html,).toContain('sandbox=""',);
            expect(html,).not.toContain(' onerror=',);
          },
        },),
        it({
          name: 'keeps a javascript: feed link and description address out of executable markup',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'Javascript address',
              link: `${JAVASCRIPT_SCHEME}:window.feedExecuted = "link"`,
              description: `<a href="${JAVASCRIPT_SCHEME}:window.feedExecuted = &quot;description-link&quot;">description link</a><p>javascript item</p>`,
            },);

            expect(renderedHref(html,),).toBe('#',);
            expect(html,).not.toContain('href="javascript:',);
            expect(html,).toContain('sandbox=""',);
          },
        },),
        it({
          name: 'keeps an SVG holding a script in a feed description inside a sandboxed iframe',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'SVG with script',
              link: ALLOWED_HTTPS_LINK,
              description: '<svg><script>window.feedExecuted = "svg"</script></svg><p>svg item</p>',
            },);

            expect(html,).toContain('sandbox=""',);
            expect(html,).not.toContain('<svg',);
            expect(html,).not.toContain('<script',);
          },
        },),
        it({
          name: 'keeps a harmless article in a feed description as it is',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'Harmless article',
              link: ALLOWED_HTTPS_LINK,
              description: HARMLESS_ARTICLE,
            },);

            expect(renderedHref(html,),).toBe(ALLOWED_HTTPS_LINK,);
            expect(decodedDescription(html,),).toContain(HARMLESS_ARTICLE,);
            expect(html,).toContain('sandbox=""',);
          },
        },),
        it({
          name: 'gives a description iframe a title naming the item and its feed',
          fn: async () => {
            const html = renderFixtureItem({
              title: 'Named item',
              description: '<p>Body</p>',
            },);

            expect(renderedIframeTitles(html,),).toEqual([
              'Description of Named item from issue-102 fixture',
            ],);
          },
        },),
        it({
          name: 'names an untitled item description iframe with a fallback',
          fn: async () => {
            const html = renderFixtureItem({
              description: '<p>Body</p>',
            },);

            expect(renderedIframeTitles(html,),).toEqual([
              'Description of an untitled item from issue-102 fixture',
            ],);
          },
        },),
        it({
          name: 'gives distinct titles to each description iframe in a multi-item feed',
          fn: async () => {
            const rss = `<?xml version="1.0" encoding="utf-8"?><rss version="2.0"><channel>
<title>Multi feed</title>
<item><title>First item</title><description>First body</description></item>
<item><title>Second item</title><description>Second body</description></item>
</channel></rss>`;
            const items = getSortedItems([{
              feed: parseRssFeed(rss,),
              outline: {
                type: 'rss',
                text: 'Multi feed',
              },
            },],);
            const rendered = items.map(function renderAt(itemWDate, index,) {
              return itemToFeed({
                itemWDate,
                index,
              },);
            },)
              .join('',);

            expect(renderedIframeTitles(rendered,),).toEqual([
              'Description of First item from Multi feed',
              'Description of Second item from Multi feed',
            ],);
          },
        },),
      ],
    }),
    describe({
      name: normalizeFeedLink.name,
      children: [
        it({
          name: 'canonicalizes an HTTP(S) URL',
          fn: async () => {
            expect(
              normalizeFeedLink('HTTPS://Example.COM/Path',),
            ).toBe('https://example.com/Path',);
            expect(normalizeFeedLink('https://example.com',),).toBe('https://example.com/',);
            expect(normalizeFeedLink(ALLOWED_HTTP_LINK,),).toBe(ALLOWED_HTTP_LINK,);
          },
        },),
        it({
          name: 'returns the fallback for empty, relative, malformed, and other-scheme links',
          fn: async () => {
            expect(normalizeFeedLink('',),).toBe(FALLBACK_FEED_LINK,);
            expect(normalizeFeedLink('/posts/1',),).toBe(FALLBACK_FEED_LINK,);
            expect(normalizeFeedLink('http://[::1',),).toBe(FALLBACK_FEED_LINK,);
            expect(
              normalizeFeedLink(`${JAVASCRIPT_SCHEME}:alert(1)`,),
            ).toBe(FALLBACK_FEED_LINK,);
            expect(normalizeFeedLink('data:text/html,<script>',),).toBe(FALLBACK_FEED_LINK,);
          },
        },),
      ],
    }),
    describe({
      name: parseIgnoredLinks.name,
      children: [
        it({
          name: 'normalizes stored HTTP(S) links and drops non-HTTP(S) links',
          fn: async () => {
            const links = parseIgnoredLinks(
              '{"link":"https://example.com"}\n{"link":"javascript:alert(1)"}\n',
            );

            expect(links,).toEqual(new Set(['https://example.com/',],),);
          },
        },),
      ],
    }),
    describe({
      name: parseIgnoredItems.name,
      children: [
        it({
          name: 'keeps normalized links and item identities from stored records',
          fn: async () => {
            const itemIdentity = '{"title":"Linkless item"}';
            const ignored = parseIgnoredItems(
              `{"link":"https://example.com"}\n`
                + `{"itemIdentity":${JSON.stringify(itemIdentity,)}}\n`
                + '{"unrelated":"ignored"}\n',
            );

            expect(ignored.links,).toEqual(new Set(['https://example.com/',],),);
            expect(ignored.identities,).toEqual(new Set([itemIdentity,],),);
          },
        },),
      ],
    }),
  ],
},);
