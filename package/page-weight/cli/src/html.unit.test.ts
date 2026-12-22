/**
 Tests for the helpers `html.ts` exports: `firstNonWhitespaceToken` and
 `extractHtmlRefs`.
 
 `firstNonWhitespaceToken` tests lock in the pre-refactor behavior of the
 leading-token scanner so the recursion-to-linear-pass rewrite stays
 behavior-identical: empty and all-whitespace input, the no-whitespace
 whole-string case, leading-whitespace skipping, trailing-whitespace trimming,
 each ASCII whitespace character acting as a boundary, the ASCII-only set (a
 non-breaking space is not a boundary), and long repeated runs that a
 per-character recursion would overflow on a V8 target.
 
 `extractHtmlRefs` tests cover each element form the README lists as an asset
 reference, the conditions a browser applies before fetching a link or source,
 nesting depth, and the document's `<base href>`.
 
 @module
 */

import type {
  Element,
  Root,
} from 'hast';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  extractHtmlRefs,
  extractHtmlRefsFromTree,
  firstNonWhitespaceToken,
} from '../dist/final/node/html.mjs';

/** Run length for the long-input cases; large enough to overflow a per-character recursion on V8, trivial for a linear scan. */
const LONG_RUN = 200_000;

/** Nesting depth for the tree-walk case; large enough to overflow a per-level recursive walk on V8, trivial for a work stack. */
const DEEP_NESTING = 20_000;

await describe({
  name: '',
  children: [
    describe({
      name: firstNonWhitespaceToken.name,
      children: [
        it({
          name: 'returns an empty token for the empty string',
          fn: async () => {
            expect(firstNonWhitespaceToken('',),).toBe('',);
          },
        },),

        it({
          name: 'returns an empty token for an all-whitespace line',
          fn: async () => {
            expect(firstNonWhitespaceToken('   ',),).toBe('',);
          },
        },),

        it({
          name: 'returns an empty token for a line of every ASCII whitespace character',
          fn: async () => {
            expect(firstNonWhitespaceToken(' \t\n\r\f\v',),).toBe('',);
          },
        },),

        it({
          name: 'returns the whole string when there is no whitespace',
          fn: async () => {
            expect(firstNonWhitespaceToken('a.jpg',),).toBe('a.jpg',);
          },
        },),

        it({
          name: 'returns the leading token up to the first space',
          fn: async () => {
            expect(firstNonWhitespaceToken('a.jpg 2x',),).toBe('a.jpg',);
          },
        },),

        it({
          name: 'skips leading whitespace before the token',
          fn: async () => {
            expect(firstNonWhitespaceToken('   a.jpg 2x',),).toBe('a.jpg',);
          },
        },),

        it({
          name: 'skips leading whitespace and ignores trailing whitespace',
          fn: async () => {
            expect(firstNonWhitespaceToken('  a.jpg  ',),).toBe('a.jpg',);
          },
        },),

        it({
          name: 'treats a tab as a token boundary',
          fn: async () => {
            expect(firstNonWhitespaceToken('a\tb',),).toBe('a',);
          },
        },),

        it({
          name: 'treats a newline as a token boundary',
          fn: async () => {
            expect(firstNonWhitespaceToken('a\nb',),).toBe('a',);
          },
        },),

        it({
          name: 'treats a carriage return as a token boundary',
          fn: async () => {
            expect(firstNonWhitespaceToken('a\rb',),).toBe('a',);
          },
        },),

        it({
          name: 'treats a form feed as a token boundary',
          fn: async () => {
            expect(firstNonWhitespaceToken('a\fb',),).toBe('a',);
          },
        },),

        it({
          name: 'treats a vertical tab as a token boundary',
          fn: async () => {
            expect(firstNonWhitespaceToken('a\vb',),).toBe('a',);
          },
        },),

        it({
          name: 'does not treat a non-breaking space as a boundary (ASCII-only set)',
          fn: async () => {
            expect(firstNonWhitespaceToken(`a${String.fromCodePoint(160,)}b`,),).toBe(`a${String.fromCodePoint(160,)}b`,);
          },
        },),

        it({
          name: 'skips a long leading-whitespace run without overflowing the stack',
          fn: async () => {
            expect(firstNonWhitespaceToken(`${' '.repeat(LONG_RUN,)}x`,),).toBe('x',);
          },
        },),

        it({
          name: 'scans a long token run without overflowing the stack',
          fn: async () => {
            expect(
              firstNonWhitespaceToken('a'.repeat(LONG_RUN,),),
            ).toBe('a'.repeat(LONG_RUN,),);
          },
        },),
      ],
    },),

    describe({
      name: extractHtmlRefs.name,
      children: [
        //region Media elements' own src attributes

        it({
          name: 'collects a video element own src attribute',
          fn: async () => {
            expect(
              extractHtmlRefs('<video src="clip.mp4"></video>',).urls,
            ).toEqual(['clip.mp4',],);
          },
        },),

        it({
          name: 'collects an audio element own src attribute',
          fn: async () => {
            expect(
              extractHtmlRefs('<audio src="track.mp3"></audio>',).urls,
            ).toEqual(['track.mp3',],);
          },
        },),

        it({
          name: 'prefers a media element own src over its source children',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<video src="clip.mp4"><source src="alternate.webm"></video>',
              ).urls,
            ).toEqual(['clip.mp4',],);
          },
        },),

        it({
          name: 'collects a video element poster attribute beside its own src',
          fn: async () => {
            expect(
              extractHtmlRefs('<video poster="poster.jpg" src="clip.mp4"></video>',).urls,
            ).toEqual(['clip.mp4', 'poster.jpg',],);
          },
        },),

        it({
          name: 'collects a video element poster attribute beside its selected source child',
          fn: async () => {
            expect(
              extractHtmlRefs('<video poster="poster.jpg"><source src="clip.mp4"></video>',).urls,
            ).toEqual(['clip.mp4', 'poster.jpg',],);
          },
        },),

        it({
          name: 'collects a default-enabled track src inside a video element',
          fn: async () => {
            expect(
              extractHtmlRefs('<video src="clip.mp4"><track default src="subs.vtt"></video>',).urls,
            ).toEqual(['clip.mp4', 'subs.vtt',],);
          },
        },),

        it({
          name: 'collects a default captions track src',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<video src="clip.mp4"><track default kind="captions" src="captions.vtt"></video>',
              ).urls,
            ).toEqual(['clip.mp4', 'captions.vtt',],);
          },
        },),

        it({
          name: 'skips a track that is not default-enabled',
          fn: async () => {
            expect(
              extractHtmlRefs('<video src="clip.mp4"><track src="subs.vtt"></video>',).urls,
            ).toEqual(['clip.mp4',],);
          },
        },),

        it({
          name: 'skips a default metadata track, which a browser does not fetch to render',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<video src="clip.mp4"><track default kind="metadata" src="meta.vtt"></video>',
              ).urls,
            ).toEqual(['clip.mp4',],);
          },
        },),

        //endregion Media elements' own src attributes

        //region Legacy SVG references

        it({
          name: 'collects a use element xlink:href attribute',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<svg><use xlink:href="sprite.svg#icon"></use></svg>',
              ).urls,
            ).toEqual(['sprite.svg#icon',],);
          },
        },),

        it({
          name: 'prefers a use element href over its xlink:href',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<svg><use href="new.svg#icon" xlink:href="old.svg#icon"></use></svg>',
              ).urls,
            ).toEqual(['new.svg#icon',],);
          },
        },),

        //endregion Legacy SVG references

        //region Link relation filtering

        it({
          name: 'skips a link element whose rel is a navigation relationship',
          fn: async () => {
            const html = [
              '<link rel="canonical" href="/canonical.html">',
              '<link rel="alternate" hreflang="fr" href="/fr/">',
              '<link rel="author" href="/author.html">',
              '<link rel="license" href="/license.html">',
              '<link rel="shortlink" href="/short.html">',
            ].join('',);
            expect(extractHtmlRefs(html,).urls,).toEqual([],);
          },
        },),

        it({
          name: 'collects a link element whose rel fetches a rendered resource',
          fn: async () => {
            const html = [
              '<link rel="stylesheet" href="/a.css">',
              '<link rel="icon" href="/favicon.ico">',
              '<link rel="apple-touch-icon" href="/touch.png">',
              '<link rel="preload" href="/font.woff2" as="font">',
              '<link rel="modulepreload" href="/app.js">',
              '<link rel="manifest" href="/manifest.webmanifest">',
            ].join('',);
            expect(extractHtmlRefs(html,).urls,).toEqual([
              '/a.css',
              '/favicon.ico',
              '/touch.png',
              '/font.woff2',
              '/app.js',
              '/manifest.webmanifest',
            ],);
          },
        },),

        it({
          name: 'collects a link element whose rel tokens include shortcut icon',
          fn: async () => {
            expect(
              extractHtmlRefs('<link rel="shortcut icon" href="/favicon.ico">',).urls,
            ).toEqual(['/favicon.ico',],);
          },
        },),

        it({
          name: 'skips a link element with no rel attribute',
          fn: async () => {
            expect(
              extractHtmlRefs('<link href="/a.css">',).urls,
            ).toEqual([],);
          },
        },),

        it({
          name: 'skips an alternate stylesheet link element',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<link rel="alternate stylesheet" title="High contrast" href="/contrast.css">',
              ).urls,
            ).toEqual([],);
          },
        },),

        //endregion Link relation filtering

        //region Source selection and srcset

        it({
          name: 'skips a source whose media query is not the default screen environment',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<picture><source media="(prefers-color-scheme: dark)" srcset="dark.webp"><img src="light.jpg"></picture>',
              ).urls,
            ).toEqual(['light.jpg',],);
          },
        },),

        it({
          name: 'accepts a source whose media value is all or screen',
          fn: async () => {
            const html = [
              '<picture><source media="screen" srcset="screen.webp"><img src="fallback-a.jpg"></picture>',
              '<picture><source media="all" srcset="all.webp"><img src="fallback-b.jpg"></picture>',
            ].join('',);
            expect(
              extractHtmlRefs(html,).urls,
            ).toEqual(['screen.webp', 'all.webp',],);
          },
        },),

        it({
          name: 'skips a source whose media query is false and picks the next source',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<video><source media="(prefers-color-scheme: dark)" src="dark.mp4"><source src="light.mp4"></video>',
              ).urls,
            ).toEqual(['light.mp4',],);
          },
        },),

        it({
          name: 'skips a source whose type is not a browser-renderable media type',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<video><source type="video/avi" src="a.avi"><source type="video/webm" src="b.webm"></video>',
              ).urls,
            ).toEqual(['b.webm',],);
          },
        },),

        it({
          name: 'accepts a source type that carries a codecs parameter',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<video><source type="video/webm; codecs=&quot;vp9&quot;" src="a.webm"></video>',
              ).urls,
            ).toEqual(['a.webm',],);
          },
        },),

        it({
          name: 'picks the first candidate of a source srcset attribute',
          fn: async () => {
            expect(
              extractHtmlRefs(
                '<picture><source srcset="first.webp 1x, second.webp 2x"><img src="fallback.jpg"></picture>',
              ).urls,
            ).toEqual(['first.webp',],);
          },
        },),

        it({
          name: 'picks the first candidate of an img srcset attribute',
          fn: async () => {
            expect(
              extractHtmlRefs('<img srcset="first.jpg 1x, second.jpg 2x" src="fallback.jpg">',).urls,
            ).toEqual(['first.jpg',],);
          },
        },),

        //endregion Source selection and srcset

        //region Nesting depth

        it({
          name: 'walks a deeply nested tree without overflowing the stack',
          fn: async () => {
            /**
             Root of the hand-built tree, nested `DEEP_NESTING` elements deep.
             */
            const root: Root = {
              type: 'root',
              children: [],
            };
            /**
             Deepest element built so far; the next level is appended as its child.
             */
            let deepest: Element = {
              type: 'element',
              tagName: 'div',
              properties: {},
              children: [],
            };
            root.children.push(deepest,);
            for (let level = 1; level < DEEP_NESTING; level += 1) {
              /**
               Element for the next nesting level.
               */
              const child: Element = {
                type: 'element',
                tagName: 'div',
                properties: {},
                children: [],
              };
              deepest.children.push(child,);
              deepest = child;
            }
            deepest.children.push({
              type: 'element',
              tagName: 'img',
              properties: { src: 'deep.png', },
              children: [],
            },);
            expect(
              extractHtmlRefsFromTree(root,).urls,
            ).toEqual(['deep.png',],);
          },
        },),

        //endregion Nesting depth

        //region Document base

        it({
          name: 'reports the first base element href',
          fn: async () => {
            const references = extractHtmlRefs(
              '<base href="/assets/"><base href="/other/"><img src="logo.png">',
            );
            expect(references.baseHref,).toBe('/assets/',);
          },
        },),

        it({
          name: 'omits baseHref when the document has no base element',
          fn: async () => {
            expect(
              extractHtmlRefs('<img src="logo.png">',).baseHref,
            ).toBeUndefined();
          },
        },),

        //endregion Document base
      ],
    },),
  ],
},);
