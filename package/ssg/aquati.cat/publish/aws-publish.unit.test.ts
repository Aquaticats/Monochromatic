/**
 Tests for one mirror publish: what it uploads, in what order, what it prunes, and
 what it reads back.

 The `aws` CLI is replaced by a fake runner this suite writes: it records every
 argument vector and answers the calls whose output the publish parses, so a test
 reads the exact commands in the exact order and no command reaches a network or
 an account. The tree and the release assets are a throwaway `dist/` and
 directory this suite writes.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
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
  AwsPublishError,
  IMMUTABLE_CACHE_CONTROL,
  REVALIDATE_CACHE_CONTROL,
  SITE_BUILD_MANIFEST_FILE,
  awsPublishOptions,
  prunableKeys,
  parseKeyListing,
  releaseAssetNames,
  runAwsPublish,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Ten hex characters, the shape a content fingerprint has, standing for a build's
 own hash.
 */
const FINGERPRINT = 'ff45fb5dc8';

/**
 Build id the fixture tree is stamped with.
 */
const BUILD_ID = '2026.12.03.041500-4f3a1b2c9d0e';

/**
 Another build id, which the tree does not hold, so a publish asked for it must
 refuse.
 */
const OTHER_BUILD_ID = '2026.12.03.050000-000000000000';

/**
 Bucket name used in every case, spelled as the runbook names the live one so the
 addresses in a failure read like the real thing.
 */
const BUCKET = 'aquaticats-aquati-cat-site';

/**
 File names the fixture tree serves, with their bodies.
 */
const SERVED_FILES = [
  ['index.html', '<p>root</p>\n',],
  ['en/about.html', '<p>about</p>\n',],
  [`styles.${FINGERPRINT}.css`, 'body{color:#111}\n',],
  ['404.html', '<p>nothing here</p>\n',],
] as const;

/**
 Keys the bucket holds before the publish: three the new build keeps, one it does
 not name, the manifest itself, and a rollback copy under the prefix the prune
 must skip.
 */
const EXISTING_KEYS = [
  'index.html',
  'en/about.html',
  'old-page.html',
  SITE_BUILD_MANIFEST_FILE,
  'builds/2026.11.01.000000-111111111111/SHA256SUMS',
] as const;

/**
 Write the fixture tree, its manifest and the release's three assets.

 @param root - directory to write everything into

 @returns the dist directory and the release assets directory
 */
async function writeFixture(
  { root, }: { readonly root: string; },
): Promise<{
  readonly distDir: string;
  readonly releaseAssets: string;
}> {
  /**
   The build output directory the publish uploads from.
   */
  const distDir = join(
    root,
    'dist',
  );
  /**
   The directory holding the release's three assets, as a workflow downloads them.
   */
  const releaseAssets = join(
    root,
    'release-assets',
  );
  await mkdir(
    releaseAssets,
    { recursive: true, },
  );
  await Promise.all(SERVED_FILES.map(async function writeOne([path, body,],) {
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
  },),);
  await Promise.all(releaseAssetNames(BUILD_ID,)
    .map(async function writeAsset(fileName: string,) {
      await writeFile(
        join(
          releaseAssets,
          fileName,
        ),
        `asset ${fileName}\n`,
        'utf8',
      );
    },),);
  /**
   The manifest the publish reads, shaped as the writer writes one.
   */
  const manifest = {
    schemaVersion: 1,
    build: BUILD_ID,
    commit: '4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c9d0e4f3a',
    builtAt: '2026-12-03T04:15:00Z',
    languages: ['en',],
    files: Object.fromEntries(SERVED_FILES.map(function toEntry([path, body,],) {
      return [path, {
        sha256: 'a'.repeat(64,),
        bytes: Buffer.byteLength(body,),
        contentType: path.endsWith('.css',) ? 'text/css; charset=utf-8' : 'text/html; charset=utf-8',
        cacheControl: path.includes(FINGERPRINT,) ? IMMUTABLE_CACHE_CONTROL : REVALIDATE_CACHE_CONTROL,
      },];
    },),),
  };
  await writeFile(
    join(
      distDir,
      SITE_BUILD_MANIFEST_FILE,
    ),
    JSON.stringify(manifest,),
    'utf8',
  );
  return {
    distDir,
    releaseAssets,
  };
}

/**
 A fake `aws`, recording every argument vector it is given.

 @param answers - argument vectors whose own answer this fake returns, keyed by
   the subcommand and its third word

 @returns the runner and the commands it recorded
 */
function fakeAws({ answers, }: { readonly answers: ReadonlyMap<string, string>; },): {
  readonly commands: string[][];
  readonly run: (argv: readonly string[]) => Promise<string>;
} {
  /**
   Every argument vector sent, in order.
   */
  const commands: string[][] = [];
  return {
    commands,
    async run(argv: readonly string[],): Promise<string> {
      commands.push([...argv,],);
      /**
       The key this fake answers by, which is the subcommand and its own target.
       */
      const answerKey = argv.slice(
        1,
        3,
      ).join(' ',);
      /**
       The answer recorded for that key.
       */
      const answer = answers.get(answerKey,);
      if (answer !== undefined)
        return answer;
      return '';
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    //region The plan, without a runner

    describe({
      name: prunableKeys.name,
      children: [
        it({
          name: 'names the keys the manifest does not, and keeps the manifest and the rollback prefix',
          fn: async () => {
            /**
             The manifest the fixture tree holds.
             */
            const manifest = {
              schemaVersion: 1,
              build: BUILD_ID,
              commit: '',
              builtAt: '',
              languages: [] as readonly string[],
              files: { 'index.html': {
                sha256: '',
                bytes: 1,
                contentType: '',
                cacheControl: '',
              }, },
            };
            expect(prunableKeys({
              existingKeys: EXISTING_KEYS,
              manifest,
            },),).toStrictEqual(['en/about.html', 'old-page.html',],);
          },
        },),
      ],
    },),

    describe({
      name: parseKeyListing.name,
      children: [
        it({
          name: 'reads the keys a listing answered with',
          fn: async () => {
            expect(parseKeyListing('["a","b"]',),).toStrictEqual(['a', 'b',],);
          },
        },),
        it({
          name: 'answers nothing for an empty bucket, which aws reports as null',
          fn: async () => {
            expect(parseKeyListing('null\n',),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses an answer that is not a list of strings',
          fn: async () => {
            expect(() => parseKeyListing('{"a":1}',),).toThrow('array of strings',);
            expect(() => parseKeyListing('[1]',),).toThrow('holds strings',);
          },
        },),
      ],
    },),

    describe({
      name: awsPublishOptions.name,
      children: [
        it({
          name: 'reads the build, the bucket and the release assets directory',
          fn: async () => {
            expect(awsPublishOptions({
              argv: [
                '--build',
                BUILD_ID,
                '--bucket',
                BUCKET,
                '--region',
                'us-east-1',
                '--release-assets',
                'out',
              ],
            },),).toStrictEqual({
              build: BUILD_ID,
              bucket: BUCKET,
              releaseAssets: 'out',
            },);
          },
        },),
        it({
          name: 'refuses a command line with no release assets directory',
          fn: async () => {
            expect(() => awsPublishOptions({
              argv: ['--build', BUILD_ID, '--bucket', BUCKET,],
            },),).toThrow('--release-assets',);
          },
        },),
      ],
    },),

    //endregion The plan, without a runner

    //region The run, against a fake CLI

    describe({
      name: runAwsPublish.name,
      children: [
        it({
          name: 'uploads every served file with its own class and type',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'aws-publish-',
            ),);
            /**
             The fixture tree and its release assets.
             */
            const paths = await writeFixture({ root: scratch.path, },);
            /**
             The fake CLI and what it recorded.
             */
            const aws = fakeAws({ answers: new Map([['s3api list-objects-v2', 'null',],]), },);
            /**
             Every command the publish sent.
             */
            const sent = await runAwsPublish({
              options: {
                build: BUILD_ID,
                bucket: BUCKET,
                releaseAssets: paths.releaseAssets,
              },
              distDir: paths.distDir,
              run: aws.run,
            },);
            /**
             The uploads among those commands.
             */
            const uploads = sent.filter(function isUpload(argv: readonly string[],) {
              if ((argv[1] !== 's3') || (argv[2] !== 'cp'))
                return false;
              if ((argv[4] ?? '').includes('/builds/',))
                return false;
              return (argv[4] ?? '') !== `s3://${BUCKET}/${SITE_BUILD_MANIFEST_FILE}`;
            },);
            expect(uploads,).toHaveLength(SERVED_FILES.length,);
            /**
             The upload of the fingerprinted stylesheet.
             */
            const assetUpload = uploads.find(function isAsset(argv: readonly string[],) {
              return (argv[4] ?? '').endsWith('.css',);
            },);
            expect(assetUpload,).toContain(`s3://${BUCKET}/styles.${FINGERPRINT}.css`,);
            expect(assetUpload,).toContain(IMMUTABLE_CACHE_CONTROL,);
            expect(assetUpload,).toContain('text/css; charset=utf-8',);
            /**
             The upload of the root page.
             */
            const pageUpload = uploads.find(function isPage(argv: readonly string[],) {
              return (argv[4] ?? '').endsWith('/index.html',);
            },);
            expect(pageUpload,).toContain('text/html; charset=utf-8',);
            expect(pageUpload,).toContain(REVALIDATE_CACHE_CONTROL,);
          },
        },),
        it({
          name: 'copies the release assets and the manifest into the rollback prefix',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'aws-publish-',
            ),);
            /**
             The fixture tree and its release assets.
             */
            const paths = await writeFixture({ root: scratch.path, },);
            /**
             Every command the publish sent.
             */
            const sent = await runAwsPublish({
              options: {
                build: BUILD_ID,
                bucket: BUCKET,
                releaseAssets: paths.releaseAssets,
              },
              distDir: paths.distDir,
              run: fakeAws({ answers: new Map([['s3api list-objects-v2', 'null',],]), },).run,
            },);
            /**
             The rollback copies among those commands.
             */
            const copies = sent.filter(function isRollback(argv: readonly string[],) {
              return (argv[1] === 's3') && (argv[2] === 'cp') && (argv[4] ?? '').includes(`/builds/${BUILD_ID}/`,);
            },);
            expect(copies,).toHaveLength(releaseAssetNames(BUILD_ID,).length + 1,);
            expect(copies.map(function toDestination(argv: readonly string[],) {
              return (argv[4] ?? '').split(`/builds/${BUILD_ID}/`)[1];
            },),).toStrictEqual([
              ...releaseAssetNames(BUILD_ID,),
              SITE_BUILD_MANIFEST_FILE,
            ],);
          },
        },),
        it({
          name: 'prunes what the build does not name, before the manifest is written',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'aws-publish-',
            ),);
            /**
             The fixture tree and its release assets.
             */
            const paths = await writeFixture({ root: scratch.path, },);
            /**
             Every command the publish sent.
             */
            const sent = await runAwsPublish({
              options: {
                build: BUILD_ID,
                bucket: BUCKET,
                releaseAssets: paths.releaseAssets,
              },
              distDir: paths.distDir,
              run: fakeAws({
                answers: new Map([['s3api list-objects-v2', JSON.stringify(EXISTING_KEYS,),],]),
              },).run,
            },);
            /**
             The removals among those commands.
             */
            const removals = sent.filter(function isRemoval(argv: readonly string[],) {
              return (argv[1] === 's3') && (argv[2] === 'rm');
            },);
            expect(removals.map(function toAddress(argv: readonly string[],) {
              return argv[3];
            },),).toStrictEqual([`s3://${BUCKET}/old-page.html`,],);
            /**
             Position of the last removal, and of the manifest's own upload.
             */
            const lastRemoval = sent.findLastIndex(function isRemoval(argv: readonly string[],) {
              return (argv[1] === 's3') && (argv[2] === 'rm');
            },);
            /**
             Position of the upload that writes the manifest itself.
             */
            const manifestWrite = sent.findIndex(function isManifestWrite(argv: readonly string[],) {
              return (argv[1] === 's3') && (argv[2] === 'cp') && ((argv[4] ?? '') === `s3://${BUCKET}/${SITE_BUILD_MANIFEST_FILE}`);
            },);
            expect(lastRemoval,).toBeLessThan(manifestWrite,);
          },
        },),
        it({
          name: 'reads the rollback checksum manifest and the served manifest back last',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'aws-publish-',
            ),);
            /**
             The fixture tree and its release assets.
             */
            const paths = await writeFixture({ root: scratch.path, },);
            /**
             Every command the publish sent.
             */
            const sent = await runAwsPublish({
              options: {
                build: BUILD_ID,
                bucket: BUCKET,
                releaseAssets: paths.releaseAssets,
              },
              distDir: paths.distDir,
              run: fakeAws({ answers: new Map([['s3api list-objects-v2', 'null',],]), },).run,
            },);
            /**
             The read-backs among those commands.
             */
            const reads = sent.filter(function isReadBack(argv: readonly string[],) {
              return (argv[1] === 's3api') && (argv[2] === 'head-object');
            },);
            expect(reads.map(function toKey(argv: readonly string[],) {
              return argv[6];
            },),).toStrictEqual([
              `builds/${BUILD_ID}/SHA256SUMS`,
              SITE_BUILD_MANIFEST_FILE,
            ],);
            expect(sent.at(-1),).toStrictEqual(reads[1],);
          },
        },),
        it({
          name: 'refuses a tree stamped with another build id',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'aws-publish-',
            ),);
            /**
             The fixture tree and its release assets.
             */
            const paths = await writeFixture({ root: scratch.path, },);
            /**
             The failure the asked-for build raised.
             */
            let thrown: unknown;
            try {
              await runAwsPublish({
                options: {
                  build: OTHER_BUILD_ID,
                  bucket: BUCKET,
                  releaseAssets: paths.releaseAssets,
                },
                distDir: paths.distDir,
                run: fakeAws({ answers: new Map(), },).run,
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(AwsPublishError,);
            expect((thrown as Error).message,).toContain(BUILD_ID,);
            expect((thrown as Error).message,).toContain(OTHER_BUILD_ID,);
          },
        },),
        it({
          name: 'refuses a release whose assets are not all there',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'aws-publish-',
            ),);
            /**
             The fixture tree and its release assets.
             */
            const paths = await writeFixture({ root: scratch.path, },);
            /**
             The failure a missing release asset raised.
             */
            let thrown: unknown;
            try {
              await runAwsPublish({
                options: {
                  build: BUILD_ID,
                  bucket: BUCKET,
                  releaseAssets: join(
                    scratch.path,
                    'no-assets-here',
                  ),
                },
                distDir: paths.distDir,
                run: fakeAws({ answers: new Map([['s3api list-objects-v2', 'null',],]), },).run,
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(AwsPublishError,);
            expect((thrown as Error).message,).toContain(releaseAssetNames(BUILD_ID,)[0] ?? '',);
          },
        },),
        it({
          name: 'names the build and the failed command when the CLI itself fails',
          fn: async () => {
            /**
             This test's own throwaway tree.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'aws-publish-',
            ),);
            /**
             The fixture tree and its release assets.
             */
            const paths = await writeFixture({ root: scratch.path, },);
            /**
             The failure a refusing CLI raised.
             */
            let thrown: unknown;
            try {
              await runAwsPublish({
                options: {
                  build: BUILD_ID,
                  bucket: BUCKET,
                  releaseAssets: paths.releaseAssets,
                },
                distDir: paths.distDir,
                run: async function refuse() {
                  throw new Error('An error occurred (AccessDenied) when calling the ListObjectsV2 operation',);
                },
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(AwsPublishError,);
            expect((thrown as Error).message,).toContain('list-objects-v2',);
            expect((thrown as Error).message,).toContain('AccessDenied',);
          },
        },),
      ],
    },),

    //endregion The run, against a fake CLI
  ],
},);
