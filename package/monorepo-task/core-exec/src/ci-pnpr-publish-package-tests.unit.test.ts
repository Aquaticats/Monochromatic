/**
 Cases for how one shard of a publish to pnpr tests and packs its packages: the push checks' own run of builds, type
 checks and tests, with stand-ins for Pants and for the packing program.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  packedDifferences,
  publishTestSummaryOf,
  runPackProgram,
  tarballNameOf,
  testAndPackPackages,
  testPackages,
  type PublishTestResult,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

//region Fixtures

/**
 A unit test target of a generated `BUILD` file.
 */
const TEST_TARGET = 'adhoc_tool(\n    name="test.unit",\n)\n';

/**
 A type check target of a generated `BUILD` file, which names the compiler's wrapper as the generated script does.
 */
const TYPE_CHECK_TARGET = 'adhoc_tool(\n    name="lint.types",\n    args=["-e", "run(\'tsrs-filter\')"],\n)\n';

/**
 A build target of a generated `BUILD` file.
 */
const BUILD_TARGET = 'adhoc_tool(\n    name="build",\n)\n';

/**
 The step program as the workflow runs it, from source.
 */
const STEP_PROGRAM = fileURLToPath(new URL('ci-pnpr-publish-package-tests.ts', import.meta.url,),);

/**
 The matrix program as the workflow runs it, from source.
 */
const MATRIX_PROGRAM = fileURLToPath(new URL('ci-pnpr-publish-package-tests-matrix.ts', import.meta.url,),);

/**
 A scratch folder holding the given files, removed on scope exit.

 @param textByPath - contents by path in the folder

 @returns the folder and a way to remove it

 @example
 ```ts
 await using checkout = await scratchCheckout({ 'package/a/core/BUILD': TEST_TARGET });
 ```
 */
async function scratchCheckout(textByPath: Readonly<Record<string, string>>,): Promise<{
  readonly root: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The folder.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'pnpr-publish-tests-',
  ),);
  await Promise.all(Object.entries(textByPath,)
    .map(async function writeOne([
      path,
      text,
    ]: readonly [
      string,
      string
    ],): Promise<void> {
      await mkdir(
        join(
          root,
          dirname(path,),
        ),
        { recursive: true, },
      );
      await writeFile(
        join(
          root,
          path,
        ),
        text,
      );
    },),);
  return {
    root,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 How the stand-ins answer for one folder.
 */
type Behavior = {
  /**
   Exit status of its unit tests.
   */
  readonly testStatus?: number;
  /**
   What its unit tests print.
   */
  readonly testOutput?: string;
  /**
   Exit status of the packing program.
   */
  readonly packStatus?: number;
  /**
   Built files its tests changed.
   */
  readonly changed?: readonly string[];
  /**
   What comparing its built files throws.
   */
  readonly comparingThrows?: string;
};

/**
 Tests and packs the folders of a checkout through the push checks' own package run.

 @param root - the checkout

 @param folders - the shard's packages

 @param behaviors - how the stand-ins answer, by folder

 @returns what was done, in order, and what was found

 @example
 ```ts
 await runShard({ root: '/repo', folders: ['package/a/core'], behaviors: {} });
 ```
 */
async function runShard({
  root,
  folders,
  behaviors = {},
}: {
  readonly root: string;
  readonly folders: readonly string[];
  readonly behaviors?: Readonly<Record<string, Behavior>>;
},): Promise<{
  readonly steps: readonly string[];
  readonly results: readonly PublishTestResult[];
}> {
  /**
   What was done, in order.
   */
  const steps: string[] = [];
  /**
   What was found.
   */
  const results = await testAndPackPackages({
    folders,
    cwd: root,
    outputDirectory: join(
      root,
      'out',
    ),
    test: async function testAsAPush(request,) {
      return await testPackages({
        ...request,
        needs: [],
        needsOf: async function needsNothing() {
          return {
            ownOutput: false,
            generatedSource: false,
            dependencyFolders: [],
          };
        },
        runBuild: async function build({ folder, },) {
          steps.push(`build ${folder}`,);
          return {
            status: 0,
            stdout: '',
          };
        },
        runTypeCheck: async function typeCheck({ step, },) {
          steps.push(`type check ${step.target}`,);
          return {
            status: 0,
            output: 'TSFILE: stands in for a line of the compiler\n',
          };
        },
        print: function printNothing() {},
        printError: function printNothingEither() {},
      },);
    },
    runTest: async function runTest({ folder, },) {
      steps.push(`test ${folder}`,);
      return {
        status: behaviors[folder]?.testStatus ?? 0,
        output: behaviors[folder]?.testOutput ?? '',
      };
    },
    pack: async function pack({
      folder,
      build,
    },) {
      steps.push(`pack ${folder}${build ? ' after building it' : ''}`,);
      return {
        status: behaviors[folder]?.packStatus ?? 0,
        output: '',
      };
    },
    differences: async function differences({ folder, },) {
      steps.push(`compare ${folder}`,);
      /**
       What the comparison fails with, if it does.
       */
      const thrown = behaviors[folder]?.comparingThrows;
      if (thrown !== undefined) throw new Error(thrown,);
      return behaviors[folder]?.changed ?? [];
    },
  },);
  return {
    steps,
    results,
  };
}

/**
 Runs a step program with these variables beside the inherited ones.

 @param program - the program's path

 @param env - variables to set

 @returns its exit status

 @example
 ```ts
 await statusOf({ program: STEP_PROGRAM, env: {} });
 ```
 */
async function statusOf({
  program,
  env,
}: {
  readonly program: string;
  readonly env: Readonly<Record<string, string>>;
},): Promise<unknown> {
  /**
   The running program.
   */
  const child = spawn(
    process.execPath,
    [program,],
    {
      env: {
        ...process.env,
        ...env,
      },
      stdio: 'ignore',
    },
  );
  /**
   How it ended.
   */
  const ended: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   The exit status.
   */
  const [status,] = ended;
  return status;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: testAndPackPackages.name,
      children: [
        it({
          name: 'builds and type checks a package as a push does, packs it, then tests it and compares what it tested with the tarball',
          fn: async () => {
            await using checkout = await scratchCheckout({
              'package/a/core/BUILD': `${BUILD_TARGET}${TYPE_CHECK_TARGET}${TEST_TARGET}`,
            },);
            const {
              steps,
              results,
            } = await runShard({
              root: checkout.root,
              folders: ['package/a/core',],
            },);
            expect(steps,).toStrictEqual([
              'build package/a/core',
              'type check //package/a/core:lint:types',
              'pack package/a/core',
              'test package/a/core',
              'compare package/a/core',
            ],);
            expect(results,).toStrictEqual([
              {
                folder: 'package/a/core',
                verdict: 'green',
                reason: '',
                failingLines: [],
                tarball: 'a--core.tgz',
                untested: '',
              },
            ],);
          },
        },),
        it({
          name: 'holds back a package whose tests fail and leaves the others green',
          fn: async () => {
            await using checkout = await scratchCheckout({
              'package/a/red/BUILD': TEST_TARGET,
              'package/a/fine/BUILD': TEST_TARGET,
            },);
            const { results, } = await runShard({
              root: checkout.root,
              folders: [
                'package/a/red',
                'package/a/fine',
              ],
              behaviors: {
                'package/a/red': {
                  testStatus: 1,
                  testOutput: 'AssertionError: stands in for a failed test\n',
                },
              },
            },);
            expect(results.map(function toVerdict(result,) {
              return [
                result.folder,
                result.verdict,
                result.tarball,
              ];
            },),).toStrictEqual([
              [
                'package/a/red',
                'red',
                '',
              ],
              [
                'package/a/fine',
                'green',
                'a--fine.tgz',
              ],
            ],);
            expect(results[0]?.failingLines,).toStrictEqual(['AssertionError: stands in for a failed test',],);
          },
        },),
        it({
          name: 'packs a package again, without building it, when its test run left other built files',
          fn: async () => {
            await using checkout = await scratchCheckout({ 'package/a/core/BUILD': TEST_TARGET, },);
            const {
              steps,
              results,
            } = await runShard({
              root: checkout.root,
              folders: ['package/a/core',],
              behaviors: { 'package/a/core': { changed: ['dist/final/index.mjs differs from the tarball\'s',], }, },
            },);
            expect(steps,).toStrictEqual([
              'pack package/a/core after building it',
              'test package/a/core',
              'compare package/a/core',
              'pack package/a/core',
            ],);
            expect(results[0]?.verdict,).toBe('green',);
          },
        },),
        it({
          name: 'holds back only the package whose comparison threw, and finishes the others',
          fn: async () => {
            await using checkout = await scratchCheckout({
              'package/a/odd/BUILD': TEST_TARGET,
              'package/a/fine/BUILD': TEST_TARGET,
            },);
            const { results, } = await runShard({
              root: checkout.root,
              folders: [
                'package/a/odd',
                'package/a/fine',
              ],
              behaviors: { 'package/a/odd': { comparingThrows: 'stands in for an unreadable built file', }, },
            },);
            expect(results.map(function toVerdict(result,) {
              return result.verdict;
            },),).toStrictEqual([
              'red',
              'green',
            ],);
            expect(results[0]?.reason,).toContain('stands in for an unreadable built file',);
          },
        },),
        it({
          name: 'runs the unit tests a push leaves to another of its checks',
          fn: async () => {
            await using checkout = await scratchCheckout({
              'package/env-local-json/core/BUILD': `${TYPE_CHECK_TARGET}${TEST_TARGET}`,
            },);
            const { steps, } = await runShard({
              root: checkout.root,
              folders: ['package/env-local-json/core',],
            },);
            expect(steps,).toContain('test package/env-local-json/core',);
          },
        },),
        it({
          name: 'builds a package before packing it when no test of it runs, and says why none did',
          fn: async () => {
            await using checkout = await scratchCheckout({
              'package/a/typed/BUILD': `${BUILD_TARGET}${TYPE_CHECK_TARGET}`,
              'package/a/bare/BUILD': BUILD_TARGET,
              'package/a/empty/BUILD': TEST_TARGET,
            },);
            const {
              steps,
              results,
            } = await runShard({
              root: checkout.root,
              folders: [
                'package/a/typed',
                'package/a/bare',
                'package/a/empty',
              ],
              behaviors: {
                'package/a/empty': {
                  testOutput: '//package/a/empty:test:unit runs no file: it is exempt\n',
                },
              },
            },);
            expect(steps,).toContain('pack package/a/typed after building it',);
            expect(steps,).toContain('pack package/a/bare after building it',);
            expect(results.map(function toUntested(result,) {
              return result.untested;
            },),).toStrictEqual([
              'its BUILD declares no test.unit target, so only its type check ran',
              'its BUILD declares no type check and no unit test target, so a push runs nothing of it either',
              'its test task ran no test file',
            ],);
          },
        },),
        it({
          name: 'holds back a package that cannot be packed',
          fn: async () => {
            await using checkout = await scratchCheckout({ 'package/a/core/BUILD': BUILD_TARGET, },);
            const { results, } = await runShard({
              root: checkout.root,
              folders: ['package/a/core',],
              behaviors: { 'package/a/core': { packStatus: 1, }, },
            },);
            expect(results[0]?.reason,).toBe('it could not be built and packed (exit status 1)',);
          },
        },),
      ],
    },),
    describe({
      name: packedDifferences.name,
      children: [
        it({
          name: 'compares a file that lies directly in dist, and names every built file of a folder that is gone',
          fn: async () => {
            await using checkout = await scratchCheckout({
              'packed/package/package.json': '{}',
              'packed/package/dist/face.otf': 'stands in for a font\n',
              'packed/package/dist/final/index.mjs': 'export {};\n',
              'package/a/core/dist/face.otf': 'stands in for a font\n',
              'package/a/core/dist/final/index.mjs': 'export {};\n',
            },);
            const tarball = join(
              checkout.root,
              'a--core.tgz',
            );
            await once(
              spawn(
                'tar',
                [
                  '--create',
                  '--gzip',
                  '--file',
                  tarball,
                  '--directory',
                  join(
                    checkout.root,
                    'packed',
                  ),
                  'package',
                ],
              ),
              'close',
            );
            const request = {
              folder: 'package/a/core',
              tarball,
              cwd: checkout.root,
            };
            expect(await packedDifferences(request,),).toStrictEqual([],);
            await writeFile(
              join(
                checkout.root,
                'package/a/core/dist/face.otf',
              ),
              'another font\n',
            );
            await rm(
              join(
                checkout.root,
                'package/a/core/dist/final',
              ),
              { recursive: true, },
            );
            expect((await packedDifferences(request,)).toSorted(),).toStrictEqual([
              'dist/face.otf differs from the tarball\'s',
              'dist/final/index.mjs is gone',
            ],);
          },
        },),
        it({
          name: 'names a built file that changed since it was packed, and passes over one the tarball leaves out',
          fn: async () => {
            await using checkout = await scratchCheckout({
              'packed/package/package.json': '{}',
              'packed/package/dist/final/index.mjs': 'export {};\n',
              'package/a/core/dist/final/index.mjs': 'export {};\n',
              'package/a/core/dist/final/left-out.d.mts': 'export {};\n',
            },);
            const tarball = join(
              checkout.root,
              'a--core.tgz',
            );
            await once(
              spawn(
                'tar',
                [
                  '--create',
                  '--gzip',
                  '--file',
                  tarball,
                  '--directory',
                  join(
                    checkout.root,
                    'packed',
                  ),
                  'package',
                ],
              ),
              'close',
            );
            const request = {
              folder: 'package/a/core',
              tarball,
              cwd: checkout.root,
            };
            expect(await packedDifferences(request,),).toStrictEqual([],);
            await writeFile(
              join(
                checkout.root,
                'package/a/core/dist/final/index.mjs',
              ),
              'export const changed = true;\n',
            );
            expect(await packedDifferences(request,),).toStrictEqual(['dist/final/index.mjs differs from the tarball\'s',],);
          },
        },),
      ],
    },),
    describe({
      name: runPackProgram.name,
      children: [
        it({
          name: 'starts the packing program of the pnpr package with the folder, the file and whether to build',
          fn: async () => {
            await using checkout = await scratchCheckout({
              'package/config/pnpr/src/pack-tested-package.ts': 'console.log(process.argv.slice(2).join(" "));\n',
            },);
            const run = await runPackProgram({
              folder: 'package/a/core',
              tarball: '/tmp/a--core.tgz',
              build: true,
              cwd: checkout.root,
            },);
            expect(run,).toStrictEqual({
              status: 0,
              output: 'package/a/core /tmp/a--core.tgz --build\n',
            },);
          },
        },),
      ],
    },),
    describe({
      name: tarballNameOf.name,
      children: [
        it({
          name: 'keeps folders of one name in two categories apart',
          fn: async () => {
            expect([
              tarballNameOf('package/a/core',),
              tarballNameOf('package/b/core',),
            ],).toStrictEqual([
              'a--core.tgz',
              'b--core.tgz',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: publishTestSummaryOf.name,
      children: [
        it({
          name: 'counts green packages and names each held-back one with why and its failing lines',
          fn: async () => {
            expect(publishTestSummaryOf([
              {
                folder: 'package/a/red',
                verdict: 'red',
                reason: 'its test task ended with exit status 1',
                failingLines: ['stands in for a failing line',],
                tarball: '',
                untested: '',
              },
            ],),).toStrictEqual([
              '0 package(s) green, 1 held back',
              'held back package/a/red: its test task ended with exit status 1',
              '    stands in for a failing line',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: 'the step programs',
      children: [
        it({
          name: 'the test step ends red when its package list names nothing',
          fn: async () => {
            expect(await statusOf({
              program: STEP_PROGRAM,
              env: {
                PACKAGES: ' ',
                SHARD: '1/1',
              },
            },),).toBe(1,);
          },
        },),
        it({
          name: 'the matrix step writes one leg for one quick package',
          fn: async () => {
            await using checkout = await scratchCheckout({ output: '', },);
            const output = join(
              checkout.root,
              'output',
            );
            expect(await statusOf({
              program: MATRIX_PROGRAM,
              env: {
                PACKAGES: 'package/or-throw/core',
                GITHUB_OUTPUT: output,
              },
            },),).toBe(0,);
            expect(await readFile(
              output,
              'utf8',
            ),).toBe('matrix=[{"shard":1,"shards":1}]\n',);
          },
        },),
      ],
    },),
  ],
},);
