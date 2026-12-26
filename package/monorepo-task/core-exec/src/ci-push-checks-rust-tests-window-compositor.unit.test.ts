/**
 Cases for the nested compositor the Rust tests window pass starts: taking a cached build, refusing an unusable one,
 building fresh when the leg tests the compositor crate itself, and keeping release dependencies free of Cargo path
 dependencies the cache key would have to hash.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  cachedCompositorVerdictOf,
  compositorFailureOf,
  WINDOW_COMPOSITOR_BINARY_PATH,
  WINDOW_COMPOSITOR_CACHE_VERIFIED_MARKER,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

//region Stand-ins

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Writes a stand-in file at a checkout path, creating its folders.

 @param path - the absolute file path

 @param content - the text to write

 @example
 ```ts
 await writeStandIn('/checkout/bin', 'stand-in\n');
 ```
 */
async function writeStandIn({ path, content, }: { readonly path: string; readonly content: string; },): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    content,
    'utf8',
  );
}

/**
 Finds lines in a Cargo manifest's release dependency tables that name a path.

 @param manifestText - contents of `Cargo.toml`

 @returns the offending lines, empty when the release build names no path

 @example
 ```ts
 pathLinesInReleaseDependenciesOf({ manifestText: '...' });
 ```
 */
function pathLinesInReleaseDependenciesOf({ manifestText, }: { readonly manifestText: string; },): string[] {
  /**
   The table the current line belongs to.
   */
  let table = '';
  /**
   The offending lines found so far.
   */
  const lines: string[] = [];
  for (const raw of manifestText.split('\n',)) {
    /**
     The line without surrounding whitespace.
     */
    const line = raw.trim();
    if (line.startsWith('[',) && line.endsWith(']',)) {
      table = line.slice(
        1,
        -1,
      );
      continue;
    }
    /**
     Whether the table is a release dependency table.
     */
    const releaseTable = (table === 'dependencies')
      || (table === 'build-dependencies')
      || table.startsWith('dependencies.',)
      || table.startsWith('build-dependencies.',);
    if (releaseTable && (!line.startsWith('#',)) && line.includes('path',)) lines.push(line,);
  }
  return lines;
}

//endregion Stand-ins

await describe({
  name: '',
  children: [
    describe({
      name: cachedCompositorVerdictOf.name,
      children: [
        it({
          name: 'reports a missing restored build without starting anything',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'compositor-missing-', },);
            /**
             What the check answered.
             */
            const verdict = await cachedCompositorVerdictOf({
              cwd: folder.path,
              run: async function neverStarted() {
                throw new Error('a missing cached build was started',);
              },
            },);
            expect(verdict.usable,).toBe(false,);
            expect(verdict.missing,).toBe(true,);
          },
        },),
        it({
          name: 'accepts a restored build whose --version ends with status 0, whatever it prints',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'compositor-usable-', },);
            await writeStandIn({
              path: join(
                folder.path,
                WINDOW_COMPOSITOR_BINARY_PATH,
              ),
              content: 'stand-in binary\n',
            },);
            /**
             What the check answered.
             */
            const verdict = await cachedCompositorVerdictOf({
              cwd: folder.path,
              run: async function answer(request,) {
                expect(request.args,).toEqual(['--version',],);
                return {
                  status: 0,
                  stdout: 'monochromatic-nested-wayland-session 0.7.0\n',
                  stderr: '',
                };
              },
            },);
            expect(verdict,).toEqual({
              usable: true,
              missing: false,
              detail: 'monochromatic-nested-wayland-session 0.7.0',
            },);
          },
        },),
        it({
          name: 'refuses a restored build that ends badly or cannot start',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'compositor-unusable-', },);
            await writeStandIn({
              path: join(
                folder.path,
                WINDOW_COMPOSITOR_BINARY_PATH,
              ),
              content: 'stand-in binary\n',
            },);
            /**
             A build whose `--version` failed.
             */
            const badStatus = await cachedCompositorVerdictOf({
              cwd: folder.path,
              run: async function failed() {
                return {
                  status: 101,
                  stdout: '',
                  stderr: 'boom',
                };
              },
            },);
            expect(badStatus.usable,).toBe(false,);
            expect(badStatus.detail,).toContain('101',);
            /**
             A build that could not start.
             */
            const cannotStart = await cachedCompositorVerdictOf({
              cwd: folder.path,
              run: async function notStarted() {
                return {
                  status: 127,
                  stdout: '',
                  stderr: '',
                  startErrorCode: 'ENOENT',
                };
              },
            },);
            expect(cannotStart.usable,).toBe(false,);
            expect(cannotStart.detail,).toContain('ENOENT',);
          },
        },),
      ],
    },),
    describe({
      name: compositorFailureOf.name,
      children: [
        it({
          name: 'takes a usable cached build without fetching or building it, and writes the verified marker',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'compositor-taken-', },);
            /**
             The calls the stand-ins recorded.
             */
            const calls: string[] = [];
            /**
             The lines the pass printed.
             */
            const printed: string[] = [];
            /**
             What became of the compositor.
             */
            const prepared = await compositorFailureOf({
              cwd: folder.path,
              fetch: async function fetched() {
                calls.push('fetch',);
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runNeeded: async function built() {
                calls.push('build',);
                return {
                  status: 0,
                  output: '',
                };
              },
              verify: async function verified() {
                calls.push('verify',);
                return {
                  usable: true,
                  missing: false,
                  detail: 'monochromatic-nested-wayland-session 0.7.1',
                };
              },
              print: function record(line: string,): void {
                printed.push(line,);
              },
            },);
            expect(calls,).toEqual(['verify',],);
            expect(prepared,).toEqual({
              reason: '',
              built: false,
              fromCache: true,
            },);
            expect(printed.join('\n',),).toContain('comes from the GitHub cache',);
            expect(await readFile(
              join(
                folder.path,
                WINDOW_COMPOSITOR_CACHE_VERIFIED_MARKER,
              ),
              'utf8',
            ),).toBe('monochromatic-nested-wayland-session 0.7.1\n',);
          },
        },),
        it({
          name: 'refuses a missing or unusable cached build, fetches and builds as before, and says so',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'compositor-refused-', },);
            /**
             The calls the stand-ins recorded.
             */
            const calls: string[] = [];
            /**
             The lines the pass printed.
             */
            const printed: string[] = [];
            /**
             What became of the compositor after an unusable cached build.
             */
            const unusable = await compositorFailureOf({
              cwd: folder.path,
              fetch: async function fetched() {
                calls.push('fetch',);
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runNeeded: async function built() {
                calls.push('build',);
                return {
                  status: 0,
                  output: '',
                };
              },
              verify: async function refused() {
                calls.push('verify',);
                return {
                  usable: false,
                  missing: false,
                  detail: 'its --version ended with status 101',
                };
              },
              print: function record(line: string,): void {
                printed.push(line,);
              },
            },);
            expect(calls,).toEqual([
              'verify',
              'fetch',
              'build',
            ],);
            expect(unusable.built,).toBe(true,);
            expect(printed.join('\n',),).toContain('cannot be used',);
            /**
             What became of the compositor after a missing cached build.
             */
            const missing = await compositorFailureOf({
              cwd: folder.path,
              fetch: async function fetched() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runNeeded: async function built() {
                return {
                  status: 0,
                  output: '',
                };
              },
              verify: async function absent() {
                return {
                  usable: false,
                  missing: true,
                  detail: 'no cached build is there',
                };
              },
              print: function record(line: string,): void {
                printed.push(line,);
              },
            },);
            expect(missing.built,).toBe(true,);
            expect(printed.join('\n',),).toContain('building it as before',);
          },
        },),
        it({
          name: 'builds fresh when the leg tests the nested compositor crate itself, even when a cached build is usable',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'compositor-fresh-', },);
            /**
             The calls the stand-ins recorded.
             */
            const calls: string[] = [];
            /**
             The lines the pass printed.
             */
            const printed: string[] = [];
            /**
             What became of the compositor.
             */
            const prepared = await compositorFailureOf({
              cwd: folder.path,
              freshBuild: true,
              fetch: async function fetched() {
                calls.push('fetch',);
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runNeeded: async function built() {
                calls.push('build',);
                return {
                  status: 0,
                  output: '',
                };
              },
              verify: async function neverChecked() {
                throw new Error('a fresh build asked about the cached build',);
              },
              print: function record(line: string,): void {
                printed.push(line,);
              },
            },);
            expect(calls,).toEqual([
              'fetch',
              'build',
            ],);
            expect(prepared,).toEqual({
              reason: '',
              built: true,
              fromCache: false,
            },);
            expect(printed.join('\n',),).toContain('built fresh here',);
          },
        },),
      ],
    },),
    describe({
      name: 'the compositor manifest',
      children: [
        it({
          name: 'names no path in [dependencies] or [build-dependencies], or the cache key must hash that folder too',
          fn: async () => {
            /**
             The manifest lines in the release dependency tables that name a path.
             */
            const paths = pathLinesInReleaseDependenciesOf({ manifestText: await readFile(
              join(
                REPOSITORY_ROOT,
                'package/nested-wayland-session/cli/Cargo.toml',
              ),
              'utf8',
            ), },);
            if (paths.length !== 0) {
              throw new Error(`the nested compositor release build now names path dependencies (${paths.join('; ',)}); the cache key must then hash that folder too`,);
            }
            expect(paths,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
