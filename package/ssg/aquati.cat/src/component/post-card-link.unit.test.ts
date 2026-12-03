/**
 Tests that a post card names its link once.
 
 The card emitted the post's title twice: once as the visually hidden overlay
 anchor's text and once as the heading, so assistive technology read the title
 twice (issue 2592). The text now sits in the heading alone, which holds the
 card's link; the overlay keeps the card's click target for a pointer and is kept
 out of the accessibility tree, because an anchor whose text is hidden from
 assistive technology would otherwise be a focus stop with no name.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  postCardCss,
  postCardHtml,
} from '../../dist/final/node/index.mjs';

import type { Post, } from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Card title, distinctive enough that counting its occurrences counts one card's.
 */
const TITLE = 'A post title that appears once';

/**
 Card fixture covering the fields a card renders.
 */
const FIXTURE_POST: Post = {
  lang: 'en',
  name: 'a-post',
  data: {
    title: TITLE,
    description: 'The description a card shows under its title.',
    tags: ['design',],
    published: new Date('2025-02-02T00:00:00.000Z',),
    publishedOffsetMinutes: 0,
    updated: new Date('2025-03-03T00:00:00.000Z',),
    updatedOffsetMinutes: 0,
  },
  body: '',
  filePath: 'src/content/en/a-post.mdx',
  contentHash: 'fixture-content-hash',
};

/**
 Address the card links to.
 */
const CARD_HREF = `/${FIXTURE_POST.lang}/${FIXTURE_POST.name}`;

//endregion Fixtures

//region Helpers

/**
 Counts the occurrences of a substring in a text.
 
 @param haystack - text to search
 
 @param needle - substring to count
 
 @returns number of non-overlapping occurrences
 
 @example
 ```ts
 occurrencesOf('a-a-a', 'a'); // 3
 ```
 */
function occurrencesOf(
  haystack: string,
  needle: string,
): number {
  return haystack
    .split(needle,)
    .length
    - 1;
}

/**
 Returns the markup between one opening tag and its matching closing tag.
 
 @param markup - HTML to search
 
 @param open - opening tag text, such as `<h2>`
 
 @param close - closing tag text, such as `</h2>`
 
 @returns inner markup, or the empty string when the tag is absent
 
 @example
 ```ts
 innerOf('<h2>a</h2>', '<h2>', '</h2>'); // 'a'
 ```
 */
function innerOf(
  markup: string,
  open: string,
  close: string,
): string {
  /**
   Offset where the opening tag starts, or `-1` when absent.
   */
  const start = markup.indexOf(open,);
  if (start === (-1))
    return '';
  /**
   Offset where the matching closing tag starts.
   */
  const end = markup.indexOf(
    close,
    start + open.length,
  );

  return markup.slice(start + open.length, end,);
}

//endregion Helpers

await describe({
  name: 'post card accessible name',
  children: [
    it({
      name: 'carries the title as text exactly once',
      fn: async function carriesTheTitleOnce(): Promise<void> {
        expect(occurrencesOf(
          postCardHtml(FIXTURE_POST,),
          TITLE,
        ),).toBe(1,);
      },
    },),
    it({
      name: 'links to the post from inside the heading',
      fn: async function linksFromInsideTheHeading(): Promise<void> {
        /**
         Markup inside the card's `h2`.
         */
        const heading = innerOf(
          postCardHtml(FIXTURE_POST,),
          '<h2>',
          '</h2>',
        );

        expect(heading,).toContain(`<a href="${CARD_HREF}">${TITLE}</a>`,);
      },
    },),
    it({
      name: 'keeps the overlay in the markup as the pointer target',
      fn: async function keepsTheOverlay(): Promise<void> {
        expect(postCardHtml(FIXTURE_POST,),).toContain(
          `<a class="overlay" href="${CARD_HREF}"`,
        );
      },
    },),
    it({
      name: 'hides the overlay from assistive technology and from the tab order',
      fn: async function hidesTheOverlay(): Promise<void> {
        /**
         The overlay anchor's opening tag.
         */
        const overlay = postCardHtml(FIXTURE_POST,)
          .split('<a class="overlay"',)[1]
          ?? '';

        expect(overlay,).toContain('aria-hidden="true"',);
        expect(overlay,).toContain('tabindex="-1"',);
      },
    },),
    it({
      name: 'exposes exactly one link to the post, and it is in the tab order',
      fn: async function exposesOnePostAnchor(): Promise<void> {
        /**
         Opening tags of the card's anchors that point at the post itself; the
         overlay and the heading's link both do.
         */
        const postAnchors = postCardHtml(FIXTURE_POST,)
          .split('<a ',)
          .slice(1,)
          .map(function openingTag(chunk,) {
            return chunk.slice(0, chunk.indexOf('>',),);
          },)
          .filter(function pointsAtThePost(openingTag,) {
            return openingTag.includes(`href="${CARD_HREF}"`,);
          },);
        /**
         The anchors a screen reader and the tab key can reach.
         */
        const exposed = postAnchors.filter(function isExposed(openingTag,) {
          return !openingTag.includes('tabindex="-1"',)
            && !openingTag.includes('aria-hidden',);
        },);

        expect(postAnchors.length,).toBe(2,);
        expect(exposed.length,).toBe(1,);
      },
    },),
    it({
      name: 'sets the heading link as the title looked before, not as body links look',
      fn: async function stylesTheHeadingLinkAsTitle(): Promise<void> {
        /**
         Generated card stylesheet.
         */
        const styles = postCardCss();

        expect(styles,).toContain(
          '& h2{margin-block-start:0;margin-block-end:0.5rem;font-size:1.25rem;& a{color:inherit;text-decoration-line:none}}',
        );
      },
    },),
  ],
},);
