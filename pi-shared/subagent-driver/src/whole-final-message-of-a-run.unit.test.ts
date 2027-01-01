/**
 The whole report of a run: read out of the session file its summary names, printed with the run's own heading, and the line a run
 whose summary names no readable session answers with.

 The control the issue names is here, at the command: a run that answered a notice after its report still prints the report, not the
 one-paragraph answer that replaced it as the summary's last message. Nothing here starts or reads a real run: the runs folder is
 a throwaway folder of this test's own.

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
 How many characters a feed line keeps of one assistant message, so the report here stands past what a preview keeps.
 */
const PREVIEW_CHARACTERS = 900;

/**
 The report the fixture's run wrote before a notice came, longer than a feed line keeps of one message.
 */
const REPORT_MESSAGE = 'the work is done\n'
  + `${'x'.repeat(PREVIEW_CHARACTERS,)}\n`
  + 'and this line stands past every character a feed line keeps';

/**
 The one-paragraph answer the fixture's run gave a notice after that report, which is the summary's last message.
 */
const NOTICE_ANSWER = 'as read above and in the earlier report';

/**
 The report a run before this one wrote in the same session file, which is longer than this run's report and must not be printed.
 */
const EARLIER_RUN_REPORT = `${'y'.repeat(2 * PREVIEW_CHARACTERS,)} is another run's report`;

/**
 One message record of a session file.

 @param request - the message's role and its one text part

 @returns the record as one line of a session file

 @example
 ```ts
 const line = sessionLine({ role: 'assistant', text: 'done' },);
 ```
 */
function sessionLine({
  role,
  text,
}: {
  readonly role: string;
  readonly text: string;
},): string {
  return JSON.stringify({
    type: 'message',
    message: {
      role,
      content: [{ type: 'text', text, },],
    },
  },);
}

/**
 The session of a run that wrote its report and then answered a notice, with the fragment a kill leaves still being written.

 @returns the session's text

 @example
 ```ts
 const shown = sessionWithAReportThenANoticeAnswer();
 ```
 */
function sessionWithAReportThenANoticeAnswer(): string {
  return [
    sessionLine({
      role: 'user',
      text: 'the brief',
    },),
    sessionLine({
      role: 'assistant',
      text: REPORT_MESSAGE,
    },),
    // A notice a Pi extension sends is a custom message in the session, as `appendCustomMessageEntry` writes one, so it is no
    // prompt the driver delivered and the report stands after the last one.
    JSON.stringify({
      type: 'custom_message',
      customType: 'ad-process:notification',
      content: [{ type: 'text', text: 'the gate process ended', },],
      display: true,
    },),
    sessionLine({
      role: 'assistant',
      text: NOTICE_ANSWER,
    },),
    // A session whose writer was still going when it was read ends inside a line, and the reader leaves that fragment alone.
    '{"type":"message","message":{"role":"assistant","content":[{"type":"te',
  ].join('\n',);
}

/**
 A throwaway runs folder holding one run whose summary names the session its report is read from.

 @param request - whether the run's summary names a session file at all, and the session and last message of the run

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ namesASession: true },);
 ```
 */
async function makeFolder({
  namesASession,
  sessionText = sessionWithAReportThenANoticeAnswer(),
  lastAssistantText = NOTICE_ANSWER,
}: {
  readonly namesASession: boolean;
  readonly sessionText?: string;
  readonly lastAssistantText?: string;
},): Promise<{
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
  await writeFile(session, sessionText,);
  await writeFile(join(runFolder, 'summary.json',), JSON.stringify({
    endReason: 'idle',
    turns: 12,
    lastAssistantText,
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
      name: 'prints the whole report of the run, not the one-paragraph answer it gave a notice after it',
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
        expect(ran.stdout,).toContain('and this line stands past every character a feed line keeps',);
        expect(ran.stdout,).toContain('x'.repeat(PREVIEW_CHARACTERS,),);
        expect(ran.stdout.length,).toBeGreaterThan(PREVIEW_CHARACTERS,);
        expect(ran.stdout,).not.toContain(NOTICE_ANSWER,);
        expect(ran.stdout,).not.toContain('{"type":',);
      },
    },),
    it({
      name: 'prints the report of the run the session was resumed for, not the longer report of an earlier run in the same session',
      fn: async () => {
        /**
         The session file of a resumed run: an earlier run's prompt and longer report, then this run's prompt, report and answer.
         */
        const sessionText = [
          sessionLine({
            role: 'user',
            text: 'the brief of the earlier run',
          },),
          sessionLine({
            role: 'assistant',
            text: EARLIER_RUN_REPORT,
          },),
          sessionLine({
            role: 'user',
            text: 'the brief of this run',
          },),
          sessionLine({
            role: 'assistant',
            text: REPORT_MESSAGE,
          },),
          sessionLine({
            role: 'assistant',
            text: NOTICE_ANSWER,
          },),
          '',
        ].join('\n',);
        await using folder = await makeFolder({
          namesASession: true,
          sessionText,
          lastAssistantText: NOTICE_ANSWER,
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({ runFolder: folder.runFolder, },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('the work is done',);
        expect(ran.stdout,).not.toContain('is another run\'s report',);
        expect(ran.stdout,).not.toContain(NOTICE_ANSWER,);
      },
    },),
    it({
      name: 'prints the whole last message when the last message is the longest one of the run',
      fn: async () => {
        /**
         The session of a run whose last message is its report, with nothing after it.
         */
        const sessionText = [
          sessionLine({
            role: 'user',
            text: 'the brief',
          },),
          sessionLine({
            role: 'assistant',
            text: REPORT_MESSAGE,
          },),
          '',
        ].join('\n',);
        await using folder = await makeFolder({
          namesASession: true,
          sessionText,
          lastAssistantText: REPORT_MESSAGE,
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({ runFolder: folder.runFolder, },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('the work is done',);
        expect(ran.stdout,).toContain('and this line stands past every character a feed line keeps',);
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
