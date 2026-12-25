/**
 Guards that every package whose unit tests read a file of its own build has a `test.unit` task that builds that file
 first, and names the package, the test file and the line to add when one does not.
 */

import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { targetsOfBuildFiles, targetsOfCheckout, } from './pants-build-file-targets-fixture.ts';
import {
  PACKAGES_THAT_CANNOT_BUILD_FIRST,
  testsWhoseTaskDoesNotBuildThem,
  type PackageThatCannotBuildFirst,
} from './tests-that-read-their-own-build-fixture.ts';
import {
  checkoutOf,
  type Checkout,
} from './what-each-pants-target-writes-and-runs-fixture.ts';

//region Fixtures

/**
 Longest one reading of every committed BUILD file and test file may take.
 */
const READING_TIMEOUT_MILLISECONDS = 120_000;

/**
 Find the repository root from a starting directory.

 @param start - directory inside the repository

 @returns absolute repository root
 */
function findMonorepoRoot(start: string,): string {
  /**
   Current directory while walking to the root.
   */
  let current = start;
  while (!existsSync(join(current, 'pants.toml',),)) {
    /**
     Parent directory, equal to current at the filesystem root.
     */
    const parent = dirname(current,);
    if (parent === current) return start;
    current = parent;
  }
  return current;
}

/**
 Read one checkout.

 @param root - checkout's folder

 @returns its targets with what each writes and runs
 */
async function read(root: string,): Promise<Checkout> {
  return await checkoutOf({
    targets: await targetsOfBuildFiles({
      root,
      buildFiles: ['package/a/b/BUILD',],
    },),
    root,
  },);
}

/**
 One `adhoc_tool` declaration of a fixture, in the committed layout.

 @param name - target's name

 @param extra - the further argument lines

 @returns the declaration
 */
function step({
  name,
  extra,
}: {
  readonly name: string;
  readonly extra: readonly string[];
},): string {
  return ['adhoc_tool(', `    name="${name}",`, ...extra.map(function indented(line,) {
    return `    ${line},`;
  },), ')', '',].join('\n',);
}

/**
 The lists every fixture package declares.
 */
const PACKAGE_LISTS = [
  'files(name="sources", sources=["**/*", "!dist/**"])',
  'files(name="build_outputs", sources=["dist/**"])',
  'files(name="build_outputs_without_node", sources=["dist/**", "!dist/final/node/**"])',
  '',
].join('\n',);

/**
 The steps that build the fixture's `dist/final/node` folder.
 */
const BUILD_STEPS = [
  step({
    name: 'build',
    extra: [
      'runnable="//:node"',
      'args=["-e", ""]',
      'execution_dependencies=[":sources", ":build.js.node"]',
      'workdir="."',
      'environment="workspace"',
      'cache_scope="session"',
    ],
  },),
  step({
    name: 'build.js.node',
    extra: [
      'runnable="//:rolldown"',
      'args=["--config", "rolldown.node.config.ts"]',
      'execution_dependencies=[":sources"]',
      'workdir="."',
      'environment="workspace"',
      'cache_scope="session"',
    ],
  },),
].join('\n',);

/**
 A unit test step of the fixture.

 @param dependencies - its `execution_dependencies`

 @returns the declaration
 */
function testUnit(dependencies: readonly string[],): string {
  return step({
    name: 'test.unit',
    extra: [
      'runnable="//:node"',
      'args=["--test"]',
      `execution_dependencies=[${dependencies.map(function quoted(address,) {
        return `"${address}"`;
      },)
        .join(', ',)}]`,
      'workdir="."',
      'environment="workspace"',
      'cache_scope="success"',
    ],
  },);
}

/**
 A throwaway checkout holding one package and one unit test file.
 */
type Fixture = {
  readonly checkout: Checkout;
  readonly root: string;
  readonly testFiles: readonly string[];
};

/**
 Read a throwaway checkout holding one package and one unit test file and run a check while it exists.

 @param options - the fixture's BUILD dependencies, manifest exports and test file text

 @param check - what to check with the fixture

 @returns the check's result
 */
async function withFixture<Result>({
  dependencies,
  exportsValue,
  testText,
}: {
  readonly dependencies: readonly string[];
  readonly exportsValue: string;
  readonly testText: string;
}, check: (fixture: Fixture,) => Promise<Result>,): Promise<Result> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'pants-test-build-',),);
  /**
   Fixture checkout's folder.
   */
  const root = directory.path;
  /**
   The package's folder.
   */
  const folder = join(root, 'package/a/b',);
  await mkdir(join(folder, 'src',), { recursive: true, },);
  /**
   The fixture's relative test file path.
   */
  const testFile = 'package/a/b/src/probe.unit.test.ts';
  await Promise.all([
    writeFile(join(folder, 'BUILD',), [PACKAGE_LISTS, BUILD_STEPS, testUnit(dependencies,),].join('\n',),),
    writeFile(join(folder, 'rolldown.node.config.ts',), 'export { default, } from \'@scope/config-rolldown/.node.ts\';\n',),
    writeFile(join(folder, 'package.json',), `{"name":"@scope/probe","exports":{".":${exportsValue}}}\n`,),
    writeFile(join(root, testFile,), testText,),
  ],);
  return await check({
    checkout: await read(root,),
    root,
    testFiles: [testFile,],
  },);
}

//endregion Fixtures

/**
 This repository's checkout, targets and test files, read once for the committed cases.
 */
const root = findMonorepoRoot(process.cwd(),);
const committed = await checkoutOf({
  targets: await targetsOfCheckout(root,),
  root,
},);
const committedTestFiles = [...new Set(await listFilesWithGit({
  repositoryRoot: root,
  filesAskedFor: 'tracked',
  pathspecs: [
    ':(glob)package/**/*.unit.test.ts',
    ':(glob)package/**/*.test.ts',
  ],
},),),];

await describe({
  name: '',
  children: [
    describe({
      name: 'the committed tests',
      children: [
        it({
          name: 'every test.unit task builds the files its tests read',
          fn: async () => {
            /**
             The findings from reading every committed BUILD and test file.
             */
            const findings = await testsWhoseTaskDoesNotBuildThem({
              checkout: committed,
              root,
              testFiles: committedTestFiles,
            },);
            if (findings.length > 0) throw new Error(`${findings.length} unit tests read an unbuilt file:\n${findings.join('\n',)}`,);
            expect(findings,).toStrictEqual([],);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
        it({
          name: 'states a reason for every package that cannot build first',
          fn: async () => {
            for (const entry of PACKAGES_THAT_CANNOT_BUILD_FIRST) {
              expect(entry.reason,).not.toBe('',);
              /**
               The folder of the excused package.
               */
              const folderPath = join(root, entry.folder,);
              expect(existsSync(folderPath,),).toBe(true,);
            }
          },
        },),
      ],
    },),
    describe({
      name: testsWhoseTaskDoesNotBuildThem.name,
      children: [
        it({
          name: 'names the package, the test file and the line to add for a relative dist import',
          fn: async () => {
            expect(await withFixture({
              dependencies: [':sources', ':build_outputs',],
              exportsValue: '"./src/index.ts"',
              testText: "import { probe, } from '../dist/final/node/index.mjs';\n",
            }, async function check(fixture,) {
              return await testsWhoseTaskDoesNotBuildThem({
                checkout: fixture.checkout,
                root: fixture.root,
                testFiles: fixture.testFiles,
                exceptions: [],
              },);
            },),).toStrictEqual([
              'package/a/b:test.unit does not build package/a/b/dist/final/node/index.mjs read by '
                + 'package/a/b/src/probe.unit.test.ts; add ":build", to its execution_dependencies',
            ],);
          },
        },),
        it({
          name: 'names a bare package import whose export points into dist',
          fn: async () => {
            expect(await withFixture({
              dependencies: [':sources', ':build_outputs',],
              exportsValue: '{"default":"./dist/final/neutral/index.mjs"}',
              testText: "import { probe, } from '@scope/probe';\n",
            }, async function check(fixture,) {
              return await testsWhoseTaskDoesNotBuildThem({
                checkout: fixture.checkout,
                root: fixture.root,
                testFiles: fixture.testFiles,
                exceptions: [],
              },);
            },),).toStrictEqual([
              'package/a/b:test.unit does not build package/a/b/dist/final/neutral/index.mjs read by '
                + 'package/a/b/src/probe.unit.test.ts; add ":build", to its execution_dependencies',
            ],);
          },
        },),
        it({
          name: 'passes a task that runs the build before the test',
          fn: async () => {
            expect(await withFixture({
              dependencies: [':sources', ':build',],
              exportsValue: '"./src/index.ts"',
              testText: "import { probe, } from '../dist/final/node/index.mjs';\n",
            }, async function check(fixture,) {
              return await testsWhoseTaskDoesNotBuildThem({
                checkout: fixture.checkout,
                root: fixture.root,
                testFiles: fixture.testFiles,
                exceptions: [],
              },);
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a bare package import whose export points at source',
          fn: async () => {
            expect(await withFixture({
              dependencies: [':sources',],
              exportsValue: '"./src/index.ts"',
              testText: "import { probe, } from '@scope/probe';\n",
            }, async function check(fixture,) {
              return await testsWhoseTaskDoesNotBuildThem({
                checkout: fixture.checkout,
                root: fixture.root,
                testFiles: fixture.testFiles,
                exceptions: [],
              },);
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a package named in the exceptions list with a reason',
          fn: async () => {
            expect(await withFixture({
              dependencies: [':sources',],
              exportsValue: '"./src/index.ts"',
              testText: "import { probe, } from '../dist/final/node/index.mjs';\n",
            }, async function check(fixture,) {
              /**
               The exceptions list naming the fixture package.
               */
              const exceptions: readonly PackageThatCannotBuildFirst[] = [
                {
                  folder: 'package/a/b',
                  reason: 'its build needs a phone',
                },
              ];
              return await testsWhoseTaskDoesNotBuildThem({
                checkout: fixture.checkout,
                root: fixture.root,
                testFiles: fixture.testFiles,
                exceptions,
              },);
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
