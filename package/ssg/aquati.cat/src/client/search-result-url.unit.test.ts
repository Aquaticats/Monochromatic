/**
 Tests for the clean-URL rewrite the search dropdown applies to result links.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { cleanResultUrl, } from '../../dist/final/node/index.mjs';

/**
 Marker every Pagefind result URL carries in these cases: the file extension the
 index is built from, which the site's own links never show.
 */
const INDEXED_EXTENSION = '.html';

await describe({
  name: cleanResultUrl.name,
  children: [
    ...([
      ['/en/portfolio-website.html', '/en/portfolio-website',],
      ['/ca/tag/design.html', '/ca/tag/design',],
      ['/magicbread.html', '/magicbread',],
      ['/en/guess-the-tagline.html', '/en/guess-the-tagline',],
    ] as const).map(function cleanFileCase([url, expected,],) {
      return it({
        name: `drops the file name from ${url}`,
        fn: async function dropsFileName(): Promise<void> {
          expect(cleanResultUrl(url,),).toBe(expected,);
          expect(cleanResultUrl(url,),).not.toContain(INDEXED_EXTENSION,);
        },
      },);
    },),
    ...([
      ['/en/index.html', '/en/',],
      ['/ca/index.html', '/ca/',],
      ['/index.html', '/',],
    ] as const).map(function indexCase([url, expected,],) {
      return it({
        name: `keeps the directory of a directory index: ${url}`,
        fn: async function keepsDirectory(): Promise<void> {
          expect(cleanResultUrl(url,),).toBe(expected,);
        },
      },);
    },),
    it({
      name: 'leaves a clean URL alone',
      fn: async function leavesCleanUrl(): Promise<void> {
        expect(cleanResultUrl('/en/about',),).toBe('/en/about',);
      },
    },),
    it({
      name: 'leaves a file that is not HTML alone',
      fn: async function leavesOtherFile(): Promise<void> {
        expect(cleanResultUrl('/resume-aquaticat.pdf',),).toBe('/resume-aquaticat.pdf',);
        expect(cleanResultUrl('/en/index.html.page',),).toBe('/en/index.html.page',);
      },
    },),
    it({
      name: 'keeps a fragment Pagefind reports for a match below the top result',
      fn: async function keepsFragment(): Promise<void> {
        expect(cleanResultUrl('/en/about.html#career-focus',),).toBe('/en/about#career-focus',);
      },
    },),
    it({
      name: 'keeps a query string',
      fn: async function keepsQuery(): Promise<void> {
        expect(cleanResultUrl('/en/tag/design.html?page=2',),).toBe('/en/tag/design?page=2',);
      },
    },),
    it({
      name: 'keeps a query string that holds a fragment character',
      fn: async function keepsFragmentInQuery(): Promise<void> {
        expect(cleanResultUrl('/en/about.html?q=a#b',),).toBe('/en/about?q=a#b',);
      },
    },),
    it({
      name: 'leaves the empty string empty',
      fn: async function leavesEmpty(): Promise<void> {
        expect(cleanResultUrl('',),).toBe('',);
      },
    },),
  ],
},);
