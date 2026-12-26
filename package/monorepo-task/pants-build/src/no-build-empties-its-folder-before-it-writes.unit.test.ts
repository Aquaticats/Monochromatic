/**
 Guards that no step of a committed build deletes its output before it writes it again, so what the last build left
 stays readable until the new file is there
 (`doc/troubleshooting/pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md`).

 A build of several steps collects its output beside the folder and moves it in
 (`buildBesideAndMoveIn` of `@monochromatic-dev/config-rolldown`); one Rolldown build takes the shared configuration.
 A script of a package that deletes files by itself is not seen here.

 @module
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
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { stepsThatDeleteFirst, } from './build-steps-that-delete-before-they-write-fixture.ts';
import {
  targetsOfBuildFiles,
  targetsOfCheckout,
} from './pants-build-file-targets-fixture.ts';
import { writtenBy, } from './what-a-step-writes-fixture.ts';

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
 One step in the committed layout.

 @param name - target's name

 @param runnable - program it runs

 @param args - its arguments

 @returns the declaration
 */
function step({
  name,
  runnable,
  args,
}: {
  readonly name: string;
  readonly runnable: string;
  readonly args: readonly string[];
},): string {
  return [
    'adhoc_tool(',
    `    name="${name}",`,
    `    runnable="${runnable}",`,
    `    args=[${args.map(function quoted(argument,) {
      return `"${argument}"`;
    },)
      .join(', ',)}],`,
    '    environment="workspace",',
    ')',
    '',
  ].join('\n',);
}

/**
 Findings in a fixture checkout of one package.

 @param buildFile - its `BUILD` file

 @param configs - its Rolldown configurations by file name

 @returns the steps that delete first
 */
async function findingsIn({
  buildFile,
  configs,
}: {
  readonly buildFile: string;
  readonly configs: Readonly<Record<string, string>>;
},): Promise<readonly string[]> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'deletes-first-',),);
  /**
   The package's folder.
   */
  const folder = join(directory.path, 'package', 'a', 'b',);
  await mkdir(folder, { recursive: true, },);
  await Promise.all([
    writeFile(join(folder, 'BUILD',), buildFile,),
    ...Object.entries(configs,)
      .map(async function writeConfig([name, text,],) {
        await writeFile(join(folder, name,), text,);
      },),
  ],);
  /**
   What the guard reads in it.
   */
  const found = await stepsThatDeleteFirst({
    targets: await targetsOfBuildFiles({
      root: directory.path,
      buildFiles: ['package/a/b/BUILD',],
    },),
    root: directory.path,
  },);
  return found.map(function sentence(one,) {
    return `${one.step} ${one.how}`;
  },)
    .toSorted();
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'the committed BUILD files',
      children: [
        it({
          name: 'no step of a build deletes its output before it writes it',
          fn: async () => {
            /**
             The repository.
             */
            const root = findMonorepoRoot(import.meta.dirname,);
            /**
             Steps that delete first.
             */
            const found = await stepsThatDeleteFirst({ targets: await targetsOfCheckout(root,), root, },);
            expect(found.map(function sentence(one,) {
              return `build step ${one.step} ${one.how}`;
            },)
              .toSorted(),).toStrictEqual([],);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
      ],
    },),
    describe({
      name: stepsThatDeleteFirst.name,
      children: [
        it({
          name: 'names a removal, a cleanup script and a configuration that empties its folder',
          fn: async () => {
            expect(await findingsIn({
              buildFile: [
                step({ name: '_build_step_0', runnable: '//:rm', args: ['-rf', 'dist',], },),
                step({ name: '_build_step_1', runnable: '//:node', args: ["for (const path of ['dist']) rmSync(path)",], },),
                step({ name: 'build.js.preload', runnable: '//:rolldown', args: ['--config', 'own.config.ts',], },),
              ].join('\n',),
              configs: { 'own.config.ts': 'export default { output: { cleanDir: true, }, };', },
            },),).toStrictEqual([
              'package/a/b:_build_step_0 runs rm -rf dist',
              'package/a/b:_build_step_1 removes the folders its script lists',
              'package/a/b:build.js.preload builds with own.config.ts, which sets cleanDir: true and so empties its folder first',
            ],);
          },
        },),
        it({
          name: 'reads where a configuration writes inside the folder a whole build collects in',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'writes-where-',),);
            /**
             The package's folder.
             */
            const folder = join(directory.path, 'package', 'a', 'b',);
            await mkdir(folder, { recursive: true, },);
            await Promise.all([
              writeFile(
                join(folder, 'BUILD',),
                step({ name: 'build.js.main', runnable: '//:rolldown', args: ['--config', 'main.config.ts',], },),
              ),
              writeFile(
                join(folder, 'main.config.ts',),
                // As the formatter lays the call out, after the import that names the same folder.
                "import { ELECTRON_BUILD_FOLDER, } from 'x';\nexport default { output: { dir: join(\n  ELECTRON_BUILD_FOLDER,\n  'app',\n), }, };",
              ),
            ],);
            /**
             What the guards read in it.
             */
            const targets = await targetsOfBuildFiles({
              root: directory.path,
              buildFiles: ['package/a/b/BUILD',],
            },);
            /**
             The build step of the fixture.
             */
            const target = targets.get('package/a/b:build.js.main',);
            if (target === undefined) throw new Error('the fixture holds no build.js.main',);
            expect(await writtenBy({
              target,
              targets,
              root: directory.path,
            },),).toStrictEqual(['package/a/b/dist/app/**',],);
          },
        },),
        it({
          name: 'reads every folder a configuration names, one for each output directory',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'writes-every-folder-',),);
            /**
             The package's folder.
             */
            const folder = join(directory.path, 'package', 'a', 'b',);
            await mkdir(folder, { recursive: true, },);
            await Promise.all([
              writeFile(
                join(folder, 'BUILD',),
                step({ name: 'build.js.node', runnable: '//:rolldown', args: ['--config', 'rolldown.node.config.ts',], },),
              ),
              writeFile(
                join(folder, 'rolldown.node.config.ts',),
                'export default [\n  nodeConfig({ outputDir: \'dist/final/node\', },),\n  nodeConfig({ outputDir: \'bundle/node\', },),\n];\n',
              ),
            ],);
            /**
             What the guards read in it.
             */
            const targets = await targetsOfBuildFiles({
              root: directory.path,
              buildFiles: ['package/a/b/BUILD',],
            },);
            /**
             The build step of the fixture.
             */
            const target = targets.get('package/a/b:build.js.node',);
            if (target === undefined) throw new Error('the fixture holds no build.js.node',);
            expect(await writtenBy({
              target,
              targets,
              root: directory.path,
            },),).toStrictEqual([
              'package/a/b/dist/final/node/**',
              'package/a/b/bundle/node/**',
            ],);
          },
        },),
        it({
          name: 'leaves alone a task a person runs to clean, and a shared configuration that renames into place',
          fn: async () => {
            expect(await findingsIn({
              buildFile: [
                step({ name: 'build.clean', runnable: '//:rm', args: ['-rf', 'dist',], },),
                step({ name: 'build.js.node', runnable: '//:rolldown', args: ['--config', 'shared.config.ts',], },),
              ].join('\n',),
              configs: {
                'shared.config.ts': "import { nodeConfig, } from '@monochromatic-dev/config-rolldown/.node.ts';\n"
                  + 'export default nodeConfig({ outputOverrides: { cleanDir: true, }, },);',
              },
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
