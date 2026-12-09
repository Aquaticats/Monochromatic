/**
 What a program that a tool's shell command starts finds at its standard input: the null device, so a program that reads its input
 to its end returns instead of waiting for a key nothing will ever type.

 The state these tests answer is the tool call of 2026-12-08 that held one run for seven hours and thirty-six minutes: the shell
 ran an editor, the editor waited for a key on an input that never closed, and nothing ended the call. No editor runs here, and no
 test starts one: `cat` with no argument is the program that reads its standard input to its end.

 Two shapes are read. Pi's own bash tool, called through the installed `@earendil-works/pi-coding-agent`, is what a run meets, and
 it gives a command the null device. This package's stand-in Pi (`stand-in-pi-runs-a-shell-command-plays-fixture.ts`) plays the
 same call in every test of the driver, and it gave the command a pipe that nothing wrote to and nothing closed until this round
 mended it, which is why the first control here was red before that mend.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  createBashToolDefinition,
  type ExtensionToolContext,
} from '@earendil-works/pi-coding-agent';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import type { PiRecord, } from '../dist/final/node/index.mjs';
import { RUNS_A_SHELL_COMMAND_SCENARIO, } from './stand-in-pi-runs-a-shell-command-plays-fixture.ts';

/**
 The stand-in Pi this package's tests start instead of a real one, which calls no model.
 */
const STAND_IN = new URL('stand-in-pi-for-tests.ts', import.meta.url,).pathname;

/**
 Milliseconds a test waits for the play's end, which is the bound its red names: before this round's mend the play of a command
 that read its standard input to its end never wrote that line at all, so the wait is what ends the test instead of the suite.

 It is far above what this machine takes to run a shell and `cat`, and far below the bound the driver's own unit carries.
 */
const THE_PLAYS_OWN_WAIT_MILLISECONDS = 30_000;

/**
 Milliseconds between looks at what the play has written.
 */
const LOOK_MILLISECONDS = 20;

/**
 Milliseconds the program a command starts in the background lives, so a test that returns before it ends leaves nothing running
 for long.
 */
const BACKGROUND_SECONDS = 2;

/**
 What one play of the stand-in Pi answered with.
 */
type PlayedCall = {
  /**
   What Pi keeps of the call: the command's output, or a refusal's words.
   */
  readonly text: string;

  /**
   Whether Pi recorded the call as failed.
   */
  readonly isError: boolean;
};

/**
 The records one stand-in wrote, as the lines it printed.
 */
type StandIn = {
  /**
   The lines carrying a whole JSON record, in the order they were written.
   */
  readonly records: PiRecord[];

  /**
   The standard error the stand-in wrote, which no play of these tests may fill.
   */
  readonly standardError: string;
};

/**
 Finds the one record of a type the play wrote.

 @param records - the records read so far

 @param type - the record's type

 @returns the record, or nothing while the play has written none

 @example
 ```ts
 const ended = recordOfType({ records, type: 'tool_execution_end', },);
 ```
 */
function recordOfType({
  records,
  type,
}: {
  readonly records: readonly PiRecord[];
  readonly type: string;
},): PiRecord | undefined {
  return records.find(function isThatType(one,) {
    return one['type'] === type;
  },);
}

/**
 Reads what Pi keeps of the call off the play's end record.

 @param ended - the `tool_execution_end` record

 @returns the text and the failure Pi recorded, which every play of these tests writes

 @throws Error when the record carries no text, which is a shape neither Pi nor the stand-in writes
 */
function keptOfTheCall(ended: PiRecord,): PlayedCall {
  /**
   The one content block Pi keeps a call's answer in.
   */
  const content = ended['result'];
  if ((typeof content) !== 'object') {
    throw new Error('the play ended the call with no result',);
  }
  /**
   The blocks of that result.
   */
  const blocks = (content as { readonly content?: unknown }).content;
  if (!Array.isArray(blocks,)) {
    throw new Error('the play ended the call with a result holding no content',);
  }
  /**
   The text of the first block, which is where both Pi and the stand-in keep a call's answer.
   */
  const first: unknown = blocks[0];
  /**
   What that block says.
   */
  const text = (typeof first === 'object') && (first !== null)
    ? (first as { readonly text?: unknown }).text
    : undefined;
  if ((typeof text) !== 'string') {
    throw new Error('the play ended the call with a content block holding no text',);
  }
  return {
    text,
    isError: ended['isError'] === true,
  };
}

/**
 Plays one `bash` call of the package's stand-in Pi, in a folder of its own, with the command a test names.

 The stand-in is started as the driver starts it: a child process speaking Pi's protocol on its standard input and output. The test
 ends its standard input as soon as the prompt is written, so nothing of this process can feed the command, and the play returns
 only what the command itself found.

 @param command - the shell command the call runs

 @param files - files written into the folder before the play, which a command may read

 @returns what Pi kept of the call

 @throws Error when the play wrote no end within `THE_PLAYS_OWN_WAIT_MILLISECONDS`, naming the state the play never left
 */
async function playOneShellCommand({
  command,
  files = {},
}: {
  readonly command: string;
  readonly files?: Readonly<Record<string, string>>;
},): Promise<PlayedCall> {
  /**
   The folder this play works in, which is its own and which the test harness removes with the run.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'pi-shell-input-',),);
  for (const [name, text,] of Object.entries(files,)) {
    await writeFile(
      join(folder, name,),
      text,
    );
  }
  /**
   The stand-in's Pi.
   */
  const standIn = spawn(
    process.execPath,
    [STAND_IN,],
    {
      cwd: folder,
      env: {
        PATH: [
          dirname(process.execPath,),
          '/usr/bin',
          '/bin',
        ].join(delimiter,),
        HOME: folder,
        TMPDIR: folder,
        STAND_IN_PI_SCENARIO: RUNS_A_SHELL_COMMAND_SCENARIO,
        STAND_IN_PI_BASH_COMMAND: command,
        STAND_IN_PI_LOG: join(folder, 'commands.log',),
        STAND_IN_PI_SESSION_FILE: join(folder, 'session.jsonl',),
      },
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Every record the stand-in printed so far.
   */
  const records: PiRecord[] = [];
  /**
   Text of a line that is not a record yet, which the next chunk completes.
   */
  let pending = '';
  standIn.stdout
    ?.setEncoding('utf8',);
  standIn.stdout
    ?.on(
      'data',
      function keepRecords(chunk: string,) {
        pending += chunk;
        /**
         The lines this chunk completed.
         */
        const lines = pending.split('\n',);
        pending = lines.pop() ?? '';
        for (const line of lines) {
          if (line === '') {
            continue;
          }
          records.push(JSON.parse(line,) as PiRecord,);
        }
      },
    );
  /**
   What the stand-in wrote on its standard error, which no play of these tests may fill.
   */
  let standardError = '';
  standIn.stderr
    ?.setEncoding('utf8',);
  standIn.stderr
    ?.on(
      'data',
      function keepStandardError(chunk: string,) {
        standardError += chunk;
      },
    );
  try {
    standIn.stdin
      ?.end(`${JSON.stringify({ type: 'prompt', id: 'prompt-1', message: 'go', },)}\n`,);
    /**
     The moment this wait gives up at, which the bound above sets and nothing the play writes moves.
     */
    const deadline = Date.now() + THE_PLAYS_OWN_WAIT_MILLISECONDS;
    /**
     The record the play ended its call with, while it has written none.
     */
    let ended = recordOfType({ records, type: 'tool_execution_end', },);
    while ((ended === undefined) && (Date.now() < deadline)) {
      await wait(LOOK_MILLISECONDS,);
      ended = recordOfType({ records, type: 'tool_execution_end', },);
    }
    if (ended === undefined) {
      throw new Error(
        `the stand-in Pi's bash call never ended within ${String(THE_PLAYS_OWN_WAIT_MILLISECONDS,)} ms: the command's standard input is not at its end, so a program reading it waits for good. Records written: ${records.map(function typeOf(one,) {
          return String(one['type'],);
        },)
          .join(', ',)}; standard error: ${standardError}`,
      );
    }
    return keptOfTheCall(ended,);
  }
  finally {
    standIn.kill('SIGKILL',);
  }
}

/**
 Runs one command through Pi's own bash tool, as a run meets it, in a folder of its own.

 Pi's tool is called through the installed package rather than through a stand-in, so what a command finds at its input here is
 what a round's command finds, and the words it prints come back to the caller the way they reach an agent.

 @param command - the shell command the call runs

 @param files - files written into the folder before the call, which a command may read

 @returns what Pi's tool answered, and whether it recorded the command as failed
 */
async function whatPisOwnToolAnswers({
  command,
  files = {},
}: {
  readonly command: string;
  readonly files?: Readonly<Record<string, string>>;
},): Promise<PlayedCall> {
  /**
   The folder this call works in.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'pi-own-shell-input-',),);
  for (const [name, text,] of Object.entries(files,)) {
    await writeFile(
      join(folder, name,),
      text,
    );
  }
  /**
   Pi's bash tool, as Pi builds it for a session working in that folder.
   The session's own environment is left off: a real call's context carries a session, its model and the tools it may call,
   and none of those says anything about a command's standard input.
   */
  const tool = createBashToolDefinition(folder, { exposeSessionEnvironment: false, },);
  /**
   The context one call is answered with.
   The one field Pi's bash tool reads of it with that environment off is the folder the command runs in, which is the folder above.
   */
  const context = { cwd: folder, } as unknown as ExtensionToolContext;
  /**
   What the tool answered the one call.
   */
  const answered = await tool.execute(
    'call-1',
    { command, },
    undefined,
    undefined,
    context,
  );
  /**
   The first block of the answer, which is a text block for every call of the bash tool.
   */
  const first: unknown = answered.content[0];
  /**
   What that block says.
   */
  const text = (typeof first === 'object') && (first !== null)
    ? (first as { readonly text?: unknown }).text
    : undefined;
  return {
    text: (typeof text === 'string') ? text : '',
    isError: answered.isError === true,
  };
}

/**
 A program written for these tests, and for no other use: it reads its standard input, and says in its own words that there was
 nothing to read when it finds the end.

 It stands in for the editor of 2026-12-08, which said its input was not a terminal and exited; no editor runs in a test here, and
 no claim about an editor's behaviour rests on this text.
 */
const SAYS_ITS_INPUT_IS_AT_ITS_END = [
  '#!/bin/sh',
  'if read -r line; then',
  '  printf \'%s\\n\' "$line"',
  '  exit 0',
  'fi',
  'printf \'%s\\n\' \'says-its-input-is-at-its-end: nothing to read on standard input\' >&2',
  'exit 3',
  '',
].join('\n',);

await describe({
  name: '',
  children: [
    describe({
      name: 'the stand-in Pi this package runs a tool call through',
      children: [
        it({
          name: 'ends a call whose command reads its standard input to its end, where it never ended before',
          fn: async () => {
            /**
             What the play kept of the command.
             */
            const kept = await playOneShellCommand({ command: 'cat', },);

            expect(kept.isError,).toBe(false,);
            expect(kept.text,).toBe('',);
          },
        }),
        it({
          name: 'gives the command the null device as its standard input',
          fn: async () => {
            /**
             What the play kept of the command.
             */
            const kept = await playOneShellCommand({ command: 'readlink /proc/self/fd/0', },);

            expect(kept.text,).toBe('/dev/null\n',);
          },
        }),
      ],
    }),
    describe({
      name: 'Pi\'s own bash tool',
      children: [
        it({
          name: 'ends a call whose command reads its standard input to its end',
          fn: async () => {
            /**
             What Pi answered the command.
             */
            const kept = await whatPisOwnToolAnswers({ command: 'cat', },);

            expect(kept.isError,).toBe(false,);
            expect(kept.text,).toBe('(no output)',);
          },
        }),
        it({
          name: 'gives the command the null device as its standard input, which the stand-in above plays',
          fn: async () => {
            /**
             What Pi answered the command.
             */
            const kept = await whatPisOwnToolAnswers({ command: 'readlink /proc/self/fd/0', },);

            expect(kept.text,).toBe('/dev/null\n',);
          },
        }),
        it({
          name: 'carries the words of a program that finds its input at its end and fails',
          fn: async () => {
            /**
             What Pi answered the command.
             */
            const kept = await whatPisOwnToolAnswers({
              command: 'sh ./says-its-input-is-at-its-end',
              files: { 'says-its-input-is-at-its-end': SAYS_ITS_INPUT_IS_AT_ITS_END, },
            },);

            expect(kept.isError,).toBe(true,);
            expect(kept.text,).toContain('says-its-input-is-at-its-end: nothing to read on standard input',);
            expect(kept.text,).toContain('Command exited with code 3',);
          },
        }),
      ],
    }),
    describe({
      name: 'a command that feeds the program itself, which the null device does not take away',
      children: [
        it({
          name: 'reads what a pipe in the command writes',
          fn: async () => {
            /**
             What the play kept of the command.
             */
            const kept = await playOneShellCommand({ command: 'printf x | cat', },);

            expect(kept.text,).toBe('x',);
          },
        }),
        it({
          name: 'reads what a redirect names',
          fn: async () => {
            /**
             What the play kept of the command.
             */
            const kept = await playOneShellCommand({
              command: 'cat < fed-in.txt',
              files: { 'fed-in.txt': 'from a file\n', },
            },);

            expect(kept.text,).toBe('from a file\n',);
          },
        }),
        it({
          name: 'reads a here-document',
          fn: async () => {
            /**
             What the play kept of the command.
             */
            const kept = await playOneShellCommand({
              command: [
                'cat <<\'END\'',
                'a line of the document',
                'END',
              ].join('\n',),
            },);

            expect(kept.text,).toBe('a line of the document\n',);
          },
        }),
      ],
    }),
    describe({
      name: 'a command that keeps working',
      children: [
        it({
          name: 'prints after a wait and returns what it printed',
          fn: async () => {
            /**
             What the play kept of the command.
             */
            const kept = await playOneShellCommand({ command: 'sleep 0.3; printf \'printed after a wait\\n\'', },);

            expect(kept.text,).toBe('printed after a wait\n',);
          },
        }),
        it({
          name: 'returns while a program it started in the background goes on',
          fn: async () => {
            /**
             What the play kept of the command.
             */
            const kept = await playOneShellCommand({
              command: `sleep ${String(BACKGROUND_SECONDS,)} >/dev/null 2>&1 & printf 'started\\n'`,
            },);

            expect(kept.text,).toBe('started\n',);
          },
        }),
      ],
    }),
  ],
},);
