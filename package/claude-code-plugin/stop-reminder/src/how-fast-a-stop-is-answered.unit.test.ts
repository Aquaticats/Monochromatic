/**
 How fast the committed Stop hook answers the end of a turn, started as the manifest starts it.

 The judge's request is answered by the preload this package's other tests use, so no network is reached:
 the hook reads the transcript, builds its request and reads a verdict, as it does in a session.

 @module
 */

import {
  expectAnswerWithinTimesOfDoingNothing,
  makeHookFixture,
  runAsTheManifestDoes,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  offlineJudgeEnvironment,
  stopped,
} from './stopped-turn.test-fixture.ts';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 Turns of each side. With five, the fastest of each was still some way off what a start costs on a busy computer.
 */
const TURNS = 9;

/**
 Most this hook's fastest answer may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average 55 to 90 on 30 threads): 1.62 to 2.17
 over fifteen runs of nine turns each, twelve of this file alone and three through this package's test task,
 and 2.21 once on a GitHub `ubuntu-latest` runner in the package tests check.
 */
const MOST_TIMES_DOING_NOTHING = 3.5;

await describe({
  name: 'committed stop-reminder bundle',
  concurrency: 1,
  children: [
    it({
      name: `answers the end of a turn within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        /**
         The preload that answers the judge's request, and a key it accepts; both sides start with them.
         */
        const environment = offlineJudgeEnvironment();
        /**
         The event of every timed run.
         */
        const event = await stopped(fixture,);
        /**
         Runs the hook once, as every timed run does.

         @returns the finished run

         @example
         ```ts
         await answerOnce();
         ```
         */
        async function answerOnce() {
          return await runAsTheManifestDoes({
            fixture,
            pluginRoot: PLUGIN_ROOT,
            event,
            extraEnvironment: environment,
          },);
        }
        // A hook that stops short of the judge would be quick and prove nothing: its verdict log shows it asked.
        await answerOnce();
        expect(await readFile(
          join(
            fixture.home,
            '.local',
            'state',
            'monochromatic',
            'stop-reminder',
            'verdicts.jsonl',
          ),
          'utf8',
        ),).toContain('work_closed',);
        await expectAnswerWithinTimesOfDoingNothing({
          fixture,
          event,
          environmentOfControl: environment,
          mostTimes: MOST_TIMES_DOING_NOTHING,
          timeHook: answerOnce,
          rounds: TURNS,
        },);
      },
    },),
  ],
},);
