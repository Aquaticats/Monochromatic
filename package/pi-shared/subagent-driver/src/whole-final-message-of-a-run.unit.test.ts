/**
 The whole final message of a run: read out of the session file its summary names, printed with the run's own heading, and the
 line a run whose summary names no readable session answers with.

 The control the issue names is here, at the command: a message longer than the 900 characters a summary keeps is printed whole,
 which is what a session reading a round's report needs and what the summary cannot give it. Nothing here starts or reads a real
 run: the runs folder is a throwaway folder of this test's own.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 How many characters the summary keeps of a last message, which is what makes a report longer than the summary can hold.
 */
const SUMMARY_MESSAGE_CHARACTERS = 900;

/**
 The last assistant message the fixture's run ended with, which is longer than the summary's own copy of it.
 */
const WHOLE_MESSAGE = 'the work is done\n'
  + `${'x'.repeat(SUMMARY_MESSAGE_CHARACTERS,)}\n`
  + 'and this line stands past every character the summary kept';

/**
 The assistant message the fixture's session holds before the last one, which a whole reading must not print.
 */
const EARLIER_MESSAGE = 'this is the first turn and it is not the report';

/**
 A throwaway runs folder holding one run whose summary names the session its whole message is read from.

 @param request - whether the run's summary names a session file at all

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ namesASession: true },);
 ```
 */
async function makeFolder({ namesASession, }: {
  readonly namesASession: boolean;
}): Promise<{
  readonly path: string;
  readonly runFolder: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-whole-message-',),);
  /**
   The run folder the summary is written into.
   */
  const runFolder = join(path, 'runs', 'a-round-1',);
  /**
   The session file the summary names, which stands outside the run folder the way Pi leaves it.
   */
  const session = join(path, 'sessions', 'a-round-1.jsonl',);
  await Promise.all([
    mkdir(runFolder, { recursive: true, },),
    mkdir(dirname(session,), { recursive: true, },),
  ],);
  await writeFile(session, [
    JSON.stringify({
      type: 'message',
      message: {
        role: 'assistant',
        content: [{ type: 'text', text: EARLIER_MESSAGE, },],
      },
    },),
    JSON.stringify({
      type: 'message',
      message: {
        role: 'assistant',
        content: [{ type: 'text', text: WHOLE_MESSAGE, },],
      },
    },),
    // A session whose writer was still going when it was read ends inside a line, and the reader leaves that fragment alone.
    '{"type":"message","message":{"role":"assistant","content":[{"type":"te',
  ].join('\n',),);
  await writeFile(join(runFolder, 'summary.json',), JSON.stringify({
    endReason: 'idle',
    turns: 12,
    lastAssistantText: `${WHOLE_MESSAGE.slice(
      0,
      SUMMARY_MESSAGE_CHARACTERS,
    )}...`,
    sessionStats: namesASession ? { sessionFile: session, } : {},
  },),);
  return {
    path,
    runFolder,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the command as a program.

 @param request - folder the run stands in, and the options the command is given

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ folder, },);
 ```
 */
async function runTheCommand({
  runFolder,
  words = [`--run-folder=${runFolder}`,],
}: {
  readonly runFolder: string;
  readonly words?: readonly string[];
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('print-the-whole-final-message-of-a-run.ts', import.meta.url,).pathname,
      ...words,
    ], {
      cwd: dirname(runFolder,),
      env: {
        PATH: [dirname(process.execPath,), '/usr/bin',].join(':',),
        HOME: dirname(runFolder,),
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: 60_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

await describe({
  name: '',
  children: [
    it({
      name: 'prints the whole last message of the session its summary names, past the 900 characters the summary keeps',
      fn: async () => {
        await using folder = await makeFolder({ namesASession: true, },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({ runFolder: folder.runFolder, },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('=== ',);
        expect(ran.stdout,).toContain('a-round-1: idle, 12 turns',);
        expect(ran.stdout,).toContain('the work is done',);
        expect(ran.stdout,).toContain('and this line stands past every character the summary kept',);
        expect(ran.stdout,).toContain('x'.repeat(SUMMARY_MESSAGE_CHARACTERS,),);
        expect(ran.stdout.length,).toBeGreaterThan(SUMMARY_MESSAGE_CHARACTERS,);
        expect(ran.stdout,).not.toContain(EARLIER_MESSAGE,);
        expect(ran.stdout,).not.toContain('{"type":',);
      },
    },),
    it({
      name: 'says which run names no session and ends non-zero, rather than printing nothing',
      fn: async () => {
        await using folder = await makeFolder({ namesASession: false, },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({ runFolder: folder.runFolder, },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toBe('',);
        expect(ran.stderr,).toContain('names no session file',);
        expect(ran.stderr,).toContain('a-round-1',);
      },
    },),
    it({
      name: 'refuses a run folder whose summary is not there, naming the folder',
      fn: async () => {
        await using folder = await makeFolder({ namesASession: true, },);
        /**
         What the command printed for a folder no summary stands in.
         */
        const ran = await runTheCommand({
          runFolder: folder.runFolder,
          words: [`--run-folder=${join(dirname(folder.runFolder,), 'no-such-run',)}`,],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('no summary.json',);
        expect(ran.stderr,).toContain('no-such-run',);
      },
    },),
    it({
      name: 'reads the newest finished run of an agent named through the runs folder',
      fn: async () => {
        await using folder = await makeFolder({ namesASession: true, },);
        /**
         What the command printed, naming the round instead of its folder.
         */
        const ran = await runTheCommand({
          runFolder: folder.runFolder,
          words: [
            '--agent=a-round',
            `--runs-folder=${dirname(folder.runFolder,)}`,
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('a-round-1: idle, 12 turns',);
        expect(ran.stdout,).toContain('the work is done',);
      },
    },),
    it({
      name: 'names an agent no run of which finished, and ends non-zero',
      fn: async () => {
        await using folder = await makeFolder({ namesASession: true, },);
        /**
         What the command printed for a round no run folder of is there.
         */
        const ran = await runTheCommand({
          runFolder: folder.runFolder,
          words: [
            '--agent=never-run',
            `--runs-folder=${dirname(folder.runFolder,)}`,
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('never-run: no finished run in',);
      },
    },),
    it({
      name: 'names a summary that is not a JSON object, because the session it would name cannot be read from it',
      fn: async () => {
        await using folder = await makeFolder({ namesASession: true, },);
        /**
         The summary a tool other than the driver wrote, which is no JSON object at all.
         */
        await writeFile(join(folder.runFolder, 'summary.json',), 'not json',);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({ runFolder: folder.runFolder, },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stderr,).toContain('is not valid JSON',);
      },
    },),
    it({
      name: 'says a session that holds no assistant message ended with none to read',
      fn: async () => {
        await using folder = await makeFolder({ namesASession: true, },);
        /**
         The summary, which names the session file this test rewrites.
         */
        const summary = JSON.parse(await readFile(join(folder.runFolder, 'summary.json',), 'utf8',),) as {
          sessionStats: { sessionFile: string }
        };
        /**
         The session file Pi wrote, holding only its own start-up record and no message.
         */
        await writeFile(summary.sessionStats.sessionFile, `${JSON.stringify({ type: 'session', version: 1, },)}\n`,);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({ runFolder: folder.runFolder, },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('holds no assistant message',);
      },
    },),
    it({
      name: 'refuses a command line that names no run at all',
      fn: async () => {
        await using folder = await makeFolder({ namesASession: true, },);
        /**
         What the command printed with nothing to read.
         */
        const ran = await runTheCommand({
          runFolder: folder.runFolder,
          words: [],
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stderr,).toContain('--run-folder or --agent is required at least once',);
      },
    },),
  ],
},);
