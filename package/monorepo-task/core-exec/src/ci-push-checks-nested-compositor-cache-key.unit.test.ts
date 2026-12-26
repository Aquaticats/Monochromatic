/**
 Cases for the nested compositor's cache key and the check of a build restored from the cache, with a fixture checkout
 that holds the compositor crate, its path dependency and the toolchain lock.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  familyOfKey,
  NESTED_COMPOSITOR_BINARY_PATH,
  NESTED_COMPOSITOR_CACHE_KEY_PREFIX,
  NESTED_COMPOSITOR_CACHE_VERIFIED_MARKER,
  nestedCompositorCacheKeyOf,
  nestedCompositorCachePartsOf,
  pathDependencyPathsOf,
  toolchainVersionOf,
  unavailableLibraryVersionOf,
  type NestedCompositorCacheKey,
  type NestedCompositorRunnerImage,
} from '../dist/final/node/testing-publish-and-cache-steps.mjs';
import {
  cachedCompositorVerdictOf,
  compositorFailureOf,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

//region The fixture

/**
 The compositor crate folder.
 */
const COMPOSITOR_CRATE = 'package/nested-wayland-session/cli';

/**
 The path dependency folder.
 */
const PATH_DEPENDENCY = 'package/speed-comparison-in-turns/core-rust';

/**
 The runner image the fixture keys by default.
 */
const DEFAULT_RUNNER: NestedCompositorRunnerImage = {
  os: 'Linux',
  arch: 'X64',
  imageOs: 'ubuntu24',
  imageVersion: '20261225.1.0',
};

/**
 The linked system library versions the fixture keys by default.
 */
const DEFAULT_LIBRARIES: Readonly<Record<string, string>> = {
  'wayland-server': '1.26.0',
  xkbcommon: '1.13.3',
  libdrm: '2.4.134',
};

/**
 The toolchain version the fixture's lock names by default.
 */
const DEFAULT_TOOLCHAIN = 'nightly-2026-12-26';

/**
 What a fixture test may change about the checkout.
 */
type FixtureChange = {
  readonly source?: string;
  readonly pathDependencySource?: string;
  readonly lock?: string;
  readonly toolchain?: string;
  readonly manifest?: string;
  readonly withSource?: boolean;
};

/**
 Writes one file below the fixture root, creating its folder first.

 @param path - Absolute path to write

 @param text - File contents

 @example
 ```ts
 await writeFixtureFile('/tmp/a/Cargo.toml', '');
 ```
 */
async function writeFixtureFile(path: string, text: string,): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    text,
    'utf8',
  );
}

/**
 Writes a checkout holding the compositor crate, its path dependency and the toolchain lock.

 @param root - Temporary checkout root

 @param change - What to change from the default fixture

 @example
 ```ts
 await writeFixture({ root: folder.path });
 ```
 */
async function writeFixture({
  root,
  change = {},
}: {
  readonly root: string;
  readonly change?: FixtureChange;
},): Promise<void> {
  /**
   The compositor manifest, unless the test supplies one.
   */
  const manifest = change.manifest ?? [
    '[package]',
    'name = "monochromatic-nested-wayland-session"',
    'version = "0.7.1"',
    '',
    '[dev-dependencies]',
    `monochromatic-speed-comparison-in-turns = { path = "../../speed-comparison-in-turns/core-rust", version = "=0.1.0-alpha.1" }`,
    '',
  ].join('\n',);
  await writeFixtureFile(
    join(
      root,
      COMPOSITOR_CRATE,
      'Cargo.toml',
    ),
    manifest,
  );
  await writeFixtureFile(
    join(
      root,
      COMPOSITOR_CRATE,
      'Cargo.lock',
    ),
    change.lock ?? 'version = 4\n',
  );
  if (change.withSource !== false) {
    await writeFixtureFile(
      join(
        root,
        COMPOSITOR_CRATE,
        'src',
        'main.rs',
      ),
      change.source ?? 'fn main() {}\n',
    );
  }
  await writeFixtureFile(
    join(
      root,
      PATH_DEPENDENCY,
      'Cargo.toml',
    ),
    [
      '[package]',
      'name = "monochromatic-speed-comparison-in-turns"',
      'version = "0.1.0-alpha.1"',
      '',
    ].join('\n',),
  );
  await writeFixtureFile(
    join(
      root,
      PATH_DEPENDENCY,
      'src',
      'lib.rs',
    ),
    change.pathDependencySource ?? 'pub fn wait() {}\n',
  );
  await writeFixtureFile(
    join(
      root,
      'chromapm.lock.json',
    ),
    JSON.stringify({
      tools: {
        rust: { version: change.toolchain ?? DEFAULT_TOOLCHAIN, },
      },
    },),
  );
}

/**
 The cache key of a fixture checkout.

 @param root - Temporary checkout root

 @param runner - Runner image to hash

 @param libraryVersions - Linked library versions to hash

 @returns The key and digest

 @example
 ```ts
 await keyOfFixture({ root: folder.path });
 ```
 */
async function keyOfFixture({
  root,
  runner = DEFAULT_RUNNER,
  libraryVersions = DEFAULT_LIBRARIES,
}: {
  readonly root: string;
  readonly runner?: NestedCompositorRunnerImage;
  readonly libraryVersions?: Readonly<Record<string, string>>;
},): Promise<NestedCompositorCacheKey> {
  /**
   The toolchain version read from the fixture's lock.
   */
  const toolchainVersion = toolchainVersionOf({ lockText: await readFile(
    join(
      root,
      'chromapm.lock.json',
    ),
    'utf8',
  ), },);
  /**
   Every part of the key.
   */
  const parts = await nestedCompositorCachePartsOf({
    cwd: root,
    runnerImage: runner,
    toolchainVersion,
    libraryVersions,
  },);
  return nestedCompositorCacheKeyOf({ parts, },);
}

//endregion The fixture

await describe({
  name: '',
  children: [
    describe({
      name: nestedCompositorCacheKeyOf.name,
      children: [
        it({
          name: 'makes one key from the same inputs, shaped as a family and a digest the prune recognizes',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-key-', },);
            await writeFixture({ root: folder.path, },);
            /**
             The first key.
             */
            const first = await keyOfFixture({ root: folder.path, },);
            /**
             The same inputs hashed again.
             */
            const second = await keyOfFixture({ root: folder.path, },);
            expect(first,).toEqual(second,);
            expect(first.digest,).toHaveLength(64,);
            expect(first.key,).toBe(`${NESTED_COMPOSITOR_CACHE_KEY_PREFIX}-Linux-${first.digest}`,);
            expect(familyOfKey(first.key,),).toBe(`${NESTED_COMPOSITOR_CACHE_KEY_PREFIX}-Linux`,);
          },
        },),
        it({
          name: 'changes the key when the compositor source changes',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-source-', },);
            await writeFixture({ root: folder.path, },);
            /**
             The key before the source changes.
             */
            const before = await keyOfFixture({ root: folder.path, },);
            await writeFixtureFile(
              join(
                folder.path,
                COMPOSITOR_CRATE,
                'src',
                'main.rs',
              ),
              'fn main() { println!("changed"); }\n',
            );
            /**
             The key after the source changes.
             */
            const after = await keyOfFixture({ root: folder.path, },);
            expect(after.key,).not.toBe(before.key,);
          },
        },),
        it({
          name: 'changes the key when a path dependency changes',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-dependency-', },);
            await writeFixture({ root: folder.path, },);
            /**
             The key before the path dependency changes.
             */
            const before = await keyOfFixture({ root: folder.path, },);
            await writeFixtureFile(
              join(
                folder.path,
                PATH_DEPENDENCY,
                'src',
                'lib.rs',
              ),
              'pub fn wait() { std::thread::yield_now(); }\n',
            );
            /**
             The key after the path dependency changes.
             */
            const after = await keyOfFixture({ root: folder.path, },);
            expect(after.key,).not.toBe(before.key,);
          },
        },),
        it({
          name: 'changes the key when the lock file changes',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-lock-', },);
            await writeFixture({ root: folder.path, },);
            /**
             The key before the lock changes.
             */
            const before = await keyOfFixture({ root: folder.path, },);
            await writeFixtureFile(
              join(
                folder.path,
                COMPOSITOR_CRATE,
                'Cargo.lock',
              ),
              'version = 4\n# a new locked crate\n',
            );
            /**
             The key after the lock changes.
             */
            const after = await keyOfFixture({ root: folder.path, },);
            expect(after.key,).not.toBe(before.key,);
          },
        },),
        it({
          name: 'changes the key when the locked Rust toolchain changes',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-toolchain-', },);
            await writeFixture({ root: folder.path, },);
            /**
             The key with one toolchain lock.
             */
            const before = await keyOfFixture({ root: folder.path, },);
            await writeFixture({
              root: folder.path,
              change: { toolchain: 'nightly-2026-12-27', },
            },);
            /**
             The key with another toolchain lock.
             */
            const after = await keyOfFixture({ root: folder.path, },);
            expect(after.key,).not.toBe(before.key,);
          },
        },),
        it({
          name: 'changes the key when a linked system library version changes',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-libraries-', },);
            await writeFixture({ root: folder.path, },);
            /**
             The key with the default libraries.
             */
            const before = await keyOfFixture({ root: folder.path, },);
            /**
             The key with another xkbcommon version.
             */
            const after = await keyOfFixture({
              root: folder.path,
              libraryVersions: {
                ...DEFAULT_LIBRARIES,
                xkbcommon: '1.14.0',
              },
            },);
            expect(after.key,).not.toBe(before.key,);
          },
        },),
        it({
          name: 'changes the key when the runner image changes, and names an absent runner label unknown',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-runner-', },);
            await writeFixture({ root: folder.path, },);
            /**
             The key on the default runner image.
             */
            const before = await keyOfFixture({ root: folder.path, },);
            /**
             The key on another image version.
             */
            const otherVersion = await keyOfFixture({
              root: folder.path,
              runner: {
                ...DEFAULT_RUNNER,
                imageVersion: '20261226.1.0',
              },
            },);
            expect(otherVersion.key,).not.toBe(before.key,);
            /**
             The key on another image operating system.
             */
            const otherImage = await keyOfFixture({
              root: folder.path,
              runner: {
                ...DEFAULT_RUNNER,
                imageOs: 'ubuntu26',
              },
            },);
            expect(otherImage.key,).not.toBe(before.key,);
            /**
             The key when the runner reports no operating system.
             */
            const unknownOs = await keyOfFixture({
              root: folder.path,
              runner: {
                ...DEFAULT_RUNNER,
                os: '',
              },
            },);
            expect(unknownOs.key.startsWith(`${NESTED_COMPOSITOR_CACHE_KEY_PREFIX}-unknown-`,),).toBe(true,);
          },
        },),
        it({
          name: 'hashes the manifest alone for a crate that has no source folder',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-no-source-', },);
            await writeFixture({
              root: folder.path,
              change: { withSource: false, },
            },);
            /**
             The key of the crate without `src/`.
             */
            const key = await keyOfFixture({ root: folder.path, },);
            expect(key.key,).toContain(`${NESTED_COMPOSITOR_CACHE_KEY_PREFIX}-Linux-`,);
          },
        },),
      ],
    },),
    describe({
      name: pathDependencyPathsOf.name,
      children: [
        it({
          name: 'finds path dependencies in every dependency table and ignores target and workspace tables',
          fn: async () => {
            /**
             A manifest exercising each dependency table shape.
             */
            const manifestText = [
              '[package]',
              'name = "x"',
              'version = "0.1.0"',
              '',
              '[lib]',
              'path = "src/lib.rs"',
              '',
              '[dependencies]',
              'a = { path = "../a" }',
              '',
              '[dev-dependencies]',
              'b = { path = "../b" }',
              '',
              '[build-dependencies]',
              'c = { path = "../c" }',
              '',
              '[dependencies.d]',
              'path = "../d"',
              '',
              '[workspace.dependencies]',
              'e = { path = "../e" }',
              '',
              '[profile.release]',
              'opt-level = 3',
            ].join('\n',);
            expect(pathDependencyPathsOf({ manifestText, },),).toEqual([
              '../a',
              '../b',
              '../c',
              '../d',
              '../e',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: toolchainVersionOf.name,
      children: [
        it({
          name: 'reads the locked rust version and refuses a lock that names none',
          fn: async () => {
            expect(toolchainVersionOf({ lockText: JSON.stringify({ tools: { rust: { version: DEFAULT_TOOLCHAIN, }, }, },), },),)
              .toBe(DEFAULT_TOOLCHAIN,);
            expect(function refuses(): void {
              toolchainVersionOf({ lockText: JSON.stringify({ tools: { rust: {}, }, },), },);
            },).toThrow('tools.rust.version',);
          },
        },),
      ],
    },),
    describe({
      name: unavailableLibraryVersionOf.name,
      children: [
        it({
          name: 'marks a library whose version pkg-config could not answer with a stable entry',
          fn: async () => {
            expect(unavailableLibraryVersionOf({ status: 127, },),).toBe('unavailable=127',);
          },
        },),
      ],
    },),
    describe({
      name: cachedCompositorVerdictOf.name,
      children: [
        it({
          name: 'reports a missing restored build without starting anything',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-missing-', },);
            await writeFixture({ root: folder.path, },);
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
          name: 'accepts a restored build that starts and prints the manifest\'s name and version',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-usable-', },);
            await writeFixture({ root: folder.path, },);
            await writeFixtureFile(
              join(
                folder.path,
                NESTED_COMPOSITOR_BINARY_PATH,
              ),
              'stand-in binary\n',
            );
            /**
             What the check answered.
             */
            const verdict = await cachedCompositorVerdictOf({
              cwd: folder.path,
              run: async function answer(request,) {
                expect(request.args,).toEqual(['--version',],);
                return {
                  status: 0,
                  stdout: 'monochromatic-nested-wayland-session 0.7.1\n',
                  stderr: '',
                };
              },
            },);
            expect(verdict,).toEqual({
              usable: true,
              missing: false,
              detail: 'monochromatic-nested-wayland-session 0.7.1',
            },);
          },
        },),
        it({
          name: 'refuses a restored build that prints another version, ends badly or cannot start',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-unusable-', },);
            await writeFixture({ root: folder.path, },);
            await writeFixtureFile(
              join(
                folder.path,
                NESTED_COMPOSITOR_BINARY_PATH,
              ),
              'stand-in binary\n',
            );
            /**
             A build that printed another version.
             */
            const wrongVersion = await cachedCompositorVerdictOf({
              cwd: folder.path,
              run: async function wrong() {
                return {
                  status: 0,
                  stdout: 'monochromatic-nested-wayland-session 0.7.0\n',
                  stderr: '',
                };
              },
            },);
            expect(wrongVersion.usable,).toBe(false,);
            expect(wrongVersion.missing,).toBe(false,);
            expect(wrongVersion.detail,).toContain('0.7.0',);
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
          name: 'takes a usable cached build without fetching or building it, and leaves the marker that the window test build dependency reads',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'nested-compositor-cached-', },);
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
                NESTED_COMPOSITOR_CACHE_VERIFIED_MARKER,
              ),
              'utf8',
            ),).toBe('monochromatic-nested-wayland-session 0.7.1\n',);
          },
        },),
        it({
          name: 'fetches and builds as before when no usable cached build is there, and says so',
          fn: async () => {
            /**
             The calls the stand-ins recorded.
             */
            const calls: string[] = [];
            /**
             The lines the pass printed.
             */
            const printed: string[] = [];
            /**
             What became of the compositor after a missing cached build.
             */
            const prepared = await compositorFailureOf({
              cwd: '/checkout',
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
                  usable: false,
                  missing: true,
                  detail: 'no cached build is there',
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
            expect(prepared,).toEqual({
              reason: '',
              built: true,
              fromCache: false,
            },);
            expect(printed.join('\n',),).toContain('building it as before',);
            /**
             What became of the compositor after an unusable cached build.
             */
            const unusable = await compositorFailureOf({
              cwd: '/checkout',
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
                  usable: false,
                  missing: false,
                  detail: 'its --version printed another version',
                };
              },
              print: function record(line: string,): void {
                printed.push(line,);
              },
            },);
            expect(unusable.built,).toBe(true,);
            expect(printed.join('\n',),).toContain('cannot be used',);
          },
        },),
        it({
          name: 'reports a failed fetch or build with the same reason as before',
          fn: async () => {
            /**
             What became of the compositor when the fetch failed.
             */
            const unfetched = await compositorFailureOf({
              cwd: '/checkout',
              fetch: async function failedFetch() {
                return {
                  status: 101,
                  stdout: '',
                  stderr: '',
                };
              },
              runNeeded: async function neverBuilt() {
                throw new Error('the compositor was built without its dependencies',);
              },
              verify: async function missing() {
                return {
                  usable: false,
                  missing: true,
                  detail: 'none',
                };
              },
              print: function quiet() {},
            },);
            expect(unfetched,).toEqual({
              reason: 'the locked dependencies of the nested compositor could not be fetched: cargo ended with exit status 101',
              built: false,
              fromCache: false,
            },);
            /**
             What became of the compositor when the build failed.
             */
            const unbuilt = await compositorFailureOf({
              cwd: '/checkout',
              fetch: async function fetched() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
              runNeeded: async function failedBuild() {
                return {
                  status: 1,
                  output: 'error: could not compile',
                };
              },
              verify: async function missing() {
                return {
                  usable: false,
                  missing: true,
                  detail: 'none',
                };
              },
              print: function quiet() {},
            },);
            expect(unbuilt.reason,).toBe('the nested compositor could not be built: its test task ended with exit status 1',);
            expect(unbuilt.built,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
