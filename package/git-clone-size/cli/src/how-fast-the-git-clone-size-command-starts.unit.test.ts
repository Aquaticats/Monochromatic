/**
 How fast the published `git-clone-size` command starts and measures a tiny local repository, against Node writing the
 same lines and doing nothing.

 The fixture is a disposable Git repository with one commit, read by the standing Git, so no network is asked and no
 real repository is touched.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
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
import spawn from 'nano-spawn';

/**
 Published command a user starts.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.published.mjs', import.meta.url,),);

/**
 Lines a local measurement writes: the prior snapshot and the exact one.
 */
const ANSWER_LINES = 2;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 5.81 to 6.33.
 */
const MOST_TIMES_EMPTY_NODE = 9.5;

await describe({
  name: 'how fast the git-clone-size command starts',
  concurrency: 1,
  children: [
    it({
      name: `measures a tiny local repository within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-git-clone-size-command-', },);
        /**
         Disposable repository measured by the command.
         */
        const repository = join(folder.path, 'repository',);
        await mkdir(repository,);
        await spawn(
          standingGitProgram,
          ['init', '--quiet', '--initial-branch=main', repository,],
          { env: fixtureGitEnvironment(), },
        );
        await writeFile(join(repository, 'file.txt',), 'hello\n', 'utf8',);
        await spawn(
          standingGitProgram,
          ['-C', repository, 'add', 'file.txt',],
          { env: fixtureGitEnvironment(), },
        );
        await spawn(
          standingGitProgram,
          [
            '-C',
            repository,
            '-c',
            'user.name=fixture',
            '-c',
            'user.email=fixture@example.invalid',
            'commit',
            '--quiet',
            '--message=first',
            'file.txt',
          ],
          { env: fixtureGitEnvironment(), },
        );
        /**
         Complete environment of the child.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({ folder: folder.path, },),
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the git-clone-size command measuring a local repository',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [repository, '--color=never',],
          env,
          cwd: folder.path,
          answerLines: ANSWER_LINES,
          checkAnswer: function checkAnswer(run) {
            /**
             Lines the local measurement wrote.
             */
            const lines = run.outputText
              .trimEnd()
              .split('\n',);
            expect(lines,).toHaveLength(ANSWER_LINES,);
            /**
             Last snapshot of the stream, which ends the measurement.
             */
            const last = JSON.parse(lines.at(-1) ?? '{}',) as {
              readonly done?: boolean;
              readonly full?: { readonly confidence?: string; };
            };
            expect(last.done,).toBe(true,);
            expect(last.full?.confidence,).toBe('very high',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
