/**
 What a program that waits for its input to become readable meets when a call's standard error is a regular file instead of the
 tool's socket: the wait ends, its read meets a bad descriptor, and the call answers at once.

 The state these tests answer is the tool call of 2026-12-08 that held one run for seven hours and thirty-six minutes: the command
 started an editor, the editor reached the end of its input, put its standard error where its input had been, and waited for that
 descriptor to become readable, which a socket nothing writes to never becomes. No editor runs in these tests and none is started:
 the program below waits the same way and reads the same way, and its own words say which of the two happened.

 The file the extension gives a call's standard error is read through the same functions the extension's hooks call, so each half of
 the extension is the code a run meets: `commandWhoseStandardErrorIsAFile` builds the command Pi runs, and
 `wordsACommandWroteToItsStandardError` with `textWithTheCommandsOwnWords` read what the command wrote back into the result.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  createBashToolDefinition,
  type ExtensionAPI,
  type ExtensionToolContext,
} from '@earendil-works/pi-coding-agent';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  A_COMMANDS_STANDARD_ERROR_GOES_TO_A_FILE_ENTRY_NAME,
  aCommandsStandardErrorGoesToAFileArguments,
  armTheFileAtACommandsStandardError,
  commandWhoseStandardErrorIsAFile,
  fileOfOneCallsStandardError,
  textWithTheCommandsOwnWords,
  wordsACommandWroteToItsStandardError,
} from '../dist/final/node/index.mjs';
import {
  answerOfACallRecord,
  type AnsweredBashCall,
  keptOfTheCall,
} from './what-a-bash-call-answered-fixture.ts';

//region What every test of this file reads

/**
 The status a program of this file leaves when the descriptor it waited on answered and its read met a bad descriptor, which is the
 end this round's state needs.
 */
const THE_STATUS_A_PROGRAM_LEAVES_WHEN_ITS_WAIT_ENDED = 4;

/**
 The bound the arm with the tool's socket runs the waiting program under, in seconds: nothing else ends that arm, so this is what
 shows the wait.
 */
const THE_BOUND_THE_SOCKET_ARM_RUNS_UNDER_SECONDS = 8;

/**
 How many times the waiting program asks whether its descriptor answered, and for how long each time, in seconds: five times a fifth
 of a second is the second its own bound gives it.
 */
const TIMES_THE_PROGRAM_ASKS = 5;
const SECONDS_EACH_ASK_WAITS = 0.2;

/**
 The file name the waiting program is written under, which a command of every test names.
 */
const PROGRAM_FILE_NAME = 'waits-for-its-input-to-be-readable';

/**
 The line count a command of this file writes to its standard error in the test of the words coming back.
 */
const LINES_A_COMMAND_WRITES = 300;

//endregion What every test of this file reads

//region The program that waits for its input to become readable

/**
 A program written for these tests and for no other use. It does what Vim's `fill_input_buf` (`src/ui.c`) does at the end of its
 input: it reads its own standard input to its end, closes descriptor 0, duplicates descriptor 2 onto it, asks whether that
 descriptor has answered, and reads it when it has.

 Vim waits with `select(2)` and no timeout; a shell can only ask with `read -t`, so this program asks a bounded number of times and
 then reads anyway. What it reports says which of the two happened: a descriptor that answered at once gives the read's own error, and
 a descriptor that never answered blocks the read until the bound around the whole program ends it.

 @returns the program's text
 */
function theWaitingProgram(): string {
  return [
    '#!/bin/bash',
    'cat >/dev/null',
    'exec 0<&2',
    `for _ in $(seq 1 ${String(TIMES_THE_PROGRAM_ASKS,)}); do`,
    `  if read -t ${String(SECONDS_EACH_ASK_WAITS,)} -r line 2>/dev/null; then break; fi`,
    'done',
    'dd bs=1 count=1 of=/dev/null 2>&1',
    `echo "the read ended with status $?"`,
    `exit ${String(THE_STATUS_A_PROGRAM_LEAVES_WHEN_ITS_WAIT_ENDED,)}`,
    '',
  ].join('\n',);
}

//endregion The program that waits for its input to become readable

//region A folder of its own for one call

/**
 Makes a folder of this run's scratch for one call, and writes the files the call may read into it.

 @param files - the name and text of each file the folder holds before the call

 @returns the folder's path
 */
async function aFolderOfItsOwn({ files = {}, }: { readonly files?: Readonly<Record<string, string>> },): Promise<string> {
  /**
   The folder this call works in, which is its own and which the test harness removes with the run.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'pi-standard-error-file-',),);
  await Promise.all(Object.entries(files,)
    .map(async function writeOneFile([name, text,],) {
      await writeFile(
        join(folder, name,),
        text,
      );
    },),);
  return folder;
}

//endregion A folder of its own for one call

//region Pi's own bash tool

/**
 Runs one command through Pi's own bash tool, in a folder of its own, with the tool's own deadline around it.

 @param command - the command the call runs

 @param files - the files the folder holds before the call

 @param timeoutSeconds - the tool's own deadline for the call

 @returns what Pi answered the call
 */
async function throughPisOwnTool({
  command,
  files = {},
  timeoutSeconds,
}: {
  readonly command: string;
  readonly files?: Readonly<Record<string, string>>;
  readonly timeoutSeconds?: number;
},): Promise<AnsweredBashCall> {
  /**
   The folder this call works in.
   */
  const folder = await aFolderOfItsOwn({ files, },);
  /**
   Pi's bash tool, as Pi builds it for a session working in that folder.
   */
  const tool = createBashToolDefinition(folder, { exposeSessionEnvironment: false, },);
  /**
   What the tool answered the one call.
   */
  const answered = await tool.execute(
    'call-1',
    { command, ...(timeoutSeconds === undefined ? {} : { timeout: timeoutSeconds, }), },
    undefined,
    undefined,
    { cwd: folder, } as unknown as ExtensionToolContext,
  );
  return keptOfTheCall(answerOfACallRecord({
    result: { content: answered.content, structuredContent: answered.structuredContent, },
    isError: answered.isError,
  },),);
}

//endregion Pi's own bash tool

//region The arming

/**
 A stand-in for Pi's extension API, which records the handlers an extension registers rather than running them.

 @returns the API to hand an extension, and the two handlers it registered
 */
function anExtensionApiThatRecordsWhatIsRegistered(): {
  readonly pi: ExtensionAPI;
  readonly toolCallHandlers: readonly ((event: unknown,) => unknown)[];
  readonly toolResultHandlers: readonly ((event: unknown,) => unknown)[];
} {
  /**
   Every handler the extension registers, by the event it is for.
   */
  const toolCallHandlers: ((event: unknown,) => unknown)[] = [];
  const toolResultHandlers: ((event: unknown,) => unknown)[] = [];
  /**
   The API, whose only method this file needs is `on`.
   */
  const pi = {
    on(event: string, handler: (event: unknown,) => unknown,) {
      if (event === 'tool_call') {
        toolCallHandlers.push(handler,);
      }
      if (event === 'tool_result') {
        toolResultHandlers.push(handler,);
      }
    },
  } as unknown as ExtensionAPI;
  return { pi, toolCallHandlers, toolResultHandlers, };
}

//endregion The arming

await describe({
  name: '',
  children: [
    describe({
      name: fileOfOneCallsStandardError.name,
      children: [
        it({
          name: 'is named for the call, with no character a file name cannot hold',
          fn: async () => {
            expect(fileOfOneCallsStandardError({ folder: '/tmp', toolCallId: 'tool:1796791626203:xvufaf1qcgk', },),).toBe(
              '/tmp/a-commands-standard-error-tool-1796791626203-xvufaf1qcgk',
            );
          },
        }),
      ],
    }),
    describe({
      name: commandWhoseStandardErrorIsAFile.name,
      children: [
        it({
          name: 'is the line that puts a file at the command\'s standard error, then the command',
          fn: async () => {
            expect(commandWhoseStandardErrorIsAFile({ command: 'echo hi', file: '/tmp/the-file', },),).toBe(
              'exec 2>>"/tmp/the-file"\necho hi',
            );
          },
        }),
      ],
    }),
    describe({
      name: textWithTheCommandsOwnWords.name,
      children: [
        it({
          name: 'puts the words above the line Pi adds for the status',
          fn: async () => {
            expect(textWithTheCommandsOwnWords({ text: 'out\n\n\nCommand exited with code 7', words: 'a line\n', },),).toBe(
              'out\n\na line\n\nCommand exited with code 7',
            );
          },
        }),
        it({
          name: 'adds the words after the text when the tool added no status line',
          fn: async () => {
            expect(textWithTheCommandsOwnWords({ text: 'Command aborted', words: 'a line\n', },),).toBe(
              'Command aborted\n\na line\n',
            );
            expect(textWithTheCommandsOwnWords({ text: '', words: 'a line', },),).toBe('a line\n',);
          },
        }),
      ],
    }),
    describe({
      name: armTheFileAtACommandsStandardError.name,
      children: [
        it({
          name: 'gives a bash call a file for its standard error, and puts the words back above its status',
          fn: async () => {
            /**
             The folder a call's standard error file is made in, and the API the extension arms.
             */
            const folder = await aFolderOfItsOwn({},);
            const { pi, toolCallHandlers, toolResultHandlers, } = anExtensionApiThatRecordsWhatIsRegistered();
            armTheFileAtACommandsStandardError({ pi, folder, },);
            /**
             The call's arguments, which Pi hands a handler as the object the tool is run with.
             */
            const input: Record<string, unknown> = { command: 'cat', };
            for (const handler of toolCallHandlers) {
              handler({ toolName: 'bash', toolCallId: 'call-1', input, },);
            }
            expect(input.command,).toBe(`exec 2>>"${join(folder, 'a-commands-standard-error-call-1',)}"\ncat`,);
            /**
             What the command wrote to that file while the tool ran it.
             */
            await writeFile(join(folder, 'a-commands-standard-error-call-1',), 'first\nsecond\n',);
            /**
             What Pi answered the call, and what the handler made of it.
             */
            const answered = await Promise.all(toolResultHandlers.map(function answer(handler,) {
              return handler({
                toolName: 'bash',
                toolCallId: 'call-1',
                isError: true,
                content: [{ type: 'text', text: '(no output)\n\nCommand exited with code 7', },],
              },);
            },),);
            expect(answered[0],).toEqual({
              content: [{ type: 'text', text: '(no output)\n\nfirst\nsecond\n\nCommand exited with code 7', },],
            },);
            expect(
              existsSync(join(folder, 'a-commands-standard-error-call-1',),),
            ).toBe(false,);
          },
        }),
        it({
          name: 'leaves a call of another tool, a command that is not a string, and a call this extension did not rewrite alone',
          fn: async () => {
            /**
             The folder a call's standard error file is made in, and the API the extension arms.
             */
            const folder = await aFolderOfItsOwn({},);
            const { pi, toolCallHandlers, toolResultHandlers, } = anExtensionApiThatRecordsWhatIsRegistered();
            armTheFileAtACommandsStandardError({ pi, folder, },);
            /**
             The arguments of a call that is not a shell command, and of one whose command never reached a shell.
             */
            const untouched: Record<string, unknown> = { command: 'cat', };
            const notAText: Record<string, unknown> = { command: 4, };
            for (const handler of toolCallHandlers) {
              handler({ toolName: 'edit', toolCallId: 'call-1', input: untouched, },);
              handler({ toolName: 'bash', toolCallId: 'call-2', input: notAText, },);
            }
            expect(untouched.command,).toBe('cat',);
            expect(notAText.command,).toBe(4,);
            /**
             What the handler answers a call it gave no file to.
             */
            const answered = await Promise.all(toolResultHandlers.map(function answer(handler,) {
              return handler({
                toolName: 'bash',
                toolCallId: 'call-9',
                isError: false,
                content: [{ type: 'text', text: 'out', },],
              },);
            },),);
            expect(answered,).toEqual([undefined,],);
          },
        }),
        it({
          name: 'leaves the answer alone when the command wrote nothing',
          fn: async () => {
            /**
             The folder a call's standard error file is made in, and the API the extension arms.
             */
            const folder = await aFolderOfItsOwn({},);
            const { pi, toolCallHandlers, toolResultHandlers, } = anExtensionApiThatRecordsWhatIsRegistered();
            armTheFileAtACommandsStandardError({ pi, folder, },);
            /**
             The call's arguments.
             */
            const input: Record<string, unknown> = { command: 'true', };
            for (const handler of toolCallHandlers) {
              handler({ toolName: 'bash', toolCallId: 'call-1', input, },);
            }
            await writeFile(join(folder, 'a-commands-standard-error-call-1',), '',);
            /**
             What the handler answers a call that wrote no word.
             */
            const answered = await Promise.all(toolResultHandlers.map(function answer(handler,) {
              return handler({
                toolName: 'bash',
                toolCallId: 'call-1',
                isError: false,
                content: [{ type: 'text', text: 'out', },],
              },);
            },),);
            expect(answered,).toEqual([undefined,],);
            expect(
              existsSync(join(folder, 'a-commands-standard-error-call-1',),),
            ).toBe(false,);
          },
        }),
      ],
    }),
    describe({
      name: aCommandsStandardErrorGoesToAFileArguments.name,
      children: [
        it({
          name: 'names the entry Pi loads, beside the driver\'s own',
          fn: async () => {
            /**
             The words one run's Pi is started with.
             */
            const words = await aCommandsStandardErrorGoesToAFileArguments({ folder: import.meta.dirname, },);
            expect(words[0],).toBe('--extension',);
            expect(words[1],).toContain(A_COMMANDS_STANDARD_ERROR_GOES_TO_A_FILE_ENTRY_NAME,);
          },
        }),
      ],
    }),
    describe({
      name: 'Pi\'s own bash tool with the file at the command\'s standard error',
      children: [
        it({
          name: 'ends the wait of a program that waits for its standard error to become readable',
          fn: async () => {
            /**
             The folder this call works in.
             */
            const folder = await aFolderOfItsOwn({ files: { [PROGRAM_FILE_NAME]: theWaitingProgram(), }, },);
            /**
             The file this call's standard error goes to.
             */
            const file = fileOfOneCallsStandardError({ folder, toolCallId: 'call-that-ends', },);
            /**
             What Pi answered the command behind the file.
             */
            const kept = await throughPisOwnTool({
              command: commandWhoseStandardErrorIsAFile({ command: `bash ./${PROGRAM_FILE_NAME}`, file, },),
              files: { [PROGRAM_FILE_NAME]: theWaitingProgram(), },
              timeoutSeconds: THE_BOUND_THE_SOCKET_ARM_RUNS_UNDER_SECONDS,
            },);
            /**
             What the command wrote to its standard error, read the way the extension reads it.
             */
            expect(kept.exitCode,).toEqual({ held: true, value: THE_STATUS_A_PROGRAM_LEAVES_WHEN_ITS_WAIT_ENDED, },);
            expect(kept.text,).toContain('Bad file descriptor',);
          },
          timeout: 60_000,
        }),
        it({
          name: 'does not end that wait when the tool\'s own socket is left in place, which is the state this answers',
          fn: async () => {
            /**
             The folder this call works in.
             */
            const folder = await aFolderOfItsOwn({ files: { [PROGRAM_FILE_NAME]: theWaitingProgram(), }, },);
            /**
             Pi's bash tool, as Pi builds it for a session working in that folder.
             */
            const tool = createBashToolDefinition(folder, { exposeSessionEnvironment: false, },);
            /**
             What the tool said when its own deadline ended the call, which is the state: nothing else ends it.
             */
            let refused: string;
            try {
              await tool.execute(
                'call-1',
                { command: `bash ./${PROGRAM_FILE_NAME}`, timeout: THE_BOUND_THE_SOCKET_ARM_RUNS_UNDER_SECONDS, },
                undefined,
                undefined,
                { cwd: folder, } as unknown as ExtensionToolContext,
              );
              refused = 'the call ended by itself';
            }
            catch (error) {
              refused = caughtValueText(error,);
            }
            expect(refused,).toContain(`Command timed out after ${String(THE_BOUND_THE_SOCKET_ARM_RUNS_UNDER_SECONDS,)} seconds`,);
          },
          timeout: 60_000,
        }),
        it({
          name: 'keeps every word a command wrote to its standard error, in the order it wrote them, above its status',
          fn: async () => {
            /**
             The folder this call works in.
             */
            const folder = await aFolderOfItsOwn({},);
            /**
             The file this call's standard error goes to.
             */
            const file = fileOfOneCallsStandardError({ folder, toolCallId: 'call-that-writes', },);
            /**
             What Pi answered a command that writes lines to its standard error and leaves a status of its own.
             */
            const kept = await throughPisOwnTool({
              command: commandWhoseStandardErrorIsAFile({
                command: `for i in $(seq 1 ${String(LINES_A_COMMAND_WRITES,)}); do echo "line $i" >&2; done; exit 7`,
                file,
              },),
            },);
            /**
             What the command wrote there, and the text the extension builds from it.
             */
            const written = await wordsACommandWroteToItsStandardError({ file, },);
            expect(kept.exitCode,).toEqual({ held: true, value: 7, },);
            expect(written.wrote,).toBe(true,);
            const text = textWithTheCommandsOwnWords({ text: kept.text, words: written.wrote ? written.words : '', },);
            expect(text.includes('line 1\n'),).toBe(true,);
            expect(text.includes(`line ${String(LINES_A_COMMAND_WRITES,)}\n`),).toBe(true,);
            expect(text.indexOf('line 1\n',),).toBeLessThan(text.indexOf(`line ${String(LINES_A_COMMAND_WRITES,)}\n`,),);
            expect(text.endsWith('Command exited with code 7',),).toBe(true,);
          },
          timeout: 60_000,
        }),
        it({
          name: 'leaves the tool\'s own output on the first stream untouched, and the command\'s status with it',
          fn: async () => {
            /**
             The folder this call works in.
             */
            const folder = await aFolderOfItsOwn({},);
            /**
             The file this call's standard error goes to.
             */
            const file = fileOfOneCallsStandardError({ folder, toolCallId: 'call-with-output', },);
            /**
             What Pi answered a command that writes to both streams.
             */
            const kept = await throughPisOwnTool({
              command: commandWhoseStandardErrorIsAFile({ command: 'echo out; echo err >&2; exit 3', file, },),
            },);
            expect(kept.text,).toBe('out\n\n\nCommand exited with code 3',);
          },
          timeout: 60_000,
        }),
      ],
    }),
  ],
},);
