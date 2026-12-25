/**
 How fast the committed Stop hook answers the end of a turn, started as the manifest starts it.

 The judge's request is answered by the preload this package's other tests use, so no network is reached:
 the hook reads the transcript, builds its request and reads a verdict, as it does in a session.

 @module
 */

import {
  commonEventFields,
  expectAnswerWithinTimesOfDoingNothing,
  type HookFixture,
  makeHookFixture,
  runAsTheManifestDoes,
  writeFixtureProgram,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { pathToFileURL, } from 'node:url';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 Turns of a session the hook's transcript holds, so that reading it is a visible part of the answer.
 */
const SESSION_TURNS = 200;

/**
 Times the sentence of one reply is repeated, about a kilobyte of prose.
 */
const SENTENCES_PER_REPLY = 20;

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

/**
 Writes the transcript of a session of `SESSION_TURNS` turns, each a prompt, a reply with a tool call and its result.

 The rows are stand-ins written by hand to the shape Claude Code writes, not a capture of a session.

 @param path - where the transcript goes

 @example
 ```ts
 await writeTranscript(common.transcript_path,);
 ```
 */
async function writeTranscript(path: string,): Promise<void> {
  /**
   One line per row.
   */
  const rows = Array.from(
    { length: SESSION_TURNS, },
    function rowsOfATurn(
      _unused,
      turn,
    ): readonly object[] {
      return [
        {
          type: 'user',
          origin: { kind: 'human', },
          message: {
            role: 'user',
            content: `Please check the parser again, turn ${String(turn,)}.`,
          },
        },
        {
          type: 'assistant',
          message: {
            role: 'assistant',
            content: [
              {
                type: 'text',
                text: 'I read the files and ran the tests. They passed. '.repeat(SENTENCES_PER_REPLY,),
              },
              {
                type: 'tool_use',
                id: `toolu_${String(turn,)}`,
                name: 'Bash',
                input: { command: 'ls -la package', },
              },
            ],
          },
        },
        {
          type: 'user',
          message: {
            role: 'user',
            content: [
              {
                type: 'tool_result',
                tool_use_id: `toolu_${String(turn,)}`,
                content: 'drwxr-xr-x 2 u u 4096 file\n'.repeat(SENTENCES_PER_REPLY,),
              },
            ],
          },
        },
      ];
    },
  )
    .flat();
  await writeFile(
    path,
    `${rows.map(function asLine(row,): string {
      return JSON.stringify(row,);
    },)
      .join('\n',)}\n`,
  );
}

/**
 A stand-in Stop event of a turn that ended with its work done.

 @param fixture - fixture whose work folder the event names

 @returns the event

 @example
 ```ts
 await stopped(fixture,);
 ```
 */
async function stopped(fixture: HookFixture,) {
  /**
   Fields every hook input carries.
   */
  const common = commonEventFields(fixture,);
  await writeTranscript(common.transcript_path,);
  return {
    ...common,
    hook_event_name: 'Stop',
    stop_hook_active: false,
    last_assistant_message: 'I ran the tests. They passed.',
    background_tasks: [],
  } as const;
}

await describe({
  name: 'committed stop-reminder bundle',
  concurrency: 1,
  children: [
    it({
      name: `answers the end of a turn within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        // A desktop notification is what the hook sends when its key is missing: this stand-in keeps it in the fixture.
        await writeFixtureProgram({
          fixture,
          name: 'notify-send',
          source: '#!/bin/sh\nexit 0\n',
        },);
        /**
         The preload that answers the judge's request, and a key it accepts; both sides start with them.
         */
        const environment = {
          NODE_OPTIONS: `--import=${pathToFileURL(join(
            import.meta.dirname,
            'offline-judge.test-fixture.ts',
          ),).href}`,
          STOP_REMINDER_LLMGATEWAY_API_KEY: 'offline-only',
          STOP_FIXTURE_VERDICT: 'work_closed',
          MONOCHROMATIC_STOP_AUTO_CONTINUE: 'on',
        };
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
