/**
 Regression coverage for issue 324: the reader page's head carried no title
 element, so tabs, history entries and bookmarks named only the URL.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { serveIndex, } from '../dist/final/node/testing.mjs';

/**
 Title text the served reader document must carry.
 */
const EXPECTED_TITLE = 'RSS Reader';

/**
 Opening and closing markers of a title element in generated markup.
 */
const TITLE_OPEN = '<title';
const TITLE_CLOSE = '</title>';

/**
 Collects the trimmed text of every title element in a document.
 
 @param html - complete document text
 
 @returns one title text per title element, in document order
 
 @throws when a title element is not closed
 */
function titleElementTexts(html: string,): string[] {
  /**
   Collected title texts in document order.
   */
  const results: string[] = [];
  /**
   Search state whose cursor advances past each closed title element.
   */
  const state = { cursor: 0, };
  while (state.cursor < html.length) {
    /**
     Start of the next opening title marker, or -1 when none remains.
     */
    const openIndex = html.indexOf(
      TITLE_OPEN,
      state.cursor,
    );
    if (openIndex === (-1))
      break;
    /**
     End of the opening tag, where its text begins.
     */
    const openEnd = html.indexOf(
      '>',
      openIndex,
    );
    if (openEnd === (-1))
      throw new Error('title opening tag has no end',);
    /**
     Start of the closing marker after the opening tag.
     */
    const closeIndex = html.indexOf(
      TITLE_CLOSE,
      openEnd + 1,
    );
    if (closeIndex === (-1))
      throw new Error('title element has no closing tag',);
    results.push(html.slice(
      openEnd + 1,
      closeIndex,
    )
      .trim(),);
    state.cursor = closeIndex + TITLE_CLOSE.length;
  }
  return results;
}

await describe({
  name: serveIndex.name,
  children: [
    it({
      name: 'renders exactly one non-empty title element in the served document',
      fn: async () => {
        /**
         Response whose body is the complete document assembled around the feed body.
         */
        const response = await serveIndex({
          getHtmlBody: async function emptyBody(): Promise<string> {
            return '<ol class="feeds"></ol>';
          },
        },);
        /**
         Complete document text read from the response.
         */
        const html = await response.text();
        /**
         Every title element matched in the document.
         */
        const titleTexts = titleElementTexts(html,);

        expect(titleTexts,).toHaveLength(1,);
        expect(titleTexts[0],).toBe(EXPECTED_TITLE,);
      },
    },),
  ],
},);
