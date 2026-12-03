/*
 * What `publish-content` publishes, and how the app that reads it answers a request.
 *
 * `rootDir` is the site build this repository's `build` task writes. Three of the settings below carry the vetting's
 * conditions, each measured on this site's own dist/ under Fastly's local Compute server
 * (package/ssg/aquati.cat/VETTING.fastly-static-publisher-2026-12-03.md, "Recommendation"):
 *
 * - condition 2: `.zst` companions are left out. The origin's Caddy serves them through `precompressed`, but a KV Store
 *   that holds them serves 187 public `application/octet-stream` URLs of double-compressed copies, and 187 more items.
 *   This mirror compresses on its own.
 * - condition 3: `.webmanifest` and `.mdx` get content types, because the publisher's own table stops at the formats it
 *   knows and answers `application/octet-stream` for both.
 * - the not-found page and the clean URLs the build's flat files need.
 *
 * The cache classes are not here: the publisher can express only `max-age=31536000` and nothing, so `src/index.js` sets
 * every class itself (`src/cache-header-class.js` says why).
 */

/** @type {import('@fastly/compute-js-static-publish').PublishContentConfig} */
const config = {
  rootDir: '../dist',

  // The build writes `<file>.zst` beside every file it compressed. No visitor asks for one by name, and this mirror's
  // compression is the publisher's own br/gzip.
  assetInclusionTest: (assetKey) => !assetKey.endsWith('.zst'),

  // The not-found page is served as the fallback for a path no file matches, never as a page of its own: the publisher
  // answers `/404.html` with status 404 and the page's body, which is what the origin does too.
  hiddenItems: ['/404.html'],

  contentTypes: [
    { test: /\.webmanifest$/, contentType: 'application/manifest+json', text: true },
    // Not a format the publisher knows. The origin serves these MDX sources with its own default type, and a mirror
    // that answered `application/octet-stream` for a text file would be the difference a visitor sees.
    { test: /\.mdx$/, contentType: 'text/markdown; charset=utf-8', text: true },
  ],

  server: {
    // The build writes flat files: `en/index.html` for a language index, `en/about.html` for a page, and only a
    // directory index needs no suffix.
    autoExt: ['.html'],
    autoIndex: ['index.html'],
    notFoundPageFile: '/404.html',
    // Brotli and gzip, which is what the Compute service negotiates. The origin's zstd cannot be reproduced here.
    allowedEncodings: ['br', 'gzip'],
  },
};

export default config;
