/**
 How fast the `readme-images` command starts up to its refusal of an asciicast version 2 recording, against Node writing
 the same line and doing nothing.

 The command cannot render a picture without its asg container image, which this test must not start. The fixture is a
 disposable repository holding one version 2 cast under an accepted path, and no program on the child's search path, so
 the run ends before any container is asked. The command runs from its TypeScript source, as the package's bin starts it.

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
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../bin/readme-images.ts', import.meta.url,),);

/**
 Accepted repository path of the fixture cast.
 */
const CAST_PATH = 'package/demo/cli/asset/readme/demo.cast';

/**
 Small well-formed asciicast version 2 recording, which asg refuses.
 */
const VERSION_TWO_CAST = '{"version":2,"width":20,"height":4,"timestamp":0}\n[0,"o","hi"]\n';

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 5.19 to 5.67.
 */
const MOST_TIMES_EMPTY_NODE = 9;

await describe({
  name: 'how fast the readme-images command starts',
  concurrency: 1,
  children: [
    it({
      name: `starts up to its version 2 refusal within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-readme-images-command-', },);
        /**
         Repository marker the command walks up to from its working folder.
         */
        const repositoryRoot = join(folder.path, 'repository',);
        await mkdir(repositoryRoot,);
        await Promise.all([
          writeFile(join(repositoryRoot, 'pants.toml',), '# fixture repository\n', 'utf8',),
          mkdir(join(repositoryRoot, dirname(CAST_PATH,),), { recursive: true, },),
        ],);
        await writeFile(
          join(repositoryRoot, CAST_PATH,),
          VERSION_TWO_CAST,
          'utf8',
        );
        /**
         Folder holding no program, so no container command is reachable.
         */
        const noPrograms = join(folder.path, 'no-programs',);
        await mkdir(noPrograms,);
        /**
         Complete environment of the child.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: noPrograms,
        },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the readme-images command starting up to its version 2 refusal',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            CAST_PATH,
            'Fixture recording',
            '1',
          ],
          env,
          cwd: repositoryRoot,
          answerLines: 1,
          answerStream: 'stderr',
          acceptedStatuses: [1,],
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('is not asciicast version 3',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
