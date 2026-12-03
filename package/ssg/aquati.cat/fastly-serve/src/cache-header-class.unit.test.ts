/**
 The cache classes fastly.aquati.cat's app puts on what it serves.

 The publisher this app runs cannot send three of the four values the site promises: measured under Fastly's local
 Compute server on this site's own `dist/`, it sends no `Cache-Control` on HTML, feeds, the search index and the
 manifest, `max-age=31536000` without `public` or `immutable` on a static item, and `no-store` on an error
 (`package/ssg/aquati.cat/VETTING.fastly-static-publisher-2026-12-03.md`, "What the configuration can and cannot
 express"). So `src/cache-header-class.js` decides them, and these are its controls. The names each case uses are the
 names the vetting's own probes read back from a build of this site.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  IMMUTABLE_CACHE_CONTROL,
  REVALIDATE_CACHE_CONTROL,
  cacheControlForPath,
  withCacheControl,
} from './cache-header-class.js';

/**
 Paths whose last segment carries a content fingerprint, as the build writes them: the vetting's own probes named the
 font, the favicon, the photograph and the exported PDF, and the design's manifest example names the stylesheet.
 */
const FINGERPRINTED_PATHS = [
  '/styles.ff45fb5dc8.css',
  '/inter.9bd29393b1.woff2',
  '/favicon.afd4366fab.svg',
  '/glass-house.c6fc35a8b1.jpg',
  '/resume-no-pii.1b9eea04ad.pdf',
];

/**
 Paths that carry no fingerprint, in every shape the site serves: a clean URL, a flat page, a language index, a feed,
 the search index, the manifest, the robots file and the build manifest itself.
 */
const REVALIDATED_PATHS = [
  '/',
  '/en',
  '/en/',
  '/en/about',
  '/en/about.html',
  '/ca',
  '/en/rss.xml',
  '/ca/rss.xml',
  '/pagefind/pagefind-entry.json',
  '/manifest.webmanifest',
  '/robots.txt',
  '/site-build.json',
];

/**
 Fingerprint-shaped names that are not one, and so must never be pinned for a year: nine digits, thirteen digits, and
 digits that are not lowercase hex. Each differs from a real fingerprint by one thing only.
 */
const ALMOST_FINGERPRINTED_PATHS = [
  '/styles.ff45fb5dc.css',
  '/styles.ff45fb5dc8ab.css',
  '/styles.FF45FB5DC8.css',
  '/styles.ff45fb5dcz.css',
];

await describe({
  name: '',
  children: [
    describe({
      name: cacheControlForPath.name,
      children: [
        ...FINGERPRINTED_PATHS.map(function mapFingerprinted(path,) {
          return it({
            name: `pins ${path} for a year`,
            fn: async () => {
              expect(cacheControlForPath(path,),).toBe(IMMUTABLE_CACHE_CONTROL,);
            },
          },);
        },),
        ...REVALIDATED_PATHS.map(function mapRevalidated(path,) {
          return it({
            name: `revalidates ${path}`,
            fn: async () => {
              expect(cacheControlForPath(path,),).toBe(REVALIDATE_CACHE_CONTROL,);
            },
          },);
        },),
        ...ALMOST_FINGERPRINTED_PATHS.map(function mapAlmost(path,) {
          return it({
            name: `refuses to pin ${path}`,
            fn: async () => {
              expect(cacheControlForPath(path,),).toBe(REVALIDATE_CACHE_CONTROL,);
            },
          },);
        },),
        it({
          name: 'names the two values the design promises, in its own spelling',
          fn: async () => {
            expect(IMMUTABLE_CACHE_CONTROL,).toBe('public, max-age=31536000, immutable',);
            expect(REVALIDATE_CACHE_CONTROL,).toBe('no-cache',);
          },
        },),
      ],
    },),
    describe({
      name: withCacheControl.name,
      children: [
        it({
          name: 'wears the class on a file it served',
          fn: async () => {
            const served = withCacheControl(
              new Response('body', { headers: { 'content-type': 'text/html', }, },),
              REVALIDATE_CACHE_CONTROL,
            );
            expect(served?.headers.get('cache-control',),).toBe(REVALIDATE_CACHE_CONTROL,);
            expect(await served?.text(),).toBe('body',);
          },
        },),
        it({
          name: 'replaces the publisher\'s own max-age with the immutable class',
          fn: async () => {
            const served = withCacheControl(
              new Response('body', { headers: { 'cache-control': 'max-age=31536000', }, },),
              IMMUTABLE_CACHE_CONTROL,
            );
            expect(served?.headers.get('cache-control',),).toBe(IMMUTABLE_CACHE_CONTROL,);
          },
        },),
        it({
          name: 'keeps the class on a 304, which the publisher drops every override from',
          fn: async () => {
            const notModified = withCacheControl(
              new Response(null, { status: 304, headers: { etag: '"abc"', }, },),
              IMMUTABLE_CACHE_CONTROL,
            );
            expect(notModified?.status,).toBe(304,);
            expect(notModified?.headers.get('cache-control',),).toBe(IMMUTABLE_CACHE_CONTROL,);
          },
        },),
        it({
          name: 'leaves an error\'s no-store alone, so a missing fingerprinted asset cannot be pinned',
          fn: async () => {
            const missing = withCacheControl(
              new Response('not found', { status: 404, headers: { 'cache-control': 'no-store', }, },),
              IMMUTABLE_CACHE_CONTROL,
            );
            expect(missing?.status,).toBe(404,);
            expect(missing?.headers.get('cache-control',),).toBe('no-store',);
          },
        },),
        it({
          name: 'answers nothing for a request no file matched',
          fn: async () => {
            expect(withCacheControl(null, REVALIDATE_CACHE_CONTROL,),).toBeNull();
          },
        },),
      ],
    },),
  ],
},);
