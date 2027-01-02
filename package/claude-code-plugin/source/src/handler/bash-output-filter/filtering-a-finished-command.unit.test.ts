/**
 Tests for filtering the output of a command that ended.

 The results have the fields Claude Code 2.1.358 gave a `PostToolUse` hook on 2027-01-01.

 @module
 */

import type { PostToolUseInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { answerToAFinishedCommand, } from './filtering-a-finished-command.ts';
import { bashOutputFilterHandler, } from './index.ts';

/**
 Output with a run of one line that the filter shortens.
 */
const REPEATED = 'same\nsame\nsame\nsame\n';

/**
 Event of a `Bash` call that ended.

 @param command - command that ran

 @param result - fields of the result that differ from an ordinary one

 @returns the event

 @example
 ```ts
 finished({ command: 'ls', });
 ```
 */
function finished({
  command,
  result = {},
}: {
  readonly command: string;
  readonly result?: Readonly<Record<string, unknown>>;
},): PostToolUseInput {
  return {
    session_id: 'session-test',
    transcript_path: '/fixture/transcript.jsonl',
    cwd: '/fixture',
    permission_mode: 'default',
    hook_event_name: 'PostToolUse',
    tool_name: 'Bash',
    tool_input: { command, },
    tool_response: {
      stdout: REPEATED,
      stderr: '',
      interrupted: false,
      isImage: false,
      noOutputExpected: false,
      ...result,
    },
    tool_use_id: 'toolu_fixture',
  };
}

await describe({
  name: answerToAFinishedCommand.name,
  children: [
    it({
      name: 'replaces the output and keeps every other field of the result',
      fn: async () => {
        const event = finished({ command: 'printf x', result: { backgroundTaskId: 'b1', }, },);
        const answer = await bashOutputFilterHandler(event,);
        expect(answer,).toEqual({
          hookSpecificOutput: {
            hookEventName: 'PostToolUse',
            updatedToolOutput: {
              ...event.tool_response,
              stdout: 'same (x4 repeated lines)\n',
            },
          },
        },);
      },
    },),
    it({
      name: 'answers nothing when there is nothing to shorten',
      fn: async () => {
        const event = finished({ command: 'printf x', result: { stdout: 'a\nb\n', }, },);
        const answer = await answerToAFinishedCommand(event,);
        expect(answer,).toEqual({},);
      },
    },),
    // These are the ways our instructions give to read an output unfiltered.
    ...[
      'xxd picture.png',
      'echo "$(cat file)"',
      'printf x > file',
      'eval ls',
      'cd /fixture && ls',
    ].map(function leftAlone(command,) {
      return it({
        name: `leaves the output of ${command} as it is`,
        fn: async () => {
          const event = finished({ command, },);
          const answer = await answerToAFinishedCommand(event,);
          expect(answer,).toEqual({},);
        },
      },);
    },),
    ...[
      { name: 'a long output that stands in a file', result: { persistedOutputPath: '/fixture/out.txt', persistedOutputSize: 348_894, }, },
      { name: 'an image', result: { isImage: true, }, },
      { name: 'a result without text', result: { stdout: undefined, }, },
    ].map(function otherResult({ name, result, },) {
      return it({
        name: `leaves ${name} as it is`,
        fn: async () => {
          const event = finished({ command: 'printf x', result, },);
          const answer = await answerToAFinishedCommand(event,);
          expect(answer,).toEqual({},);
        },
      },);
    },),
    it({
      name: 'leaves other tools alone',
      fn: async () => {
        expect(await answerToAFinishedCommand({ ...finished({ command: 'printf x', },), tool_name: 'Read', },),).toEqual({},);
      },
    },),
  ],
},);
