/**
 How fast the built `repository-move-scan` command starts and lists a tiny repository's uncommitted work, against Node
 writing the same line and doing nothing.

 The fixture is a disposable Git repository with one clean commit, read by the standing Git, so no network is asked and
 no real repository is touched.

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
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package's manifest names for the scan.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/list-uncommitted-work.mjs', import.meta.url,),);

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 1.98 to 2.18.
 */
const MOST_TIMES_EMPTY_NODE = 3.5;

/**
 Runs one Git command and waits for it to end.

 @param args - Git arguments

 @example
 ```ts
 await runFixtureGit(['init', main]);
 ```
 */
async function runFixtureGit(args: readonly string[],): Promise<void> {
  const child = spawn(standingGitProgram, [...args,], { env: fixtureGitEnvironment(), stdio: 'ignore', },);
  await once(child, 'close',);
}

await describe({
  name: 'how fast the repository-move-scan command starts',
  concurrency: 1,
  children: [
    it({
      name: `lists a tiny repository's worktrees within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-repository-move-scan-command-', },);
        /**
         Main checkout of the disposable repository.
         */
        const main = join(folder.path, 'main-checkout',);
        await mkdir(main,);
        await runFixtureGit(['init', '--quiet', '--initial-branch=main', main,],);
        await writeFile(join(main, 'kept.txt',), 'first\n', 'utf8',);
        await runFixtureGit(['-C', main, 'add', 'kept.txt',],);
        await runFixtureGit([
          '-C',
          main,
          '-c',
          'user.name=fixture',
          '-c',
          'user.email=fixture@example.invalid',
          'commit',
          '--quiet',
          '--message=first',
          'kept.txt',
        ],);
        /**
         Table the scan writes.
         */
        const table = join(folder.path, 'table.tsv',);
        /**
         Complete environment of the child, which starts the standing Git by its own path.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({
            folder: folder.path,
            programPath: '',
          },),
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the repository-move-scan command listing one repository\'s worktrees',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: [main, table,],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('worktrees listed',);
            expect(run.outputText,).toContain('table in ',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
