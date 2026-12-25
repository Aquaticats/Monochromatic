/**
 Guards that no committed task names a `files` list holding what one of its own build steps writes, and that leaving
 such a folder out of a list never lets a task be answered from the cache of another build.

 Pants lists a `files` target while it resolves a task's `execution_dependencies` and reads the listed files while the
 other dependencies run, so a build among them that deletes and writes a listed file ends the task before it starts
 (`doc/troubleshooting/pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md`).
 */

import { execFile, } from 'node:child_process';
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
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { listedWhileWritten, } from './lists-named-beside-the-step-that-writes-them-fixture.ts';
import {
  leftOutWithoutARebuild,
  neitherListedNorRebuilt,
} from './lists-that-leave-a-built-folder-out-fixture.ts';
import { targetsOfCheckout, } from './pants-build-file-targets-fixture.ts';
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
 `execFile` with a promise result, typed through Node's own adapter contract, because the generic `promisify(execFile)`
 trips `strict-void-return` (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program and waits for it.
 */
const execFileAsync = promisifyExecFile(execFile,);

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

 @returns the declaration
 */
function cachedTest({
  dependencies,
  reads,
}: {
  readonly dependencies: readonly string[];
  readonly reads: string;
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
      'cache_scope="success"',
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
  await execFileAsync('git', ['init', '--quiet',], { cwd: root, },);
  await execFileAsync('git', ['add', 'package',], { cwd: root, },);
  return await read(root,);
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
 This repository's targets, read once for the cases that ask about them.
 */
const committed = await read(
  findMonorepoRoot(process.cwd(),),
);

await describe({
  name: '',
  children: [
    describe({
      name: 'the committed BUILD files',
      children: [
        it({
          name: 'no task lists what one of its build steps writes',
          fn: async () => {
            expectNone({
              findings: listedWhileWritten(committed,).map(function sentence(found,) {
                return `task ${found.task} names the list ${found.list}, which holds ${found.written}, while the build step `
                  .concat(`${found.step} writes it in the same task (${found.within})`,);
              },),
              said: 'places where Pants can read a listed file while a build step rewrites it',
            },);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
        it({
          name: 'a list leaves a built folder out only where the task rebuilds it in every run',
          fn: async () => {
            expectNone({
              findings: leftOutWithoutARebuild(committed,),
              said: 'places where a cached answer can come from another build',
            },);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
        it({
          name: 'a cached task lists or rebuilds each built folder of its package',
          fn: async () => {
            expectNone({
              findings: neitherListedNorRebuilt(committed,),
              said: 'tasks whose key holds nothing of a built folder of their package',
            },);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
      ],
    },),
    describe({
      name: listedWhileWritten.name,
      children: [
        it({
          name: 'names the task, the build step and the list reached through a dependency of a dependency',
          fn: async () => {
            /**
             The build is two steps away from the task that lists its folder.
             */
            const checkout = await readFixture([
              nodeBuild({},),
              orderingStep({ name: '_step_0', dependencies: [':build.js.node',], },),
              orderingStep({ name: '_step_1', dependencies: [':_step_0', ':build_outputs',], },),
            ],);
            expect(listedWhileWritten(checkout,),).toStrictEqual([{
              task: 'package/a/b:_step_1',
              step: 'package/a/b:build.js.node',
              list: 'package/a/b:build_outputs',
              written: 'package/a/b/dist/final/node/**',
              within: 'package/a/b:_step_1',
            },],);
          },
        },),
        it({
          name: 'names a list whose build step another step of the same task runs',
          fn: async () => {
            /**
             The listing step builds nothing; the step above it runs the build beside it.
             */
            const checkout = await readFixture([
              nodeBuild({},),
              orderingStep({ name: '_step_0', dependencies: [':build_outputs',], },),
              orderingStep({ name: '_step_1', dependencies: [':_step_0', ':build.js.node',], },),
            ],);
            expect(listedWhileWritten(checkout,),).toStrictEqual([{
              task: 'package/a/b:_step_0',
              step: 'package/a/b:build.js.node',
              list: 'package/a/b:build_outputs',
              written: 'package/a/b/dist/final/node/**',
              within: 'package/a/b:_step_1',
            },],);
          },
        },),
        it({
          name: 'passes a list that leaves the written folder out',
          fn: async () => {
            /**
             The same chain, listing everything but what the build writes.
             */
            const checkout = await readFixture([
              nodeBuild({},),
              orderingStep({ name: '_step_1', dependencies: [':build.js.node', ':build_outputs_without_node',], },),
            ],);
            expect(listedWhileWritten(checkout,),).toStrictEqual([],);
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
      name: neitherListedNorRebuilt.name,
      children: [
        it({
          name: 'names a cached task that holds nothing of a built folder',
          fn: async () => {
            /**
             A test that neither lists nor builds its package's output.
             */
            const checkout = await readFixture([
              nodeBuild({},),
              cachedTest({ dependencies: [':sources',], reads: 'src/**', },),
            ],);
            expect(neitherListedNorRebuilt(checkout,),).toStrictEqual([
              'package/a/b:test.unit neither lists nor rebuilds package/a/b/dist/final/node/**',
            ],);
          },
        },),
      ],
    },),
  ],
},);
