/**
 How fast the built `mutation-test` command starts and lists a tiny package's mutants in a dry run, against Node
 writing the same lines and doing nothing.

 The fixture is one package with one source file and its unit test, so no container is started and no network is asked.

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
 Fixture source file, whose arithmetic operator gives the dry run mutants to list.
 */
const FIXTURE_SOURCE = 'export function add(a: number, b: number): number { return a + b; }\n';

/**
 Fixture unit test selected for the fixture source file.
 */
const FIXTURE_TEST = 'import { add } from \'./a.ts\';\nconsole.log(add(1, 2));\n';

/**
 Lines a dry run writes for the fixture's one source file: the file's group line and the ignored-by-suppression count.
 */
const ANSWER_LINES = 2;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 4.12 to 4.50.
 */
const MOST_TIMES_EMPTY_NODE = 7;

await describe({
  name: 'how fast the mutation-test command starts',
  concurrency: 1,
  children: [
    it({
      name: `lists a tiny package's mutants within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-mutation-test-command-', },);
        /**
         Folder of the fixture package inside the workspace.
         */
        const packageFolder = join(folder.path, 'package', 'p',);
        /**
         Source folder of the fixture package.
         */
        const sourceFolder = join(packageFolder, 'src',);
        await mkdir(sourceFolder, { recursive: true, },);
        await Promise.all([
          writeFile(
            join(packageFolder, 'package.json',),
            '{"name":"p","type":"module"}\n',
            'utf8',
          ),
          writeFile(join(sourceFolder, 'a.ts',), FIXTURE_SOURCE, 'utf8',),
          writeFile(join(sourceFolder, 'a.unit.test.ts',), FIXTURE_TEST, 'utf8',),
        ],);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the mutation-test command listing a tiny package\'s mutants',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            '--package',
            'package/p',
            '--dry-run',
          ],
          env,
          cwd: folder.path,
          answerLines: ANSWER_LINES,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('src/a.ts:',);
            expect(run.outputText,).toContain('src/a.unit.test.ts',);
            expect(run.outputText,).toContain('Ignored by suppression:',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
