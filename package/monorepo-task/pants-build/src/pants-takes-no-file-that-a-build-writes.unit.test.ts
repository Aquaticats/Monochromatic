/**
 Guards that Pants is handed no file a build step writes, and that a cached answer never stands for a built or generated
 file the task did not make first.

 Pants reads a task's `files` lists while build steps run, so a build that replaces or removes a listed file ends the
 command (`doc/troubleshooting/pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md`). The decision is
 `doc/decision/pants-takes-no-file-that-a-build-writes.md`.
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

import { cachedTasksThatReadABuildTheyDoNotRun, } from './cached-tasks-that-read-a-build-they-do-not-run-fixture.ts';
import {
  foldersHiddenFromPants,
  listsHoldingWhatAStepWrites,
} from './lists-that-hold-what-a-step-writes-fixture.ts';
import { leftOutWithoutARebuild, } from './lists-that-leave-a-built-folder-out-fixture.ts';
import {
  targetsOfBuildFiles,
  targetsOfCheckout,
} from './pants-build-file-targets-fixture.ts';
import {
  checkoutOf,
  type Checkout,
} from './what-each-pants-target-writes-and-runs-fixture.ts';

//region Fixtures

/**
 Longest one reading of every committed `BUILD` file may take.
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
  return await checkoutOf({ targets: await targetsOfCheckout(root,), root, },);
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
 Lines of a step that runs in the checkout.
 */
const IN_CHECKOUT = ['environment="workspace"',] as const;

/**
 A step that builds the node output with Rolldown.

 @param cacheScope - its `cache_scope`

 @param reads - its `workspace_invalidation_sources`

 @returns the declaration
 */
function nodeBuild({
  cacheScope = 'session',
  reads = 'src/**',
}: {
  readonly cacheScope?: string;
  readonly reads?: string;
},): string {
  return step({
    name: 'build.js.node',
    extra: [
      'runnable="//:rolldown"',
      'args=["--config", "rolldown.node.config.ts"]',
      'execution_dependencies=[":sources"]',
      ...IN_CHECKOUT,
      `cache_scope="${cacheScope}"`,
      `workspace_invalidation_sources=["${reads}"]`,
    ],
  },);
}

/**
 A step that only orders others.

 @param name - its name

 @param dependencies - its `execution_dependencies`

 @returns the declaration
 */
function orderingStep({
  name,
  dependencies,
}: {
  readonly name: string;
  readonly dependencies: readonly string[];
},): string {
  return step({
    name,
    extra: [
      'runnable="//:node"',
      'args=["-e", ""]',
      `execution_dependencies=[${dependencies.map(function quoted(address,) {
        return `"${address}"`;
      },)
        .join(', ',)}]`,
      ...IN_CHECKOUT,
      'cache_scope="session"',
    ],
  },);
}

/**
 A unit test step answered from a cache shared between checkouts.

 @param dependencies - its `execution_dependencies`

 @param reads - its `workspace_invalidation_sources`

 @param cacheScope - its `cache_scope`

 @returns the declaration
 */
function cachedTest({
  dependencies,
  reads,
  cacheScope = 'success',
}: {
  readonly dependencies: readonly string[];
  readonly reads: string;
  readonly cacheScope?: string;
},): string {
  return step({
    name: 'test.unit',
    extra: [
      'runnable="//:node"',
      'args=["--test"]',
      `execution_dependencies=[${dependencies.map(function quoted(address,) {
        return `"${address}"`;
      },)
        .join(', ',)}]`,
      ...IN_CHECKOUT,
      `cache_scope="${cacheScope}"`,
      `workspace_invalidation_sources=["${reads}"]`,
    ],
  },);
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
 Read a throwaway checkout holding one package.

 @param targets - declarations of the package's `BUILD` file after its lists

 @returns the checkout as read
 */
async function readFixture(targets: readonly string[],): Promise<Checkout> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'pants-lists-',),);
  /**
   Fixture checkout's folder.
   */
  const root = directory.path;
  /**
   The package's folder.
   */
  const folder = join(root, 'package/a/b',);
  await mkdir(folder, { recursive: true, },);
  await Promise.all([
    writeFile(join(folder, 'BUILD',), [PACKAGE_LISTS, ...targets,].join('\n',),),
    writeFile(join(folder, 'rolldown.node.config.ts',), 'export { default, } from \'@scope/config-rolldown/.node.ts\';\n',),
  ],);
  // The fixture is no repository, and it knows the one file it wrote.
  return await checkoutOf({
    targets: await targetsOfBuildFiles({
      root,
      buildFiles: ['package/a/b/BUILD',],
    },),
    root,
  },);
}

/**
 Ask about a throwaway package whose unit test imports the package's own build.

 @param dependencies - `execution_dependencies` of its unit test task

 @param cacheScope - `cache_scope` of that task

 @returns what the check says
 */
async function cachedReaders({
  dependencies,
  cacheScope,
}: {
  readonly dependencies: readonly string[];
  readonly cacheScope: string;
},): Promise<readonly string[]> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'pants-cached-',),);
  /**
   Fixture checkout's folder.
   */
  const root = directory.path;
  /**
   The package's folder.
   */
  const folder = join(root, 'package/a/b',);
  await mkdir(join(folder, 'src',), { recursive: true, },);
  await Promise.all([
    writeFile(join(folder, 'BUILD',), [
      PACKAGE_LISTS,
      nodeBuild({},),
      cachedTest({ dependencies, reads: 'src/**', cacheScope, },),
    ].join('\n',),),
    writeFile(join(folder, 'rolldown.node.config.ts',), 'export { default, } from \'@scope/config-rolldown/.node.ts\';\n',),
    writeFile(join(folder, 'src/a.unit.test.ts',), 'import { a, } from \'../dist/final/node/index.mjs\';\na();\n',),
  ],);
  return await cachedTasksThatReadABuildTheyDoNotRun({
    checkout: await checkoutOf({
      targets: await targetsOfBuildFiles({ root, buildFiles: ['package/a/b/BUILD',], },),
      root,
    },),
    root,
    sourceFiles: ['package/a/b/src/a.unit.test.ts',],
  },);
}

/**
 Throw with every sentence, or pass.

 @param findings - one sentence for each fault

 @param said - what the faults are
 */
function expectNone({
  findings,
  said,
}: {
  readonly findings: readonly string[];
  readonly said: string;
},): void {
  if (findings.length > 0) throw new Error(`${findings.length} ${said}:\n${findings.join('\n',)}`,);
  expect(findings,).toStrictEqual([],);
}

//endregion Fixtures

/**
 This repository's folder, whose targets are read once for the cases that ask about them.
 */
const committedRoot = findMonorepoRoot(process.cwd(),);

/**
 Its targets with what each writes and runs.
 */
const committed = await read(committedRoot,);

await describe({
  name: '',
  children: [
    describe({
      name: 'the committed BUILD files',
      children: [
        it({
          name: 'no list a task names holds a file a build step writes',
          fn: async () => {
            expectNone({
              findings: listsHoldingWhatAStepWrites({
                checkout: committed,
                hidden: await foldersHiddenFromPants(committedRoot,),
              },),
              said: 'places where Pants reads a file that a build step rewrites',
            },);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
        it({
          name: 'a cached task makes the generated files its lists leave out',
          fn: async () => {
            expectNone({
              findings: leftOutWithoutARebuild(committed,),
              said: 'places where a cached answer can come from another build',
            },);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
        it({
          name: 'a cached task builds the built files its package imports',
          fn: async () => {
            expectNone({
              findings: await cachedTasksThatReadABuildTheyDoNotRun({
                checkout: committed,
                root: committedRoot,
                sourceFiles: [...new Set(await listFilesWithGit({
                  repositoryRoot: committedRoot,
                  filesAskedFor: 'tracked',
                  pathspecs: [':(glob)package/*/*/**/*.ts', ':(glob)package/*/*/**/*.tsx', ':(glob)package/*/*/**/*.mts',],
                },),),],
              },),
              said: 'tasks whose cached answer can hold for another build',
            },);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
      ],
    },),
    describe({
      name: listsHoldingWhatAStepWrites.name,
      children: [
        it({
          name: 'names the list, the written folder and the step while Pants can see the folder',
          fn: async () => {
            /**
             A task that lists a built folder.
             */
            const checkout = await readFixture([
              nodeBuild({},),
              orderingStep({ name: '_step_1', dependencies: [':build_outputs',], },),
            ],);
            expect(listsHoldingWhatAStepWrites({ checkout, hidden: new Set(), },),).toStrictEqual([
              'the list package/a/b:build_outputs holds package/a/b/dist/final/node/**, which package/a/b:build.js.node writes',
            ],);
          },
        },),
        it({
          name: 'passes the same list once the folder is hidden from Pants',
          fn: async () => {
            /**
             The same task.
             */
            const checkout = await readFixture([
              nodeBuild({},),
              orderingStep({ name: '_step_1', dependencies: [':build_outputs',], },),
            ],);
            expect(listsHoldingWhatAStepWrites({ checkout, hidden: new Set(['dist',],), },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a list no task names',
          fn: async () => {
            /**
             The build beside a list that only records.
             */
            const checkout = await readFixture([nodeBuild({},),],);
            expect(listsHoldingWhatAStepWrites({ checkout, hidden: new Set(), },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: foldersHiddenFromPants.name,
      children: [
        it({
          name: 'reads the plain folder names and leaves wildcards, paths and exceptions out',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'pants-hidden-',),);
            await writeFile(
              join(directory.path, 'pants.toml',),
              '[GLOBAL]\npants_ignore = [".*/", "!.claude-plugin/", "dist", "package-paused/", "package/a/b/build", "**/uses/", ".*.building-*"]\n',
            );
            expect([...await foldersHiddenFromPants(directory.path,),],).toStrictEqual(['dist', 'package-paused',],);
          },
        },),
        it({
          name: 'finds nothing in a checkout without the setting',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'pants-hidden-',),);
            expect([...await foldersHiddenFromPants(directory.path,),],).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: leftOutWithoutARebuild.name,
      children: [
        it({
          name: 'passes a folder rebuilt in every run whose reads the task declares',
          fn: async () => {
            /**
             A test that builds what its list leaves out.
             */
            const checkout = await readFixture([
              nodeBuild({},),
              cachedTest({ dependencies: [':sources', ':build.js.node', ':build_outputs_without_node',], reads: 'src/**', },),
            ],);
            expect(leftOutWithoutARebuild(checkout,),).toStrictEqual([],);
          },
        },),
        it({
          name: 'names a task that leaves a folder out and does not rebuild it',
          fn: async () => {
            /**
             A test that leaves the folder out and builds nothing.
             */
            const checkout = await readFixture([
              nodeBuild({},),
              cachedTest({ dependencies: [':sources', ':build_outputs_without_node',], reads: 'src/**', },),
            ],);
            expect(leftOutWithoutARebuild(checkout,),).toStrictEqual([
              'package/a/b:test.unit lists package/a/b:build_outputs_without_node, which leaves '
                + 'package/a/b/dist/final/node/** out, and runs no step that writes it',
            ],);
          },
        },),
        it({
          name: 'names a rebuild that a cache can answer without writing',
          fn: async () => {
            /**
             A build whose success is replayed across checkouts.
             */
            const checkout = await readFixture([
              nodeBuild({ cacheScope: 'success', },),
              cachedTest({ dependencies: [':sources', ':build.js.node', ':build_outputs_without_node',], reads: 'src/**', },),
            ],);
            expect(leftOutWithoutARebuild(checkout,),).toStrictEqual([
              'package/a/b:test.unit lists package/a/b:build_outputs_without_node, which leaves '
                + 'package/a/b/dist/final/node/** out, and package/a/b:build.js.node can be answered from the cache without '
                + 'writing it',
            ],);
          },
        },),
        it({
          name: 'names what the rebuild reads that the task does not declare',
          fn: async () => {
            /**
             A build that reads another package's file, which the test's key does not hold.
             */
            const checkout = await readFixture([
              nodeBuild({ reads: '../c/shared.ts', },),
              cachedTest({ dependencies: [':sources', ':build.js.node', ':build_outputs_without_node',], reads: 'src/**', },),
            ],);
            expect(leftOutWithoutARebuild(checkout,),).toStrictEqual([
              'package/a/b:test.unit lists package/a/b:build_outputs_without_node, which leaves '
                + 'package/a/b/dist/final/node/** out, and does not declare what package/a/b:build.js.node reads: '
                + 'package/a/c/shared.ts',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: cachedTasksThatReadABuildTheyDoNotRun.name,
      children: [
        it({
          name: 'names a cached task whose package imports its own build, and what to do',
          fn: async () => {
            expect(await cachedReaders({ dependencies: [':sources',], cacheScope: 'success', },),).toStrictEqual([
              'package/a/b:test.unit is answered from the cache, package/a/b/src/a.unit.test.ts imports '
                + 'package/a/b/dist/final/node/index.d.mts, and no step of the task builds it; give it cache_scope="session", or '
                + 'run that build in the task',
            ],);
          },
        },),
        it({
          name: 'passes a cached task that builds it first',
          fn: async () => {
            expect(await cachedReaders({ dependencies: [':sources', ':build.js.node',], cacheScope: 'success', },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a task answered anew in every run',
          fn: async () => {
            expect(await cachedReaders({ dependencies: [':sources',], cacheScope: 'session', },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
