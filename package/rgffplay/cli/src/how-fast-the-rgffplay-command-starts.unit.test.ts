/**
 How fast the published `rgffplay` command starts and hands one matched song to its player, against Node writing the
 same line and doing nothing.

 The fixture holds one invented song in a throwaway music folder and stand-ins for `rg` and `ffplay` first on the
 child's search path, so nothing is played, no audio device is reached and no real music folder is searched. The
 command's logger is set to the drop destination, so the one line the stand-in player prints is the answer.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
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
 Published command a user starts.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.published.mjs', import.meta.url,),);

/**
 Query word whose first letter the expected glob folds to either case.
 */
const QUERY_WORD = 'sweet';

/**
 Glob the two query words `sweet` and `devil` must build.
 */
const EXPECTED_GLOB = '*[Ss]weet*[Dd]evil*';

/**
 Name of the one invented song the stand-in `rg` reports.
 */
const SONG_FILE_NAME = 'Sweet Devil.mp3';

/**
 Stand-in `rg` that checks the arguments and reports the fixture song as a null-terminated path.
 */
const STAND_IN_RG = `const args = process.argv.slice(2);
if (args[0] !== '--files' || args[1] !== '-g' || args[2] !== ${JSON.stringify(EXPECTED_GLOB,)}
  || args[4] !== '--null') {
  process.stderr.write('unexpected rg arguments\\n');
  process.exit(2);
}
process.stdout.write(args[3] + '/' + ${JSON.stringify(SONG_FILE_NAME,)} + '\\0');
`;

/**
 Stand-in `ffplay` that prints the arguments it receives and plays nothing.
 */
const STAND_IN_FFPLAY = `process.stdout.write(process.argv.slice(2).join(' ') + '\\n');
`;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 1.82 to 1.95.
 */
const MOST_TIMES_EMPTY_NODE = 3;

await describe({
  name: 'how fast the rgffplay command starts',
  concurrency: 1,
  children: [
    it({
      name: `hands one matched song to its player within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-rgffplay-command-', },);
        /**
         Throwaway music folder holding the one invented song.
         */
        const music = join(folder.path, 'Music',);
        await mkdir(music, { recursive: true, },);
        await writeFile(
          join(music, SONG_FILE_NAME,),
          '',
          'utf8',
        );
        /**
         Folder holding the stand-in programs, first on the child's search path.
         */
        const programs = join(folder.path, 'programs',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: {
            rg: STAND_IN_RG,
            ffplay: STAND_IN_FFPLAY,
          },
        },);
        /**
         Complete environment of the child.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({
            folder: folder.path,
            programPath: `${programs}:/usr/bin:/bin`,
          },),
          XDG_MUSIC_DIR: music,
          MONOCHROMATIC_LOG_CONSOLE: 'off',
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the rgffplay command handing one matched song to its player',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [
            QUERY_WORD,
            'devil',
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('-loop 0 -nodisp',);
            expect(run.outputText,).toContain(SONG_FILE_NAME,);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
