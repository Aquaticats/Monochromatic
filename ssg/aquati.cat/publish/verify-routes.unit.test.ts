/**
 Tests for the routes a publish check asks about and the asset name it follows.

 The manifest each case reads is this suite's own: four language indexes, one
 page, two tag pages, a not-found page and one fingerprinted stylesheet. So the
 route list is derived from a manifest the test holds in its hand, and each
 assertion says which key a route must answer with.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  SampleRouteError,
  fingerprintedAssetInHtml,
  isSiteBuildManifest,
  routeToServedKey,
  sampleRoutes,
  withoutLeadingSlashes,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Ten hex characters, the shape a content fingerprint has, standing for a build's
 own hash.
 */
const FINGERPRINT = 'ff45fb5dc8';

/**
 The manifest these cases read, shaped as the writer writes one.
 */
const MANIFEST = {
  schemaVersion: 1,
  build: '2026.12.03.041500-4f3a1b2c9d0e',
  commit: '4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c9d0e4f3a',
  builtAt: '2026-12-03T04:15:00Z',
  languages: ['ca', 'en', 'zh',],
  files: {
    '404.html': entry('a',),
    'ca/index.html': entry('b',),
    'ca/tag/design.html': entry('c',),
    'en/about.html': entry('d',),
    'en/index.html': entry('e',),
    'en/tag/design.html': entry('f',),
    'en/tag/tools.html': entry('g',),
    'index.html': entry('h',),
    [`styles.${FINGERPRINT}.css`]: entry('i',),
    'zh/index.html': entry('j',),
  },
};

/**
 One manifest entry, with a digest derived from the letter given.

 @param letter - the letter the digest repeats, so two entries differ

 @returns the entry a manifest holds for one file
 */
function entry(letter: string,): {
  readonly sha256: string;
  readonly bytes: number;
  readonly contentType: string;
  readonly cacheControl: string;
} {
  return {
    sha256: letter.repeat(64,),
    bytes: 100,
    contentType: 'text/html; charset=utf-8',
    cacheControl: 'no-cache',
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: isSiteBuildManifest.name,
      children: [
        it({
          name: 'accepts the manifest this suite hands it',
          fn: async () => {
            expect(isSiteBuildManifest(MANIFEST,),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a value that is not a manifest at all',
          fn: async () => {
            expect(isSiteBuildManifest(undefined,),).toBe(false,);
            expect(isSiteBuildManifest('a manifest',),).toBe(false,);
            expect(isSiteBuildManifest({
              schemaVersion: 1,
            },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: withoutLeadingSlashes.name,
      children: [
        it({
          name: 'answers the route without its leading slashes',
          fn: async () => {
            expect(withoutLeadingSlashes('/en/about',),).toBe('en/about',);
            expect(withoutLeadingSlashes('en/about',),).toBe('en/about',);
          },
        },),
        it({
          name: 'answers the empty string for the root',
          fn: async () => {
            expect(withoutLeadingSlashes('/',),).toBe('',);
          },
        },),
      ],
    },),

    describe({
      name: routeToServedKey.name,
      children: [
        it({
          name: 'resolves the root to the root index',
          fn: async () => {
            expect(routeToServedKey({
              route: '/',
              manifest: MANIFEST,
            },),).toBe('index.html',);
          },
        },),
        it({
          name: 'resolves a language index to its directory index',
          fn: async () => {
            expect(routeToServedKey({
              route: '/en',
              manifest: MANIFEST,
            },),).toBe('en/index.html',);
          },
        },),
        it({
          name: 'resolves a clean page route to its own file',
          fn: async () => {
            expect(routeToServedKey({
              route: '/en/about',
              manifest: MANIFEST,
            },),).toBe('en/about.html',);
          },
        },),
        it({
          name: 'refuses a route the manifest names no file for',
          fn: async () => {
            /**
             The failure an unknown route raised.
             */
            let thrown: unknown;
            try {
              routeToServedKey({
                route: '/en/no-such-page',
                manifest: MANIFEST,
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(SampleRouteError,);
            expect((thrown as Error).message,).toContain('/en/no-such-page',);
          },
        },),
      ],
    },),

    describe({
      name: sampleRoutes.name,
      children: [
        it({
          name: 'asks the four fixed routes and two tag pages the manifest holds',
          fn: async () => {
            /**
             The routes the check would ask for.
             */
            const routes = sampleRoutes({ manifest: MANIFEST, },);
            expect(routes.map(function toRoute(route,) {
              return route.route;
            },),).toStrictEqual([
              '/',
              '/en',
              '/en/about',
              '/ca',
              '/ca/tag/design',
              '/en/tag/design',
            ],);
          },
        },),
        it({
          name: 'answers each route with the key its response must match',
          fn: async () => {
            /**
             The routes the check would ask for.
             */
            const routes = sampleRoutes({ manifest: MANIFEST, },);
            for (const route of routes) {
              expect(MANIFEST.files[route.key as keyof typeof MANIFEST.files],).toBeDefined();
            }
            expect(routes[0]?.key,).toBe('index.html',);
            expect(routes[4]?.key,).toBe('ca/tag/design.html',);
          },
        },),
        it({
          name: 'refuses a build holding fewer tag pages than the check reads',
          fn: async () => {
            /**
             A manifest holding one tag page, which is one short of the sample.
             */
            const thinManifest = {
              ...MANIFEST,
              files: {
                '404.html': entry('a',),
                'en/index.html': entry('e',),
                'en/tag/design.html': entry('f',),
                'index.html': entry('h',),
              },
            };
            /**
             The failure the thin manifest raised.
             */
            let thrown: unknown;
            try {
              sampleRoutes({ manifest: thinManifest, },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(SampleRouteError,);
            expect((thrown as Error).message,).toContain('tag pages',);
          },
        },),
      ],
    },),

    describe({
      name: fingerprintedAssetInHtml.name,
      children: [
        it({
          name: 'reads a quoted attribute value that names a fingerprinted file',
          fn: async () => {
            expect(fingerprintedAssetInHtml(
              `<link rel="stylesheet" href="/styles.${FINGERPRINT}.css">`,
            ),).toBe(`styles.${FINGERPRINT}.css`,);
          },
        },),
        it({
          name: 'reads the name of a relative reference too',
          fn: async () => {
            expect(fingerprintedAssetInHtml(
              '<link rel="preload" href="inter.9bd29393b1.woff2">',
            ),).toBe('inter.9bd29393b1.woff2',);
          },
        },),
        it({
          name: 'answers the empty string for a page that names no fingerprinted file',
          fn: async () => {
            expect(fingerprintedAssetInHtml('<p>no asset here</p>'),).toBe('',);
          },
        },),
      ],
    },),
  ],
},);
