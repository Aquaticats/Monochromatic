/**
 Regression coverage for issue 316: a linkless item has no navigation link, so
 its dismissal must travel by a stable rendered identity that the server also
 filters on, and the reader's own URL never becomes an item link.
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { parseRssFeed, } from 'feedsmith';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  getIndexHtmlBody,
  getSortedItems,
  ignore,
  itemToFeed,
} from '../dist/final/node/testing.mjs';

/**
 File name the ignore endpoint appends records to.
 */
const RECORD_FILE = 'api.jsonl';

/**
 Linkless title carrying an apostrophe and double quotes so the rendered
 identity crosses the attribute boundary instead of relying on plain text.
 */
const LINKLESS_TITLE = `Linkless "quoted" item's title`;

/**
 Linked item title that must survive a linkless dismissal on the same page.
 */
const LINKED_TITLE = 'Linked item';

/**
 Link carried by the linked item, asserted on the rerendered page.
 */
const LINKED_URL = 'https://example.com/linked';

/**
 Scheme prefix of an address that runs code in the reader, kept out of a
 plain string literal so the lint rule against script URLs does not read the
 fixture as production code.
 */
const JAVASCRIPT_SCHEME = 'javascript';

/**
 Disallowed link carried by the fixture item, which falls back to `#`.
 */
const UNSAFE_LINK = `${JAVASCRIPT_SCHEME}:alert(1)`;

/**
 Disposable ignore directory, removed when the enclosing scope exits.
 */
type DisposableDirectory = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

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
 Creates an ignore directory outside the checkout so the test never touches the
 directory the running server uses.
 
 @returns async-disposable directory handle
 */
async function makeIgnoreDirectory(): Promise<DisposableDirectory> {
  const path = await mkdtemp(join(scratchRoot(), 'rss-linkless-',),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(path, {
        recursive: true,
        force: true,
      },);
    },
  };
}

/**
 Builds a two-item RSS feed whose first item has the given link and whose second
 item is an ordinary linked item.
 
 @param options - item link for the first item, omitted when the item is linkless
 
 @returns dated, sorted fixture items
 */
function fixtureItems(
  options: { readonly link?: string; } = {},
): ReturnType<typeof getSortedItems> {
  const {
    link,
  } = options;
  const linkElement = link === undefined ? '' : `<link>${escapeXml(link,)}</link>`;
  const rss = `<?xml version="1.0" encoding="utf-8"?><rss version="2.0"><channel>
<title>Fixture feed</title>
<description>Fixture feed description</description>
<item>
<title>${escapeXml(LINKLESS_TITLE,)}</title>${linkElement}
<description><p>Linkless body</p></description>
<pubDate>Mon, 06 Jan 2025 23:00:00 GMT</pubDate>
</item>
<item>
<title>${escapeXml(LINKED_TITLE,)}</title><link>${escapeXml(LINKED_URL,)}</link>
<description><p>Linked body</p></description>
<pubDate>Mon, 06 Jan 2025 10:00:00 GMT</pubDate>
</item>
</channel></rss>`;
  return getSortedItems([{
    feed: parseRssFeed(rss,),
    outline: {
      type: 'rss',
      text: 'Fixture feed',
    },
  },],);
}

/**
 Builds a POST request the ignore endpoint accepts as a record.
 
 @param body - text sent as the request body
 
 @returns request carrying that body
 */
function postIgnore(body: string,): Request {
  return new Request(
    'http://localhost/api/ignore/new',
    {
      method: 'POST',
      body,
    },
  );
}

/**
 Decodes the HTML entities the attribute renderer emits for an identity value.
 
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

/**
 Reads the rendered metadata identity attribute from a rendered feed item.
 
 @param html - rendered item HTML
 
 @returns decoded identity attribute value
 
 @throws when the rendered item carries no identity attribute
 */
function renderedIdentity(html: string,): string {
  const marker = 'data-item-identity="';
  const markerIndex = html.indexOf(marker,);
  if (markerIndex === (-1))
    throw new Error('rendered item has no item identity attribute',);
  const valueStart = markerIndex + marker.length;
  const valueEnd = html.indexOf('"', valueStart,);
  if (valueEnd === (-1))
    throw new Error('rendered item identity attribute has no closing quote',);
  return decodeAttribute(html.slice(
    valueStart,
    valueEnd,
  ),);
}

/**
 Splits raw JSONL text into the parsed records it holds.
 
 @param text - raw JSONL text read from the ignore file
 
 @returns parsed records, in file order
 */
function parseRecords(text: string,): unknown[] {
  return text
    .split('\n',)
    .filter(function nonEmpty(line,) {
      return line.length > 0;
    },)
    .map(function parseLine(line,) {
      return JSON.parse(line,) as unknown;
    },);
}

await describe({
  name: '',
  children: [
    describe({
      name: getIndexHtmlBody.name,
      children: [
        it({
          name: 'hides a dismissed linkless item after rerender without persisting the reader URL',
          fn: async () => {
            await using directory = await makeIgnoreDirectory();
            const items = fixtureItems();
            const [linklessItem,] = items;
            if (linklessItem === undefined)
              throw new Error('the fixture RSS feed yielded no first item',);
            const rendered = itemToFeed({
              itemWDate: linklessItem,
              index: 0,
            },);
            const itemIdentity = renderedIdentity(rendered,);

            expect(rendered,).not.toContain('<a',);
            const response = await ignore({
              request: postIgnore(JSON.stringify({ itemIdentity, },),),
              directory: directory.path,
            },);
            const text = await readFile(
              join(
                directory.path,
                RECORD_FILE,
              ),
              'utf8',
            );
            const records = parseRecords(text,);

            expect(response.status,).toBe(200,);
            expect(records,).toEqual([{ itemIdentity, },],);
            expect(text,).not.toContain('http://localhost');
            expect(text,).not.toContain('/#');
            expect(text,).not.toContain('"link"');

            const html = await getIndexHtmlBody({
              items,
              directory: directory.path,
            },);

            expect(html,).not.toContain('Linkless',);
            expect(html,).toContain(LINKED_TITLE,);
            expect(html,).toContain(`href="${LINKED_URL}"`,);
          },
        },),
        it({
          name: 'hides a dismissed item whose unsafe link falls back to #',
          fn: async () => {
            await using directory = await makeIgnoreDirectory();
            const items = fixtureItems({ link: UNSAFE_LINK, },);
            const [fallbackItem,] = items;
            if (fallbackItem === undefined)
              throw new Error('the fixture RSS feed yielded no first item',);
            const rendered = itemToFeed({
              itemWDate: fallbackItem,
              index: 0,
            },);
            const itemIdentity = renderedIdentity(rendered,);

            expect(rendered,).toContain('class="feed__link" href="#"',);
            await ignore({
              request: postIgnore(JSON.stringify({ itemIdentity, },),),
              directory: directory.path,
            },);
            const html = await getIndexHtmlBody({
              items,
              directory: directory.path,
            },);

            expect(html,).not.toContain('Linkless',);
            expect(html,).toContain(LINKED_TITLE,);
            expect(html,).not.toContain(UNSAFE_LINK,);
          },
        },),
      ],
    },),
  ],
},);
