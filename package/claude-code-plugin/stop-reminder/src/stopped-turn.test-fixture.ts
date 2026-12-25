/**
 The end of one turn of a session, as the tests of the committed stop hook hand it to the hook:
 the transcript, the event, the stand-in for desktop notifications and the variables that answer the judge offline.

 @module
 */

import {
  commonEventFields,
  type HookFixture,
  writeFixtureProgram,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

/**
 Turns of a session the hook's transcript holds, so that reading it is a visible part of the answer.
 */
const SESSION_TURNS = 200;

/**
 Times the sentence of one reply is repeated, about a kilobyte of prose.
 */
const SENTENCES_PER_REPLY = 20;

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
 The Stop event the tests hand to the hook.
 */
export type StoppedEvent = ReturnType<typeof commonEventFields> & {
  readonly hook_event_name: 'Stop';
  readonly stop_hook_active: false;
  readonly last_assistant_message: string;
  readonly background_tasks: readonly never[];
};

/**
 A stand-in Stop event of a turn that ended with its work done.

 @param fixture - fixture whose work folder the event names

 @returns the event

 @example
 ```ts
 await stopped(fixture,);
 ```
 */
export async function stopped(fixture: HookFixture,): Promise<StoppedEvent> {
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

/**
 Puts the stand-in for desktop notifications into the fixture and gives the variables of an offline judge.

 A desktop notification is what the hook sends when its key is missing: the stand-in keeps it in the fixture.

 @param fixture - fixture the hook runs in

 @returns variables both the timed and the counted hook start with

 @example
 ```ts
 const environment = await offlineJudgeIn(fixture,);
 ```
 */
export async function offlineJudgeIn(fixture: HookFixture,): Promise<Readonly<Record<string, string>>> {
  await writeFixtureProgram({
    fixture,
    name: 'notify-send',
    source: '#!/bin/sh\nexit 0\n',
  },);
  /**
   Preload that answers the judge's request.
   */
  const preload = pathToFileURL(join(
    import.meta.dirname,
    'offline-judge.test-fixture.ts',
  ),);
  return {
    NODE_OPTIONS: `--import=${preload.href}`,
    STOP_REMINDER_LLMGATEWAY_API_KEY: 'offline-only',
    STOP_FIXTURE_VERDICT: 'work_closed',
    MONOCHROMATIC_STOP_AUTO_CONTINUE: 'on',
  };
}
