/**
 What a program that reads its standard error once its own input has ended meets in a `bash` call: an error at once, because the
 driver's extension puts the write end of a pipe at the call's standard error, where Pi's own spawn puts a socket both ends can read.

 The state these tests answer is the tool call of 2026-12-08 that held one run for seven hours and thirty-six minutes: the command
 started an editor, the editor reached the end of its input, put its standard error where its input had been, and read. Nothing in the
 driver, the tool or this repository's plugins ended that call, and the coordinating session's own watcher found it hours later.

 Both arms are read through Pi's own installed bash tool, one command apart: the arm behind the pipe is the call a run of this driver
 makes, and the arm without it is what a Pi that loaded none of this package's extensions does. Every control of what must still work
 is read in both arms, so a mend that broke one of them fails here rather than in a round, and the arm without the pipe is the red
 this change answers.

 @module
 */

import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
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
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  armThePipeAtACommandsStandardError,
  commandBehindThePipe,
  PIPE_AT_A_COMMANDS_STANDARD_ERROR,
  PIPE_AT_A_COMMANDS_STANDARD_ERROR_ENTRY_NAME,
  pipeAtACommandsStandardErrorArguments,
} from '../dist/final/node/index.mjs';
import { RUNS_A_SHELL_COMMAND_SCENARIO, } from './stand-in-pi-runs-a-shell-command-plays-fixture.ts';
import {
  answerOfACallRecord,
  type AnsweredBashCall,
  keptOfTheCall,
  processesUnder,
} from './what-a-bash-call-answered-fixture.ts';

//region What every test of this file reads

/**
 The stand-in Pi this package's tests start instead of a real one, which calls no model.
 */
const STAND_IN = new URL('stand-in-pi-for-tests.ts', import.meta.url,).pathname;

/**
 Milliseconds a test waits for the play's end, which is far above what this machine takes to run a shell and one program, and far
 below the bound the driver's own unit carries.
 */
const THE_PLAYS_OWN_WAIT_MILLISECONDS = 30_000;

/**
 The bound the arm without the pipe runs the stand-in program under, in seconds.

 The read it does never returns there, so this bound is what ends that arm instead of the read: it is the shortest that shows the
 wait, and the arm behind the pipe answers in tens of milliseconds (measured 2026-12-08 through Pi's own tool: 51 ms).
 */
const THE_BOUND_THE_ARM_WITHOUT_THE_PIPE_RUNS_UNDER_SECONDS = 2;

/**
 The status `timeout` leaves when its bound passed and it ended the command, which is what the arm without the pipe reports.
 */
const THE_STATUS_A_BOUND_LEAVES = 124;

/**
 The status this file's stand-in program leaves, which is its own and not the read's: a call that reports it reports the program.
 */
const THE_STATUS_THE_PROGRAM_LEAVES = 7;

/**
 The status a failing command of the controls leaves.
 */
const THE_STATUS_A_FAILING_COMMAND_LEAVES = 5;

/**
 Lines the control that writes much to both streams writes to each, which is below the lines a call keeps so that no truncation
 stands between the command and what a test reads.
 */
const LINES_ON_EACH_STREAM = 800;

/**
 Seconds the program a command starts in the background lives, so a test that returns before it ends leaves nothing running for long.
 */
const BACKGROUND_SECONDS = 2;

/**
 Milliseconds a call that is aborted is given to have started its command's programs before the abort, and to have ended their tree
 after it.
 */
const MILLISECONDS_BEFORE_THE_ABORT = 1_000;
const MILLISECONDS_AFTER_THE_ABORT = 500;

/**
 The file name this file's stand-in program is written under, which a command of every test names.
 */
const PROGRAM_FILE_NAME = 'reads-its-standard-error-once-its-input-has-ended';

/**
 The record a call ends with, which both Pi and the stand-in write.
 */
const THE_END_OF_A_CALL = 'tool_execution_end';

/**
 The record the bound stands in for when a play wrote none: a record whose type is no type at all, so nothing reads it as one Pi
 wrote.
 */
const NOTHING_ARRIVED: RecordOfPi = { type: '', };

//endregion What every test of this file reads

//region Types

/**
 One arm of a control: the same command with the pipe at its standard error, or without it.

 The arm without it is not what a run of this driver does; it is there so every control is shown to hold in the state this change
 found, not only in the state it leaves.
 */
type Arm = {
  /**
   What the arm is called in a test's name.
   */
  readonly name: string;

  /**
   Whether the command runs behind the pipe at its standard error.
   */
  readonly pipe: boolean;
};

/**
 One record Pi's protocol carries, read only for the fields these tests ask about.
 */
type RecordOfPi = Readonly<Record<string, unknown>>;

//endregion Types

/**
 The numbers one stream of a command's output carries, in the order they arrived.

 Read by splitting the merged text into lines and keeping the ones a prefix starts, which needs no pattern over the whole text.

 @param text - what Pi kept of the call, both streams merged

 @param prefix - the word each line of that stream starts with

 @returns the numbers those lines carry, in order

 @example
 ```ts
 const written = numbersOfOneStream({ text: 'out 1\nout 2\n', prefix: 'out ' });
 ```
 */
function numbersOfOneStream({ text, prefix, }: { readonly text: string; readonly prefix: string },): readonly number[] {
  return text
    .split('\n',)
    .filter(function ofThatStream(line: string,) {
      return line.startsWith(prefix,);
    },)
    .map(function numberAfterThePrefix(line: string,) {
      return Number(line.slice(prefix.length,),);
    },);
}

//region Arms

/**
 The arm a run of this driver is in: the command behind the pipe at its standard error.
 */
const BEHIND_THE_PIPE: Arm = { name: 'behind the pipe', pipe: true, };

/**
 The arm a Pi that loaded none of this package's extensions is in, which is the state this change answers.
 */
const WITHOUT_THE_PIPE: Arm = { name: 'without the pipe', pipe: false, };

/**
 Both arms every control of this file is read in.
 */
const BOTH_ARMS: readonly Arm[] = [BEHIND_THE_PIPE, WITHOUT_THE_PIPE,];

/**
 The command one arm runs, which is the pipe line and the command when the arm has one.

 @param arm - the arm

 @param command - the command a round would have written

 @returns the command the shell runs
 */
function ofAnArm({ arm, command, }: { readonly arm: Arm; readonly command: string },): string {
  return arm.pipe ? commandBehindThePipe({ command, },) : command;
}

//endregion Arms

//region The program that reads its standard error once its input has ended

/**
 A program written for these tests and for no other use. It does what Vim's `fill_input_buf` (`src/ui.c`) does at the end of its
 input and nothing else: it reads its own standard input to its end, closes descriptor 0, duplicates descriptor 2 onto it and reads
 that, and says what the read answered.

 Vim's comment there is "If reading stdin results in an error, continue reading stderr." No editor runs in a test here, and no claim
 about an editor's behaviour rests on this text.

 @returns the program's text
 */
function theProgram(): string {
  return [
    '#!/bin/sh',
    'cat >/dev/null',
    'exec 0<&2',
    'dd bs=1 count=1 of=/dev/null',
    'echo "the read after the duplicate ended with status $?" >&2',
    `exit ${String(THE_STATUS_THE_PROGRAM_LEAVES,)}`,
    '',
  ].join('\n',);
}

//endregion The program that reads its standard error once its input has ended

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
  const folder = await mkdtemp(join(scratchRoot(), 'pi-shell-standard-error-',),);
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
 Runs one command through Pi's own bash tool, in a folder of its own, which is what a round meets.

 Pi's tool is called through the installed package rather than through a stand-in, so the descriptors a command finds here are the
 ones a round's command finds, and the words it prints come back the way they reach an agent.

 @param command - the command the call runs

 @param files - the files the folder holds before the call

 @param pipe - whether the command runs behind the pipe at its standard error

 @returns what Pi answered the call
 */
async function throughPisOwnTool({
  command,
  files = {},
  pipe,
}: {
  readonly command: string;
  readonly files?: Readonly<Record<string, string>>;
  readonly pipe: boolean;
},): Promise<AnsweredBashCall> {
  /**
   The folder this call works in.
   */
  const folder = await aFolderOfItsOwn({ files, },);
  /**
   Pi's bash tool, as Pi builds it for a session working in that folder.
   The session's own environment is left off: a real call's context carries a session, its model and the tools it may call, and none
   of those says anything about a command's standard error.
   */
  const tool = createBashToolDefinition(folder, { exposeSessionEnvironment: false, },);
  /**
   The context one call is answered with, whose folder is the one above.
   */
  const context = { cwd: folder, } as unknown as ExtensionToolContext;
  /**
   What the tool answered the one call.
   */
  const answered = await tool.execute(
    'call-1',
    { command: pipe ? commandBehindThePipe({ command, },) : command, },
    undefined,
    undefined,
    context,
  );
  return keptOfTheCall(answerOfACallRecord({
    result: { content: answered.content, structuredContent: answered.structuredContent, },
    isError: answered.isError,
  },),);
}

/**
 Runs one command through Pi's own bash tool, aborts the call while it runs, and reads what the abort left under the call's folder.

 @param command - the command the call runs

 @param pipe - whether the command runs behind the pipe at its standard error

 @returns what the call answered and the processes under its folder before and after the abort
 */
async function throughPisOwnToolAndAbortIt({
  command,
  pipe,
}: {
  readonly command: string;
  readonly pipe: boolean;
},): Promise<{
  readonly answered: string;
  readonly before: readonly string[];
  readonly after: readonly string[];
}> {
  /**
   The folder this call works in.
   */
  const folder = await aFolderOfItsOwn({},);
  /**
   Pi's bash tool, as Pi builds it for a session working in that folder.
   */
  const tool = createBashToolDefinition(folder, { exposeSessionEnvironment: false, },);
  /**
   The call's own abort, which is what a round's Esc or its deadline reaches.
   */
  const abort = new AbortController();
  /**
   The call, whose answer this reads once the abort has reached it.
   */
  const settled = answerOfAnAbortedCall({
    call: tool.execute(
      'call-1',
      { command: pipe ? commandBehindThePipe({ command, },) : command, },
      abort.signal,
      undefined,
      { cwd: folder, } as unknown as ExtensionToolContext,
    ),
  },);
  await wait(MILLISECONDS_BEFORE_THE_ABORT,);
  /**
   The processes of the command's tree as the abort reaches them, which shows the scan can see one at all.
   */
  const before = await processesUnder({ folder, },);
  abort.abort();
  /**
   What the call answered once it was aborted.
   */
  const answered = await settled;
  await wait(MILLISECONDS_AFTER_THE_ABORT,);
  return {
    answered,
    before,
    after: await processesUnder({ folder, },),
  };
}

//endregion Pi's own bash tool

/**
 Reads what a call answered, or why it was refused, as one text: an abort rejects the call rather than answering it.

 @param call - the call's own promise

 @returns the text of the answer, or the words of the refusal

 @example
 ```ts
 const answered = await answerOfAnAbortedCall({ call: tool.execute('call-1', { command: 'sleep 30', }, signal, undefined, context), });
 ```
 */
async function answerOfAnAbortedCall({ call, }: { readonly call: Promise<{ readonly content: readonly unknown[]; }> },): Promise<string> {
  try {
    /**
     What the call answered, whose blocks this joins as an agent reads them.
     */
    const answered = await call;
    return answered.content
      .map(function textOfOneBlock(block: unknown,) {
        const { type, text, }: {
          readonly type?: unknown;
          readonly text?: unknown;
        } = (((typeof block) === 'object') && (block !== null))
          ? block
          : {};
        const isText = (type === 'text');
        const holdsWords = ((typeof text) === 'string');
        return (isText && holdsWords)
          ? text
          : '';
      },)
      .join('',);
  }
  catch (error) {
    // A call the abort reached rejects with the words Pi gives it, which is what a run's feed carries.
    return caughtValueText(error,);
  }
}

//region The stand-in Pi this package runs a tool call through

/**
 Plays one `bash` call of this package's stand-in Pi, in a folder of its own, with the command a test names.

 The stand-in is started as the driver starts it: a child process speaking Pi's protocol on its standard input and output. The test
 ends its standard input as soon as the prompt is written, so nothing of this process can feed the command, and the play returns only
 what the command itself found.

 @param command - the command the call runs

 @returns the words the call kept and whether Pi recorded it as failed

 @throws Error when the play wrote no end within `THE_PLAYS_OWN_WAIT_MILLISECONDS`
 */
async function playOneShellCommand({ command, }: { readonly command: string },): Promise<{
  readonly text: string;
  readonly isError: boolean;
}> {
  /**
   The folder this play works in.
   */
  const folder = await aFolderOfItsOwn({ files: { [PROGRAM_FILE_NAME]: theProgram(), }, },);
  /**
   The stand-in's Pi.
   */
  const standIn: ChildProcess = spawn(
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
   The record the call ends with, which arrives once however long the command runs.
   */
  const arrival = Promise.withResolvers<RecordOfPi>();
  /**
   The part of the standard output that is not a whole record yet, which the next chunk completes.
   */
  const unread = { text: '', };
  standIn.stdout
    ?.setEncoding('utf8',);
  standIn.stdout
    ?.on(
    'data',
    function keepRecords(chunk: string,) {
      unread.text += chunk;
      for (const line of unread.text.split('\n',)) {
        if (line === '') {
          continue;
        }
        /**
         One record the stand-in wrote.
         */
        const record = JSON.parse(line,) as RecordOfPi;
        if (record.type === THE_END_OF_A_CALL) {
          arrival.resolve(record,);
        }
      }
      unread.text = '';
    },
    );
  standIn.stdin
    ?.end(`${JSON.stringify({ type: 'prompt', id: 'prompt-1', message: 'go', },)}\n`,);
  /**
   What the call ended with, or the bound this test names instead.
   */
  const ended = await Promise.race([
    arrival.promise,
    wait(THE_PLAYS_OWN_WAIT_MILLISECONDS,)
      .then(function gaveUp() {
        return NOTHING_ARRIVED;
      },),
  ],);
  standIn.kill('SIGKILL',);
  if (ended === NOTHING_ARRIVED) {
    throw new Error(
      `the stand-in Pi's bash call never ended within ${String(THE_PLAYS_OWN_WAIT_MILLISECONDS,)} ms`,
    );
  }
  return keptOfTheCall(answerOfACallRecord({ result: ended.result, isError: ended.isError, },),);
}

//endregion The stand-in Pi this package runs a tool call through

//region The arming

/**
 A stand-in for Pi's extension API, which records the handlers an extension registers rather than running them.

 @returns the API to hand an extension, and the `tool_call` handlers it registered
 */
function anExtensionApiThatRecordsWhatIsRegistered(): {
  readonly pi: ExtensionAPI;
  readonly toolCallHandlers: readonly ((event: unknown,) => unknown)[];
} {
  /**
   Every handler the extension registers on `tool_call`.
   */
  const toolCallHandlers: ((event: unknown,) => unknown)[] = [];
  /**
   The API, whose only method this file needs is `on`.
   */
  const pi = {
    on(event: string, handler: (event: unknown,) => unknown,) {
      if (event === 'tool_call') {
        toolCallHandlers.push(handler,);
      }
    },
  } as unknown as ExtensionAPI;
  return { pi, toolCallHandlers, };
}

//endregion The arming

//region The controls of one arm

/**
 The controls every arm of this file is read through: what a call must still do, whichever state it is in.

 @param arm - the arm, which says whether the command runs behind the pipe

 @returns one test per control

 @example
 ```ts
 const controls = controlsOfOneArm({ arm: BEHIND_THE_PIPE, });
 ```
 */
function controlsOfOneArm({ arm, }: { readonly arm: Arm },) {
  return [
    it({
      name: 'is the write end of a pipe at the command\'s standard error, where the arm without the pipe is a socket',
      fn: async () => {
        /**
         What the command finds at its own standard error.
         */
        const kept = await throughPisOwnTool({ command: 'readlink /proc/self/fd/2', pipe: arm.pipe, },);
        expect(kept.text.startsWith(arm.pipe ? 'pipe:' : 'socket:'),).toBe(true,);
      },
    }),
    it({
      name: 'gives the command the null device as its standard input',
      fn: async () => {
        /**
         What the command finds at its own standard input.
         */
        const kept = await throughPisOwnTool({ command: 'readlink /proc/self/fd/0', pipe: arm.pipe, },);
        expect(kept.text,).toBe('/dev/null\n',);
      },
    }),
    it({
      name: 'carries the words a command writes to its standard error',
      fn: async () => {
        /**
         What Pi answered a command that writes one line to its standard error.
         */
        const kept = await throughPisOwnTool({ command: 'echo words-on-standard-error >&2', pipe: arm.pipe, },);
        expect(kept.isError,).toBe(false,);
        expect(kept.text,).toBe('words-on-standard-error\n',);
      },
    }),
    it({
      name: 'keeps each stream\'s own order when a command writes much to both',
      fn: async () => {
        /**
         What Pi answered a command that writes lines to both streams in turn.
         */
        const kept = await throughPisOwnTool({
          command: `for i in $(seq 1 ${String(LINES_ON_EACH_STREAM,)}); do echo "out $i"; echo "err $i" >&2; done`,
          pipe: arm.pipe,
        },);
        /**
         Every number this command was told to write, in the order it was told to write them.
         */
        const written = Array.from({ length: LINES_ON_EACH_STREAM, },)
          .map(function counted(_unused, index,) {
            return index + 1;
          },);
        expect(numbersOfOneStream({ text: kept.text, prefix: 'out ' }),).toEqual(written,);
        expect(numbersOfOneStream({ text: kept.text, prefix: 'err ' }),).toEqual(written,);
      },
      timeout: 60_000,
    }),
    it({
      name: 'reports the status a failing command leaves',
      fn: async () => {
        /**
         What Pi answered a command that says why and leaves a status of its own.
         */
        const kept = await throughPisOwnTool({
          command: `echo why-it-failed >&2; exit ${String(THE_STATUS_A_FAILING_COMMAND_LEAVES,)}`,
          pipe: arm.pipe,
        },);
        expect(kept.isError,).toBe(true,);
        expect(kept.exitCode,).toEqual({ held: true, value: THE_STATUS_A_FAILING_COMMAND_LEAVES, },);
        expect(kept.text,).toContain(`Command exited with code ${String(THE_STATUS_A_FAILING_COMMAND_LEAVES,)}`,);
      },
    }),
    it({
      name: 'reads a here-document',
      fn: async () => {
        /**
         What Pi answered a command that reads a here-document.
         */
        const kept = await throughPisOwnTool({
          command: [
            'cat <<\'END\'',
            'a line of the document',
            'END',
          ].join('\n',),
          pipe: arm.pipe,
        },);
        expect(kept.text,).toBe('a line of the document\n',);
      },
    }),
    it({
      name: 'reads what a pipe in the command writes',
      fn: async () => {
        /**
         What Pi answered a command that feeds its program from a pipe of its own.
         */
        const kept = await throughPisOwnTool({ command: 'printf x | cat', pipe: arm.pipe, },);
        expect(kept.text,).toBe('x',);
      },
    }),
    it({
      name: 'returns while a program it started in the background goes on',
      fn: async () => {
        /**
         What Pi answered a command that starts a program in the background and returns.
         */
        const kept = await throughPisOwnTool({
          command: `sleep ${String(BACKGROUND_SECONDS,)} >/dev/null 2>&1 & echo started`,
          pipe: arm.pipe,
        },);
        expect(kept.text,).toBe('started\n',);
      },
    }),
    it({
      name: 'leaves no process of the command\'s tree behind when the call is aborted',
      fn: async () => {
        /**
         What the aborted call left, and what its tree held before the abort.
         */
        const { answered, before, after, } = await throughPisOwnToolAndAbortIt({ command: 'sleep 30', pipe: arm.pipe, },);
        expect(before.length,).toBeGreaterThan(0,);
        expect(after,).toEqual([],);
        expect(answered,).toContain('Command aborted',);
      },
      timeout: 60_000,
    }),
  ];
}

//endregion The controls of one arm

await describe({
  name: '',
  children: [
    describe({
      name: armThePipeAtACommandsStandardError.name,
      children: [
        it({
          name: 'puts the pipe in front of a bash call\'s command, in the object the tool is then run with',
          fn: async () => {
            /**
             The API the extension arms, and the handlers it left there.
             */
            const { pi, toolCallHandlers, } = anExtensionApiThatRecordsWhatIsRegistered();
            armThePipeAtACommandsStandardError({ pi, },);
            /**
             The call's arguments, which Pi hands a handler as the object the tool is run with.
             */
            const input: Record<string, unknown> = { command: 'cat', };
            for (const handler of toolCallHandlers) {
              handler({ toolName: 'bash', input, },);
            }
            expect(toolCallHandlers.length,).toBe(1,);
            expect(input.command,).toBe(`${PIPE_AT_A_COMMANDS_STANDARD_ERROR}\ncat`,);
          },
        }),
        it({
          name: 'leaves a call of another tool as it stands',
          fn: async () => {
            /**
             The API the extension arms, and the handlers it left there.
             */
            const { pi, toolCallHandlers, } = anExtensionApiThatRecordsWhatIsRegistered();
            armThePipeAtACommandsStandardError({ pi, },);
            /**
             The arguments of a call that is not a shell command.
             */
            const input: Record<string, unknown> = { command: 'cat', };
            for (const handler of toolCallHandlers) {
              handler({ toolName: 'edit', input, },);
            }
            expect(input.command,).toBe('cat',);
          },
        }),
        it({
          name: 'leaves a command that is not a string as it stands, rather than writing words no shell has',
          fn: async () => {
            /**
             The API the extension arms, and the handlers it left there.
             */
            const { pi, toolCallHandlers, } = anExtensionApiThatRecordsWhatIsRegistered();
            armThePipeAtACommandsStandardError({ pi, },);
            /**
             The arguments of a bash call whose command never reached a shell, which Pi's own validation refuses first.
             */
            const input: Record<string, unknown> = { command: 4, };
            for (const handler of toolCallHandlers) {
              handler({ toolName: 'bash', input, },);
            }
            expect(input.command,).toBe(4,);
          },
        }),
      ],
    }),
    describe({
      name: commandBehindThePipe.name,
      children: [
        it({
          name: 'is the pipe line and then the command, as the shell reads them',
          fn: async () => {
            expect(commandBehindThePipe({ command: 'echo hi', },),).toBe(
              `${PIPE_AT_A_COMMANDS_STANDARD_ERROR}\necho hi`,
            );
          },
        }),
      ],
    }),
    describe({
      name: pipeAtACommandsStandardErrorArguments.name,
      children: [
        it({
          name: 'names the entry Pi loads, beside the driver\'s own',
          fn: async () => {
            /**
             The words one run's Pi is started with.
             */
            const words = await pipeAtACommandsStandardErrorArguments({ folder: import.meta.dirname, },);
            expect(words[0],).toBe('--extension',);
            expect(words[1],).toContain(PIPE_AT_A_COMMANDS_STANDARD_ERROR_ENTRY_NAME,);
          },
        }),
      ],
    }),
    describe({
      name: 'Pi\'s own bash tool, behind the pipe',
      children: [
        it({
          name: 'ends a call whose program reads its standard error once its input has ended, with the read\'s error in the result',
          fn: async () => {
            /**
             What Pi answered the program behind the pipe.
             */
            const kept = await throughPisOwnTool({
              command: `sh ./${PROGRAM_FILE_NAME}`,
              files: { [PROGRAM_FILE_NAME]: theProgram(), },
              pipe: true,
            },);
            expect(kept.isError,).toBe(true,);
            expect(kept.text,).toContain('Bad file descriptor',);
            expect(kept.text,).toContain('the read after the duplicate ended with status 1',);
          },
        }),
        it({
          name: 'reports the status the program itself left, not the read\'s',
          fn: async () => {
            /**
             What Pi answered the program behind the pipe.
             */
            const kept = await throughPisOwnTool({
              command: `sh ./${PROGRAM_FILE_NAME}`,
              files: { [PROGRAM_FILE_NAME]: theProgram(), },
              pipe: true,
            },);
            expect(kept.exitCode,).toEqual({ held: true, value: THE_STATUS_THE_PROGRAM_LEAVES, },);
            expect(kept.text,).toContain(`Command exited with code ${String(THE_STATUS_THE_PROGRAM_LEAVES,)}`,);
          },
        }),
        it({
          name: 'ends a read of that standard error at once, which is what a program that puts it where its input was does',
          fn: async () => {
            /**
             What a command that reads its own standard error answers behind the pipe.
             */
            const kept = await throughPisOwnTool({ command: 'cat <&2', pipe: true, },);
            expect(kept.isError,).toBe(true,);
            expect(kept.text,).toContain('Bad file descriptor',);
          },
        }),
      ],
    }),
    describe({
      name: 'Pi\'s own bash tool, without the pipe',
      children: [
        it({
          name: 'does not end that call within the bound, which is the state this change answers',
          fn: async () => {
            /**
             What Pi answered the same program without the pipe, under a bound that ends it because the read never does.
             */
            const kept = await throughPisOwnTool({
              command: `timeout ${String(THE_BOUND_THE_ARM_WITHOUT_THE_PIPE_RUNS_UNDER_SECONDS,)} sh ./${PROGRAM_FILE_NAME}`,
              files: { [PROGRAM_FILE_NAME]: theProgram(), },
              pipe: false,
            },);
            expect(kept.exitCode,).toEqual({ held: true, value: THE_STATUS_A_BOUND_LEAVES, },);
            expect(kept.text,).not.toContain('Bad file descriptor',);
          },
          timeout: 60_000,
        }),
      ],
    }),
    describe({
      name: 'the stand-in Pi this package runs a tool call through',
      children: [
        it({
          name: 'ends a call whose program reads its standard error once its input has ended',
          fn: async () => {
            /**
             What the play kept of the program.
             */
            const kept = await playOneShellCommand({ command: `sh ./${PROGRAM_FILE_NAME}`, },);
            expect(kept.isError,).toBe(true,);
          },
        }),
      ],
    }),
    describe({
      name: 'what must still work',
      children: [
        describe({
          name: BEHIND_THE_PIPE.name,
          children: controlsOfOneArm({ arm: BEHIND_THE_PIPE, }),
        }),
        describe({
          name: WITHOUT_THE_PIPE.name,
          children: controlsOfOneArm({ arm: WITHOUT_THE_PIPE, }),
        }),
      ],
    }),
  ],
},);
