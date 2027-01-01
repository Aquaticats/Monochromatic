/**
 How fast the built `deps-cube` command starts and writes its report, against Node writing the same line and doing
 nothing.

 The command is started from an installed copy of the package's published files in a disposable folder, with its cache
 already holding what it would otherwise ask npm and GitHub for, and with its `fetch` refusing the network.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import {
  cp,
  mkdir,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Folder of this package.
 */
const PACKAGE_DIRECTORY = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Dependencies linked at the root of this checkout, where an install puts what the package's own folder does not hold.
 */
const ROOT_DEPENDENCIES = join(PACKAGE_DIRECTORY, '../../../node_modules',);

/**
 Cache entries the README run also reads, each with the place the command looks it up.
 */
const CACHE_FIXTURES = {
  registry: {
    from: 'cache-example-tiny-json-package.json',
    to: 'example-tiny-json/_pkg.json',
  },
  transitive: {
    from: 'cache-example-tiny-json-transitive.json',
    to: 'example-tiny-json/1.2.0.json',
  },
  repository: {
    from: 'cache-example-tiny-json-repo.json',
    to: 'invented-org/example-tiny-json/_repo.json',
  },
} as const;

/**
 Name of the one catalog entry, which the cache entries describe.
 */
const DEPENDENCY = 'example-tiny-json';

/**
 Version the catalog range resolves to among the cached versions.
 */
const VERSION = '1.2.0';

/**
 Catalog of the workspace the command is started in.
 */
const WORKSPACE_TEXT = `catalog:\n  '${DEPENDENCY}': '^${VERSION}'\n`;

/**
 Preloaded into the child so that asking the network fails the case instead of leaving this machine.
 */
const REFUSE_NETWORK = `data:text/javascript,${
  encodeURIComponent(
    'globalThis.fetch = async (url) => { throw new Error("this test asks no network, the command asked for " + url); };',
  )
}`;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-26 on a rented Google Cloud n2-standard-4 (4 vCPUs, 16 GiB, Node 26.15.1), five runs of fifteen turns
 each with deck.gl 10.0.0-rc.3: 49.05 to 51.10.
 Bundling the page is most of the command, and deck.gl 10 brings nearly twice the modules of deck.gl 9, which took
 22.52 to 24.19 in turns with it on the same machine.
 */
const MOST_TIMES_EMPTY_NODE = 77;

/**
 Puts the files the package publishes into a folder, with its dependencies reachable, as an install does.

 @param folder - disposable folder receiving the installed copy

 @returns folder of the installed package

 @example
 ```ts
 await installPublishedFiles('/a/disposable/folder');
 ```
 */
async function installPublishedFiles(folder: string,): Promise<string> {
  /**
   Manifest naming the published files.
   */
  const manifest = JSON.parse(await readFile(join(PACKAGE_DIRECTORY, 'package.json',), 'utf8',),) as {
    readonly files: readonly string[];
  };
  /**
   Installed package folder.
   */
  const installed = join(folder, 'installed', 'package',);
  await mkdir(installed, { recursive: true, },);
  await Promise.all([
    ...['package.json', ...manifest.files,].map(async function copyPublished(published,): Promise<void> {
      await cp(join(PACKAGE_DIRECTORY, published,), join(installed, published,), { recursive: true, },);
    },),
    symlink(join(PACKAGE_DIRECTORY, 'node_modules',), join(installed, 'node_modules',),),
    symlink(ROOT_DEPENDENCIES, join(installed, '..', 'node_modules',),),
  ],);
  return installed;
}

await describe({
  name: 'how fast the deps-cube command starts',
  concurrency: 1,
  children: [
    it({
      name: `writes its report of one catalog entry within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-deps-cube-command-', },);
        /**
         Installed copy of the package.
         */
        const installed = await installPublishedFiles(folder.path,);
        /**
         Folder the command is started in.
         */
        const workspace = join(folder.path, 'workspace',);
        /**
         Folder holding no program, so no `gh` is found.
         */
        const noPrograms = join(folder.path, 'no-programs',);
        await Promise.all([
          mkdir(workspace,),
          mkdir(noPrograms,),
        ],);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: noPrograms,
        },);
        await writeFile(join(workspace, 'pnpm-workspace.yaml',), WORKSPACE_TEXT, 'utf8',);
        await Promise.all(Object.values(CACHE_FIXTURES,)
          .map(async function fillCache({ from, to, },): Promise<void> {
            /**
             Cache entry under the child's own cache folder.
             */
            const entry = join(env.XDG_CACHE_HOME ?? folder.path, 'monochromatic', 'deps-cube', to,);
            await mkdir(dirname(entry,), { recursive: true, },);
            await cp(join(PACKAGE_DIRECTORY, 'asset/readme/files', from,), entry,);
          },),);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the deps-cube command writing its report',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: join(installed, 'dist/final/node/cli.mjs',),
          nodeFlags: ['--import', REFUSE_NETWORK,],
          env,
          cwd: workspace,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('Saved to ',);
            expect(run.outputText,).toContain('deps-cube-',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
