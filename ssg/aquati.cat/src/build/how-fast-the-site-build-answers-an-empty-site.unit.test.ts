/**
 How fast the site build starts and answers an empty disposable site, against Node writing the same lines and doing
 nothing.

 The fixture is a disposable Git repository with no articles and an empty public folder holding the favicon files the
 build checks for, so the site build turns no article into a page and no real content is touched. Its answer is the
 build's closing `done` line; the command runs from source as the package's `build:site` task starts it.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import spawn from 'nano-spawn';

/**
 Site build the package's `build:site` task starts from its TypeScript source.
 */
const BUILD_SCRIPT = fileURLToPath(new URL('../build.ts', import.meta.url,),);

/**
 Favicon files the build checks for before it regenerates them from SVG.
 */
const FAVICON_TARGETS = [
  'favicon.ico',
  'apple-touch-icon.png',
  'icon-192.png',
  'icon-512.png',
  'icon-mask.png',
  'manifest.webmanifest',
] as const;

/**
 Lines the empty-site build logs on standard output: starting, loaded, pipeline invalidation, processed, favicons,
 pages, assets and done.
 */
const ANSWER_LINES = 8;

/**
 Most processor time the build may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud c3-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns
 each: 29.24 to 30.52.
 */
const MOST_TIMES_EMPTY_NODE = 46;

await describe({
  name: 'how fast the site build answers an empty site',
  concurrency: 1,
  children: [
    it({
      name: `answers an empty site within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({
          prefix: 'speed-of-the-site-build-answer-',
        },);
        /**
         Disposable repository the build answers.
         */
        const repository = folder.path;
        await mkdir(join(repository, 'src', 'content',), { recursive: true, },);
        await mkdir(join(repository, 'src', 'lib',), { recursive: true, },);
        await mkdir(join(repository, 'public',), { recursive: true, },);
        await writeFile(join(repository, 'src', 'lib', 'pipeline-placeholder.ts',), 'export {};\n', 'utf8',);
        await Promise.all(FAVICON_TARGETS.map(async function writeFavicon(name,) {
          await writeFile(join(repository, 'public', name,), '', 'utf8',);
        },),);
        await spawn(
          standingGitProgram,
          ['init', '--quiet', '--initial-branch=main', repository,],
          { env: fixtureGitEnvironment(), },
        );
        await spawn(
          standingGitProgram,
          ['-C', repository, 'add', 'src', 'public',],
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
            '--message=empty site fixture',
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
          what: 'the processor time of the site build answering an empty site',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: BUILD_SCRIPT,
          env,
          cwd: repository,
          answerLines: ANSWER_LINES,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('loaded 0 posts',);
            expect(run.outputText,).toContain('done',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
