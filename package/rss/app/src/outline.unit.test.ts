/**
 Regression coverage for issue 2633: OPML outline extraction unwrapped exactly
 one nesting level, so feeds listed directly under `body` and feeds three or
 more levels deep were silently dropped, and a leaf outline missing `xmlUrl`
 outside that single level never warned.
 */

import { logger, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { getOutlinesFromOpmls, } from '../dist/final/node/testing.mjs';

/**
 OPML source URL whose body is served by the stubbed fetch.
 */
const SOURCE_URL = 'https://source.example/list.opml';

/**
 Feed directly under `body`, the shape exporters commonly produce.
 */
const DIRECT_FEED = {
  text: 'Direct',
  xmlUrl: 'https://direct.example/feed.xml',
};

/**
 Feed inside one category outline.
 */
const ONE_LEVEL_FEED = {
  text: 'Inner',
  xmlUrl: 'https://inner.example/feed.xml',
};

/**
 Feed nested three levels deep under category and subcategory outlines.
 */
const DEEP_FEED = {
  text: 'Deep',
  xmlUrl: 'https://deep.example/feed.xml',
};

/**
 OPML document mixing direct, category, deeply nested, and url-less outlines.
 */
const MIXED_OPML = `<?xml version="1.0"?><opml version="2.0"><body>
  <outline text="${DIRECT_FEED.text}" type="rss" xmlUrl="${DIRECT_FEED.xmlUrl}"/>
  <outline text="Category">
    <outline text="${ONE_LEVEL_FEED.text}" type="rss" xmlUrl="${ONE_LEVEL_FEED.xmlUrl}"/>
  </outline>
  <outline text="TopCategory">
    <outline text="Subcategory">
      <outline text="${DEEP_FEED.text}" type="rss" xmlUrl="${DEEP_FEED.xmlUrl}"/>
    </outline>
  </outline>
  <outline text="DirectWithoutUrl"/>
  <outline text="MissingCategory">
    <outline text="DeepWithoutUrl"/>
  </outline>
</body></opml>`;

await describe({
  name: getOutlinesFromOpmls.name,
  concurrency: 1,
  children: [
    it({
      name: 'keeps feeds directly under body and at any nesting depth in document order',
      fn: async ctx => {
        ctx.sinon
          .stub(globalThis, 'fetch',)
          .value(async function stubOpmlFetch() {
            return new Response(MIXED_OPML, { status: 200, },);
          } as typeof fetch,);

        const outlines = await getOutlinesFromOpmls([SOURCE_URL,],);
        await logger.flush();

        expect(outlines.map(function outlineText(outline,) {
          return outline.text;
        },),).toEqual([
          DIRECT_FEED.text,
          ONE_LEVEL_FEED.text,
          DEEP_FEED.text,
        ],);
        expect(outlines.map(function outlineUrl(outline,) {
          return outline.xmlUrl;
        },),).toEqual([
          DIRECT_FEED.xmlUrl,
          ONE_LEVEL_FEED.xmlUrl,
          DEEP_FEED.xmlUrl,
        ],);
      },
    },),
    it({
      name: 'warns for url-less leaf outlines at the top and below categories, and not for category outlines',
      fn: async ctx => {
        /**
         Rendered warn lines the console sink emits while the stub is active.
         */
        const lines: string[] = [];
        ctx.sinon
          .stub(console, 'warn',)
          .callsFake((...args: unknown[]) => {
            lines.push(args.map(String,).join(' ',),);
          },);
        ctx.sinon
          .stub(globalThis, 'fetch',)
          .value(async function stubOpmlFetch() {
            return new Response(MIXED_OPML, { status: 200, },);
          } as typeof fetch,);

        await getOutlinesFromOpmls([SOURCE_URL,],);
        await logger.flush();

        const warnings = lines.join('\n',);
        expect(warnings,).toContain('outline DirectWithoutUrl has no xmlUrl',);
        expect(warnings,).toContain('outline DeepWithoutUrl has no xmlUrl',);
        expect(warnings,).not.toContain('outline Category has no xmlUrl',);
        expect(warnings,).not.toContain('outline TopCategory has no xmlUrl',);
        expect(warnings,).not.toContain('outline Subcategory has no xmlUrl',);
        expect(warnings,).not.toContain('outline MissingCategory has no xmlUrl',);
      },
    },),
  ],
},);
