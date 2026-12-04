/**
 Tests for the build manifest: which files it lists, what it records about each,
 and the three cache classes it decides.

 The fixture is a throwaway `dist/` written by this suite, holding one file of
 each kind the real build produces plus the two the manifest must leave out (a
 `.zst` companion and the package's own built artifact) and a stale manifest from
 an earlier build. Nothing here is another program's output: the file names,
 bodies and digests stand for a build's own, and the assertions read them back
 from the manifest the writer produced.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ERROR_RESPONSE_CACHE_CONTROL,
  IMMUTABLE_CACHE_CONTROL,
  REVALIDATE_CACHE_CONTROL,
  SITE_BUILD_MANIFEST_FILE,
  SITE_BUILD_SCHEMA_VERSION,
  SiteBuildManifestError,
  cacheControlForKind,
  contentTypeForFileName,
  isFingerprintedFileName,
  isServedToVisitors,
  parseSiteBuildManifest,
  readSiteBuildManifest,
  servedFileKind,
  siteBuildServedPaths,
  writeSiteBuildManifest,
} from '../../dist/final/node/index.mjs';

//region The fixture

/**
 Ten hex characters, the shape a content fingerprint has.

 A stand-in for a build's own hash: the class rule matches the shape, not a
 particular value.
 */
const FINGERPRINT = 'ff45fb5dc8';

/**
 Build id the fixture manifest is stamped with, spelled as the workflow spells
 one: UTC fields with dots, then the commit's first twelve hex characters.
 */
const BUILD_ID = '2026.12.03.041500-4f3a1b2c9d0e';

/**
 Full commit hash the fixture manifest records, made fresh for this suite.
 */
const COMMIT = '4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c9d0e4f3a';

/**
 Instant the fixture records as its walk's clock, so `builtAt` is asserted against
 a value this suite chose rather than against the machine's own.
 */
const BUILT_AT = '2026-12-03T04:15:00Z';

/**
 Languages the fixture content holds, written in the order a build writes them.
 */
const LANGUAGES = ['ca', 'en', 'zh',];

/**
 Files the fixture's `dist/` holds, with the body each is written with.

 Every one is a file the real build produces, at the path it produces it: an
 HTML page at the root and under a language, a fingerprinted stylesheet and font,
 the search index, the feeds, the web manifest, the not-found page, and a
 fingerprinted PDF. The `.zst` companion, the package's own built artifact and
 the stale manifest are written beside them and must not be listed.
 */
const FIXTURE_FILES = [
  { path: '404.html', body: '<p>nothing here</p>\n', },
  { path: 'index.html', body: '<link rel="stylesheet" href="/styles.ff45fb5dc8.css">\n', },
  { path: `styles.${FINGERPRINT}.css`, body: 'body{color:#111}\n', },
  { path: 'inter.9bd29393b1.woff2', body: 'font bytes\n', },
  { path: 'en/about.html', body: '<p>about</p>\n', },
  { path: 'en/index.html', body: '<p>english index</p>\n', },
  { path: 'ca/index.html', body: '<p>index catala</p>\n', },
  { path: 'zh/index.html', body: '<p>chinese index</p>\n', },
  { path: 'en/tag/design.html', body: '<p>tag</p>\n', },
  { path: 'ca/tag/design.html', body: '<p>etiqueta</p>\n', },
  { path: 'manifest.webmanifest', body: '{"name":"aquati.cat"}\n', },
  { path: 'robots.txt', body: 'User-agent: *\n', },
  { path: 'en/rss.xml', body: '<rss></rss>\n', },
  { path: 'resume-no-pii.pdf', body: 'pdf bytes\n', },
  { path: 'pagefind/pagefind.js', body: 'export const x = 1\n', },
  { path: 'pagefind/fragment/en_1.pf_fragment', body: 'fragment bytes\n', },
] as const;

/**
 Files written beside the fixture that a visitor is never served, which the walk
 must leave out.
 */
const NON_SERVED_FILES = [
  { path: 'index.html.zst', body: 'compressed\n', },
  { path: 'final/node/index.mjs', body: 'export {}\n', },
  { path: 'node_modules/dep/index.js', body: 'module.exports = {}\n', },
  { path: SITE_BUILD_MANIFEST_FILE, body: '{"stale":true}\n', },
] as const;

/**
 Write the fixture tree under a fresh directory.

 @param root - directory to write the tree into

 @returns the path of the `dist/` directory it holds
 */
async function writeFixtureDist(root: string,): Promise<string> {
  /**
   The build output directory the manifest walks.
   */
  const distDir = join(
    root,
    'dist',
  );
  await Promise.all([...FIXTURE_FILES, ...NON_SERVED_FILES,].map(
    async function writeOne({ path, body, },) {
      await mkdir(
        join(
          distDir,
          path,
          '..',
        ),
        { recursive: true, },
      );
      await writeFile(
        join(
          distDir,
          path,
        ),
        body,
        'utf8',
      );
    },
  ),);
  return distDir;
}

/**
 Report whether a character is a lowercase hexadecimal digit.

 @param character - candidate character

 @returns true when it is one of `0123456789abcdef`
 */
function isLowercaseHexDigit(character: string,): boolean {
  return '0123456789abcdef'.includes(character,);
}

/**
 Run one operation and answer what it threw.

 @param operation - work expected to throw

 @returns whatever the operation threw

 @throws Error when the operation returns instead of throwing, so a test that
   lost its subject fails loudly rather than asserting against nothing
 */
async function errorFrom(operation: () => unknown,): Promise<unknown> {
  try {
    await operation();
  }
  catch (error) {
    return error;
  }
  throw new Error('the operation returned a value instead of throwing',);
}

//endregion The fixture

await describe({
  name: '',
  concurrency: 1,
  children: [
    //region The class rules

    describe({
      name: isFingerprintedFileName.name,
      children: [
        it({
          name: 'accepts the name the build writes for a fingerprinted stylesheet',
          fn: async () => {
            expect(isFingerprintedFileName(`styles.${FINGERPRINT}.css`,),).toBe(true,);
          },
        },),
        it({
          name: 'accepts a fingerprint that is not the last segment',
          fn: async () => {
            expect(isFingerprintedFileName(`icon-192.${FINGERPRINT}.png.zst`,),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a name whose hash has no dot after it',
          fn: async () => {
            expect(isFingerprintedFileName(`resume-${FINGERPRINT}`,),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a pagefind part, whose hash follows an underscore',
          fn: async () => {
            expect(isFingerprintedFileName('pagefind.ca_7acc381eb7.pf_meta',),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a hash of another length',
          fn: async () => {
            expect(isFingerprintedFileName('styles.ff45fb5dc.css',),).toBe(false,);
          },
        },),
        it({
          name: 'refuses uppercase hex, which the fingerprinting stage never writes',
          fn: async () => {
            expect(isFingerprintedFileName('styles.FF45FB5DC8.css',),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: servedFileKind.name,
      children: [
        it({
          name: 'gives a fingerprinted name the immutable class',
          fn: async () => {
            expect(servedFileKind(`styles.${FINGERPRINT}.css`,),).toBe('immutable',);
          },
        },),
        it({
          name: 'gives a page the revalidating class',
          fn: async () => {
            expect(servedFileKind('en/about.html',),).toBe('revalidating',);
          },
        },),
      ],
    },),

    describe({
      name: cacheControlForKind.name,
      children: [
        it({
          name: 'answers the one-year immutable value for a fingerprinted name',
          fn: async () => {
            expect(cacheControlForKind('immutable',),).toBe(
              'public, max-age=31536000, immutable',
            );
            expect(cacheControlForKind('immutable',),).toBe(IMMUTABLE_CACHE_CONTROL,);
          },
        },),
        it({
          name: 'answers no-cache for every other file',
          fn: async () => {
            expect(cacheControlForKind('revalidating',),).toBe('no-cache',);
            expect(cacheControlForKind('revalidating',),).toBe(REVALIDATE_CACHE_CONTROL,);
          },
        },),
        it({
          name: 'carries the error class as a value no manifest entry may hold',
          fn: async () => {
            expect(ERROR_RESPONSE_CACHE_CONTROL,).toBe('no-store',);
          },
        },),
      ],
    },),

    describe({
      name: contentTypeForFileName.name,
      children: [
        it({
          name: 'names the charset of every text form',
          fn: async () => {
            expect(contentTypeForFileName('index.html',),).toBe('text/html; charset=utf-8',);
            expect(contentTypeForFileName('styles.css',),).toBe('text/css; charset=utf-8',);
            expect(contentTypeForFileName('robots.txt',),).toBe('text/plain; charset=utf-8',);
          },
        },),
        it({
          name: 'reads a compound extension as one type',
          fn: async () => {
            expect(contentTypeForFileName('manifest.webmanifest',),).toBe(
              'application/manifest+json',
            );
          },
        },),
        it({
          name: 'answers the type of a pagefind part as opaque bytes',
          fn: async () => {
            expect(contentTypeForFileName('en_1.pf_fragment',),).toBe('application/octet-stream',);
          },
        },),
        it({
          name: 'answers the default for a name with no extension',
          fn: async () => {
            expect(contentTypeForFileName('SHA256SUMS',),).toBe('application/octet-stream',);
          },
        },),
      ],
    },),

    //endregion The class rules

    //region What the walk leaves out

    describe({
      name: siteBuildServedPaths.name,
      children: [
        it({
          name: 'lists every served file and no other',
          fn: async () => {
            /**
             This test's own throwaway tree and its dist directory.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'publish-manifest-',
            ),);
            /**
             The fixture's build output directory.
             */
            const distDir = await writeFixtureDist(scratch.path,);
            /**
             The paths the walk answered with.
             */
            const served = await siteBuildServedPaths({ distDir, },);
            expect(served,).toHaveLength(FIXTURE_FILES.length,);
            for (const { path, } of FIXTURE_FILES) {
              expect(served,).toContain(path,);
            }
          },
        },),
        it({
          name: 'leaves out a compression companion, the built artifact and the manifest',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'publish-manifest-',
            ),);
            /**
             The fixture's build output directory.
             */
            const distDir = await writeFixtureDist(scratch.path,);
            /**
             The paths the walk answered with.
             */
            const served = await siteBuildServedPaths({ distDir, },);
            expect(served,).not.toContain('index.html.zst',);
            expect(served,).not.toContain('final/node/index.mjs',);
            expect(served,).not.toContain('node_modules/dep/index.js',);
            expect(served,).not.toContain(SITE_BUILD_MANIFEST_FILE,);
          },
        },),
        it({
          name: 'answers the paths sorted, so two walks agree',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'publish-manifest-',
            ),);
            /**
             The fixture's build output directory.
             */
            const distDir = await writeFixtureDist(scratch.path,);
            /**
             The paths the walk answered with.
             */
            const served = await siteBuildServedPaths({ distDir, },);
            expect(served,).toStrictEqual([...served,].toSorted(),);
          },
        },),
      ],
    },),

    describe({
      name: isServedToVisitors.name,
      children: [
        it({
          name: 'accepts a page and a fingerprinted asset',
          fn: async () => {
            expect(isServedToVisitors('en/about.html',),).toBe(true,);
            expect(isServedToVisitors(`styles.${FINGERPRINT}.css`,),).toBe(true,);
          },
        },),
        it({
          name: 'refuses the four shapes the walk leaves out',
          fn: async () => {
            expect(isServedToVisitors('en/about.html.zst',),).toBe(false,);
            expect(isServedToVisitors(SITE_BUILD_MANIFEST_FILE,),).toBe(false,);
            expect(isServedToVisitors('final/node/index.mjs',),).toBe(false,);
            expect(isServedToVisitors('pagefind/.hidden/x',),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion What the walk leaves out

    //region The manifest it writes

    describe({
      name: writeSiteBuildManifest.name,
      children: [
        it({
          name: 'records the build, the commit, the clock and the languages it was given',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'publish-manifest-',
            ),);
            /**
             The fixture's build output directory.
             */
            const distDir = await writeFixtureDist(scratch.path,);
            /**
             The manifest the writer answered with.
             */
            const manifest = await writeSiteBuildManifest({
              distDir,
              build: BUILD_ID,
              commit: COMMIT,
              languages: LANGUAGES,
              builtAt: BUILT_AT,
            },);
            expect(manifest.schemaVersion,).toBe(SITE_BUILD_SCHEMA_VERSION,);
            expect(manifest.build,).toBe(BUILD_ID,);
            expect(manifest.commit,).toBe(COMMIT,);
            expect(manifest.builtAt,).toBe(BUILT_AT,);
            expect(manifest.languages,).toStrictEqual(LANGUAGES,);
          },
        },),
        it({
          name: 'records each file digest, size, content type and cache class',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'publish-manifest-',
            ),);
            /**
             The fixture's build output directory.
             */
            const distDir = await writeFixtureDist(scratch.path,);
            /**
             The manifest the writer answered with.
             */
            const manifest = await writeSiteBuildManifest({
              distDir,
              build: BUILD_ID,
              commit: COMMIT,
              languages: LANGUAGES,
              builtAt: BUILT_AT,
            },);
            /**
             The fixture page under test, chosen because it is HTML.
             */
            const pageEntry = manifest.files['en/about.html'];
            expect(pageEntry,).toBeDefined();
            expect(pageEntry?.contentType,).toBe('text/html; charset=utf-8',);
            expect(pageEntry?.cacheControl,).toBe(REVALIDATE_CACHE_CONTROL,);
            expect(pageEntry?.bytes,).toBe('<p>about</p>\n'.length,);
            /**
             The fixture stylesheet under test, chosen for its fingerprint.
             */
            const assetEntry = manifest.files[`styles.${FINGERPRINT}.css`];
            expect(assetEntry,).toBeDefined();
            expect(assetEntry?.cacheControl,).toBe(IMMUTABLE_CACHE_CONTROL,);
            expect(assetEntry?.contentType,).toBe('text/css; charset=utf-8',);
            expect(assetEntry?.sha256,).toHaveLength(64,);
            expect(Array.from(assetEntry?.sha256 ?? '',).every(isLowercaseHexDigit,),).toBe(true,);
          },
        },),
        it({
          name: 'writes the file itself, and lists every file but its own',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'publish-manifest-',
            ),);
            /**
             The fixture's build output directory.
             */
            const distDir = await writeFixtureDist(scratch.path,);
            /**
             The manifest the writer answered with.
             */
            const manifest = await writeSiteBuildManifest({
              distDir,
              build: BUILD_ID,
              commit: COMMIT,
              languages: LANGUAGES,
              builtAt: BUILT_AT,
            },);
            expect(Object.keys(manifest.files,),).not.toContain(SITE_BUILD_MANIFEST_FILE,);
            /**
             The manifest file as it landed on disk.
             */
            const text = await readFile(
              join(
                distDir,
                SITE_BUILD_MANIFEST_FILE,
              ),
              'utf8',
            );
            expect(text.endsWith('\n',),).toBe(true,);
            expect(JSON.parse(text,),).toStrictEqual(manifest,);
          },
        },),
        it({
          name: 'refuses an empty build id and a commit that is no full hash',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'publish-manifest-',
            ),);
            /**
             The fixture's build output directory.
             */
            const distDir = await writeFixtureDist(scratch.path,);
            /**
             The failure an empty build id raised.
             */
            const emptyBuild = await errorFrom(function writeWithEmptyBuild() {
              return writeSiteBuildManifest({
                distDir,
                build: ' ',
                commit: COMMIT,
                languages: LANGUAGES,
                builtAt: BUILT_AT,
              },);
            },);
            expect(emptyBuild,).toBeInstanceOf(SiteBuildManifestError,);
            /**
             The failure a short commit raised.
             */
            const shortCommit = await errorFrom(function writeWithShortCommit() {
              return writeSiteBuildManifest({
                distDir,
                build: BUILD_ID,
                commit: '4f3a1b2c',
                languages: LANGUAGES,
                builtAt: BUILT_AT,
              },);
            },);
            expect(shortCommit,).toBeInstanceOf(SiteBuildManifestError,);
            /**
             The failure a non-hex commit raised.
             */
            const letterCommit = await errorFrom(function writeWithLetterCommit() {
              return writeSiteBuildManifest({
                distDir,
                build: BUILD_ID,
                commit: '4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c9d0e4f3z',
                languages: LANGUAGES,
                builtAt: BUILT_AT,
              },);
            },);
            expect(letterCommit,).toBeInstanceOf(SiteBuildManifestError,);
          },
        },),
      ],
    },),

    //endregion The manifest it writes

    //region Reading it back

    describe({
      name: readSiteBuildManifest.name,
      children: [
        it({
          name: 'reads back the manifest the writer wrote',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'publish-manifest-',
            ),);
            /**
             The fixture's build output directory.
             */
            const distDir = await writeFixtureDist(scratch.path,);
            /**
             The manifest the writer answered with.
             */
            const written = await writeSiteBuildManifest({
              distDir,
              build: BUILD_ID,
              commit: COMMIT,
              languages: LANGUAGES,
              builtAt: BUILT_AT,
            },);
            /**
             The manifest read back from disk.
             */
            const read = await readSiteBuildManifest(join(
              distDir,
              SITE_BUILD_MANIFEST_FILE,
            ),);
            expect(read,).toStrictEqual(written,);
          },
        },),
        it({
          name: 'refuses a text that is not JSON',
          fn: async () => {
            /**
             The failure a malformed text raised.
             */
            const thrown = await errorFrom(function parseGarbage() {
              return parseSiteBuildManifest({
                text: 'not json',
                source: 'a fixture',
              },);
            },);
            expect(thrown,).toBeInstanceOf(SiteBuildManifestError,);
          },
        },),
        it({
          name: 'refuses a schema version this code does not read',
          fn: async () => {
            /**
             The failure an unknown schema version raised.
             */
            const thrown = await errorFrom(function parseUnknownSchema() {
              return parseSiteBuildManifest({
                text: JSON.stringify({
                  schemaVersion: 2,
                  build: BUILD_ID,
                  files: {},
                },),
                source: 'a fixture',
              },);
            },);
            expect(thrown,).toBeInstanceOf(SiteBuildManifestError,);
          },
        },),
        it({
          name: 'refuses a manifest whose files map holds no entry shape',
          fn: async () => {
            /**
             The failure an entry with no digest raised.
             */
            const thrown = await errorFrom(function parseBrokenEntry() {
              return parseSiteBuildManifest({
                text: JSON.stringify({
                  schemaVersion: SITE_BUILD_SCHEMA_VERSION,
                  build: BUILD_ID,
                  commit: COMMIT,
                  builtAt: BUILT_AT,
                  languages: LANGUAGES,
                  files: { 'index.html': { bytes: 1, }, },
                },),
                source: 'a fixture',
              },);
            },);
            expect(thrown,).toBeInstanceOf(SiteBuildManifestError,);
          },
        },),
      ],
    },),

    //endregion Reading it back
  ],
},);
