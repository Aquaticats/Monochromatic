/**
 How fast the built `unused-export` command starts and reports one workspace's unreferenced export, against Node
 writing the same line and doing nothing.

 The fixture is a disposable workspace of one package with one exported constant, so no real package is analyzed and no
 network is asked.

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
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/cli.mjs', import.meta.url,),);

/**
 Export name the fixture's single finding reports.
 */
const UNREFERENCED_NAME = 'unreferencedExport';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 2.98 to 3.35.
 */
const MOST_TIMES_EMPTY_NODE = 5.5;

await describe({
  name: 'how fast the unused-export command starts',
  concurrency: 1,
  children: [
    it({
      name: `reports one workspace's unreferenced export within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-unused-export-command-', },);
        /**
         Workspace root the command analyzes.
         */
        const workspace = join(folder.path, 'workspace',);
        /**
         Folder of the fixture workspace's one package.
         */
        const packageFolder = join(workspace, 'package', 'a',);
        /**
         Source folder of the fixture package.
         */
        const sourceFolder = join(packageFolder, 'src',);
        await mkdir(sourceFolder, { recursive: true, },);
        await Promise.all([
          writeFile(
            join(workspace, 'pnpm-workspace.yaml',),
            'packages:\n  - \'package/*\'\n',
            'utf8',
          ),
          writeFile(
            join(packageFolder, 'package.json',),
            '{"name":"@fixture/a","version":"0.0.1"}\n',
            'utf8',
          ),
          writeFile(
            join(sourceFolder, 'index.ts',),
            `export const ${UNREFERENCED_NAME} = 1;\n`,
            'utf8',
          ),
        ],);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the unused-export command analyzing a one-package workspace',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          env,
          cwd: workspace,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('package/a/src/index.ts:',);
            expect(run.outputText,).toContain(UNREFERENCED_NAME,);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
