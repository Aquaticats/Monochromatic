/**
 The sentence a command the driver ended is answered with, the file the driver leaves it in, and the Pi hook that replaces a call's
 result with it.

 Every file here is a test's own under the harness's scratch root; the extension API is a recording stand-in, as the guard's own
 tests use.

 @module
 */

import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type {
  ExtensionAPI,
  ToolResultEvent,
} from '@earendil-works/pi-coding-agent';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  armTheEndedCommandNotice,
  endedCommandNoticeArguments,
  ENDED_COMMAND_NOTICE_ENTRY_NAME,
  endedCommandOfCall,
  endedCommandOfLine,
  endedCommandsFileIn,
  endedCommandsFileOfPiEnvironment,
  ENDED_COMMAND_NOTICE_VARIABLE,
  lineOfEndedCommand,
  resultOfEndedCommand,
  sentenceOfEndedCommand,
  type EndedCommand,
} from '../dist/final/node/index.mjs';

/**
 What one ended command in these tests measured.
 */
const ENDED: EndedCommand = {
  tool: 'bash',
  toolCallId: 'call-1',
  command: 'sleep 3600',
  rootPid: 4_866_667,
  openMilliseconds: 900_000,
  idleMilliseconds: 900_000,
  limitMilliseconds: 900_000,
};

/**
 A folder this test owns, removed when its scope ends.

 @returns its path
 */
async function makeFolder(): Promise<{ readonly path: string; readonly [Symbol.asyncDispose]: () => Promise<void> }> {
  /**
   The folder's path.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-ended-command-notice-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 One Pi extension API recording the handlers armed through it.

 @returns the API and the handlers by event name
 */
function recordingExtensionApi(): {
  readonly pi: ExtensionAPI;
  readonly handlers: ReadonlyMap<string, readonly ((event: ToolResultEvent,) => Promise<unknown>)[]>;
} {
  /**
   Every handler registered, by the event it listens to.
   */
  const handlers = new Map<string, ((event: ToolResultEvent,) => Promise<unknown>)[]>();
  const pi = {
    on: function on(event: string, handler: (event: ToolResultEvent,) => Promise<unknown>,) {
      handlers.set(event, [...(handlers.get(event,) ?? []),handler,],);
      return function off(): void {
        // Nothing to release: the test reads what was registered and nothing else.
      };
    },
  } as unknown as ExtensionAPI;
  return {
    pi,
    handlers,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: sentenceOfEndedCommand.name,
      children: [
        it({
          name: 'says the command was ended, after how long no byte was written, and that long work belongs in a unit of its own',
          fn: async () => {
            /**
             The sentence the agent would read.
             */
            const sentence = sentenceOfEndedCommand({ ended: ENDED, },);
            expect(sentence,).toContain('The driver ended this command after 15 min',);
            expect(sentence,).toContain('no byte written by it or anything it started',);
            expect(sentence,).toContain('Long work belongs in a unit of its own',);
            expect(sentence,).toContain('systemd-run --user',);
            expect(sentence,).toContain('--unit=<name>',);
          },
        },),
      ],
    }),
    describe({
      name: resultOfEndedCommand.name,
      children: [
        it({
          name: 'answers with the sentence and keeps what the command printed before it went quiet',
          fn: async () => {
            /**
             The replacement result.
             */
            const result = resultOfEndedCommand({
              ended: ENDED,
              content: [{ type: 'text', text: 'building...', },],
            },);
            expect(result.isError,).toBe(true,);
            expect(result.content,).toHaveLength(1,);
            expect(result.content[0]?.text,).toContain('The driver ended this command',);
            expect(result.content[0]?.text,).toContain('building...',);
          },
        },),
      ],
    }),
    describe({
      name: endedCommandsFileIn.name,
      children: [
        it({
          name: 'names the file beside the run folder and reads the path from Pi\'s environment',
          fn: async () => {
            /**
             The file of a run folder.
             */
            const file = endedCommandsFileIn({ runFolder: '/runs/a-1', },);
            expect(file,).toBe('/runs/a-1/ended-commands.jsonl',);
            const named = endedCommandsFileOfPiEnvironment({ environment: { [ENDED_COMMAND_NOTICE_VARIABLE]: file, }, },);
            expect(named.file,).toBe(file,);
            expect(endedCommandsFileOfPiEnvironment({ environment: {}, },).file,).toBeUndefined();
          },
        },),
        it({
          name: 'round-trips one ended command through its line and ignores a malformed line',
          fn: async () => {
            /**
             The line the driver writes.
             */
            const line = lineOfEndedCommand({ ended: ENDED, },);
            expect(endedCommandOfLine({ line, },).ended,).toEqual(ENDED,);
            expect(endedCommandOfLine({ line: 'not json', },).ended,).toBeUndefined();
            expect(endedCommandOfLine({ line: '{"tool":"bash"}', },).ended,).toBeUndefined();
          },
        },),
      ],
    }),
    describe({
      name: endedCommandOfCall.name,
      children: [
        it({
          name: 'finds the line of the call, and answers nothing when the file or the call has no line',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The file the driver appends to.
             */
            const file = join(folder.path, 'ended-commands.jsonl',);
            expect((await endedCommandOfCall({ file, toolCallId: ENDED.toolCallId, },)).ended,).toBeUndefined();
            await writeFile(file, lineOfEndedCommand({ ended: ENDED, },),);
            expect((await endedCommandOfCall({ file, toolCallId: ENDED.toolCallId, },)).ended,).toEqual(ENDED,);
            expect((await endedCommandOfCall({ file, toolCallId: 'call-2', },)).ended,).toBeUndefined();
          },
        },),
      ],
    }),
    describe({
      name: armTheEndedCommandNotice.name,
      children: [
        it({
          name: 'replaces the result of the shell call the driver ended and leaves every other result alone',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The file the driver appends to.
             */
            const file = join(folder.path, 'ended-commands.jsonl',);
            await writeFile(file, lineOfEndedCommand({ ended: ENDED, },),);
            /**
             The recording extension API.
             */
            const recorded = recordingExtensionApi();
            armTheEndedCommandNotice({
              pi: recorded.pi,
              file,
            },);
            /**
             The handler Pi calls for a tool result.
             */
            const handler = recorded.handlers.get('tool_result',)?.[0];
            expect(handler,).toBeDefined();
            /**
             The event of the call the driver ended.
             */
            const endedEvent = {
              type: 'tool_result',
              toolName: 'bash',
              toolCallId: ENDED.toolCallId,
              input: { command: ENDED.command, },
              content: [{ type: 'text', text: 'Command exited with code 137', },],
              details: undefined,
              isError: true,
            } as unknown as ToolResultEvent;
            /**
             What the hook answered.
             */
            const replaced = await handler?.(endedEvent,);
            expect(replaced,).toMatchObject({
              isError: true,
            },);
            expect(JSON.stringify(replaced,),).toContain('The driver ended this command',);
            expect(await handler?.({
              ...endedEvent,
              toolCallId: 'call-2',
            } as unknown as ToolResultEvent,),).toBeUndefined();
            expect(await handler?.({
              ...endedEvent,
              toolName: 'read',
            } as unknown as ToolResultEvent,),).toBeUndefined();
          },
        },),
        it({
          name: 'loads the notice extension beside the driver entry',
          fn: async () => {
            /**
             The words the driver adds to Pi's command line.
             */
            const words = await endedCommandNoticeArguments({ folder: join(import.meta.dirname,), },);
            expect(words[0],).toBe('--extension',);
            expect(words[1],).toContain(ENDED_COMMAND_NOTICE_ENTRY_NAME,);
          },
        },),
      ],
    }),
  ],
},);
