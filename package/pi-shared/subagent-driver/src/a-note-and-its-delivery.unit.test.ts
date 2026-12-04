/**
 A note sent into a run's inbox and the check that reads back whether Pi took it: a note is written under a dot name and renamed,
 a run whose feed is not there yet is refused, and the feed's own `inbox` line is what the check prints.

 The controls the issue names are here, at the commands: a note is published only once its run has a feed to be steered through, and
 a note Pi kept aside is printed as kept rather than as taken. No run is started and no Pi is asked: the run folder is a throwaway
 folder of this test's own, holding the feed lines the driver writes.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readdir,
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
 The note every test sends, whose own words are what a run reads.
 */
const A_NOTE = 'the boundary is at the third file, not the second\n';

/**
 The environment every command of this test is given: a `PATH` with a Node the command runs on, a throwaway home, and no session
 bus to join.
 */
function environmentOf(home: string,): Record<string, string> {
  return {
    PATH: [dirname(process.execPath,), '/usr/bin',].join(':',),
    HOME: home,
    DBUS_SESSION_BUS_ADDRESS: '',
  };
}

/**
 A throwaway run folder, with the feed and the inbox of a run the driver started.

 @param request - whether the run's feed stands, its inbox stands, and which notes its feed records

 @returns the folder, the run folder, the note file and how to remove them

 @example
 ```ts
 await using folder = await makeRunFolder({ feed: true, inbox: true, feedLines: [] },);
 ```
 */
async function makeRunFolder({
  feed = true,
  inbox = true,
  feedLines = [],
}: {
  readonly feed?: boolean;
  readonly inbox?: boolean;
  readonly feedLines?: readonly string[];
} = {},): Promise<{
  readonly path: string;
  readonly run: string;
  readonly noteFile: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-run-note-',),);
  /**
   The run folder, which is the folder the driver made for that run.
   */
  const run = join(path, 'pi-runs', 'a-round-1',);
  await mkdir(run, { recursive: true, },);
  if (inbox) {
    await mkdir(join(run, 'inbox',), { recursive: true, },);
  }
  if (feed) {
    await writeFile(join(run, 'feed.jsonl',), feedLines.map(function lineOf(line,) {
      return `${line}\n`;
    },)
      .join('',),);
  }
  /**
   The file holding the note.
   */
  const noteFile = join(path, 'note.txt',);
  await writeFile(noteFile, A_NOTE,);
  return {
    path,
    run,
    noteFile,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs one of this package's commands as a program.

 @param request - command to run, the words it is given and the folder it runs in

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ command: 'send-a-note-to-each-run-named.ts', words, folder },);
 ```
 */
async function runTheCommand({
  command,
  words,
  folder,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly folder: string;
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
      new URL(command, import.meta.url,).pathname,
      ...words,
    ], {
      cwd: folder,
      env: environmentOf(folder,),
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
      name: 'publishes the note under its own name, whole, and leaves no dot name behind',
      fn: async () => {
        await using folder = await makeRunFolder({},);
        /**
         What the send printed.
         */
        const sent = await runTheCommand({
          command: 'send-a-note-to-each-run-named.ts',
          words: [
            '--name=a-note.txt',
            `--text=${folder.noteFile}`,
            `--run-folder=${folder.run}`,
          ],
          folder: folder.path,
        },);
        expect(sent.status,).toBe(0,);
        expect(sent.stdout,).toContain(`PUBLISHED: ${folder.run} a-note.txt`,);
        /**
         The note's path in the inbox, which is the file a run's driver reads.
         */
        const notePath = join(folder.run, 'inbox', 'a-note.txt',);
        /**
         The note the inbox holds under its own name.
         */
        const published = await readFile(notePath, 'utf8',);
        expect(published,).toBe(A_NOTE,);
        /**
         Every entry the inbox holds, which is the note's own name and no dot name left behind.
         */
        const entries = await readdir(join(folder.run, 'inbox',),);
        expect(entries,).toEqual(['a-note.txt',],);
      },
    },),
    it({
      name: 'refuses a run whose feed is not there, because the driver refuses a run folder that already holds an entry',
      fn: async () => {
        await using folder = await makeRunFolder({ feed: false, },);
        /**
         What the send printed.
         */
        const sent = await runTheCommand({
          command: 'send-a-note-to-each-run-named.ts',
          words: [
            '--name=a-note.txt',
            `--text=${folder.noteFile}`,
            `--run-folder=${folder.run}`,
          ],
          folder: folder.path,
        },);
        expect(sent.status,).toBe(1,);
        expect(sent.stderr,).toContain('holds no feed.jsonl',);
        /**
         The inbox the refused note left as it was.
         */
        const entries = await readdir(join(folder.run, 'inbox',),);
        expect(entries,).toEqual([],);
      },
    },),
    it({
      name: 'sends to the runs that take the note and names the one that refuses it, ending non-zero',
      fn: async () => {
        await using started = await makeRunFolder({},);
        await using notStarted = await makeRunFolder({ feed: false, },);
        /**
         What the send printed.
         */
        const sent = await runTheCommand({
          command: 'send-a-note-to-each-run-named.ts',
          words: [
            '--name=a-note.txt',
            `--text=${started.noteFile}`,
            `--run-folder=${started.run}`,
            `--run-folder=${notStarted.run}`,
          ],
          folder: started.path,
        },);
        expect(sent.status,).toBe(1,);
        expect(sent.stdout,).toContain(`PUBLISHED: ${started.run} a-note.txt`,);
        expect(sent.stderr,).toContain(`${notStarted.run}: the note is not published:`,);
        /**
         The inbox of the refused run, which the note never reached.
         */
        const refusedInbox = await readdir(join(notStarted.run, 'inbox',),);
        expect(refusedInbox,).toEqual([],);
      },
    },),
    it({
      name: 'refuses a note whose name is a dot name or holds a path separator, rather than writing outside the inbox',
      fn: async () => {
        await using folder = await makeRunFolder({},);
        /**
         What the send printed for a name that is no single entry.
         */
        const dotted = await runTheCommand({
          command: 'send-a-note-to-each-run-named.ts',
          words: [
            '--name=.a-note.txt',
            `--text=${folder.noteFile}`,
            `--run-folder=${folder.run}`,
          ],
          folder: folder.path,
        },);
        expect(dotted.status,).toBe(1,);
        expect(dotted.stderr,).toContain('one entry of an inbox without a leading dot',);
        /**
         What the send printed for a name that leaves the inbox.
         */
        const climbing = await runTheCommand({
          command: 'send-a-note-to-each-run-named.ts',
          words: [
            '--name=../a-note.txt',
            `--text=${folder.noteFile}`,
            `--run-folder=${folder.run}`,
          ],
          folder: folder.path,
        },);
        expect(climbing.status,).toBe(1,);
        expect(climbing.stderr,).toContain('holds no "/"',);
        /**
         The inbox neither refused name left a file in.
         */
        const entries = await readdir(join(folder.run, 'inbox',),);
        expect(entries,).toEqual([],);
      },
    },),
    it({
      name: 'prints a note Pi took as taken and a note Pi kept aside as kept, with how the driver sent it and why it was refused',
      fn: async () => {
        await using folder = await makeRunFolder({
          feedLines: [
            JSON.stringify({
              t: 12_000,
              kind: 'inbox',
              file: 'taken.txt',
              sentAs: 'steer',
              success: true,
            },),
            JSON.stringify({
              t: 60_500,
              kind: 'inbox',
              file: 'refused.txt',
              sentAs: 'prompt',
              success: false,
              error: 'the agent is busy',
            },),
            JSON.stringify({ t: 61_000, kind: 'turn_start', },),
          ],
        },);
        /**
         What the check printed.
         */
        const checked = await runTheCommand({
          command: 'list-the-notes-a-run-was-sent-and-whether-pi-took-each.ts',
          words: [`--run-folder=${folder.run}`,],
          folder: folder.path,
        },);
        expect(checked.status,).toBe(0,);
        expect(checked.stdout,).toContain('TAKEN: taken.txt as steer after 12 s',);
        expect(checked.stdout,).toContain('KEPT: refused.txt is not taken after 61 s: the agent is busy',);
      },
    },),
    it({
      name: 'prints the note still standing in the inbox that the feed has no line for yet',
      fn: async () => {
        await using folder = await makeRunFolder({},);
        /**
         What the send printed.
         */
        const sent = await runTheCommand({
          command: 'send-a-note-to-each-run-named.ts',
          words: [
            '--name=a-note.txt',
            `--text=${folder.noteFile}`,
            `--run-folder=${folder.run}`,
          ],
          folder: folder.path,
        },);
        expect(sent.status,).toBe(0,);
        /**
         What the check printed before the driver looked at the note.
         */
        const waiting = await runTheCommand({
          command: 'list-the-notes-a-run-was-sent-and-whether-pi-took-each.ts',
          words: [`--run-folder=${folder.run}`,],
          folder: folder.path,
        },);
        expect(waiting.status,).toBe(0,);
        expect(waiting.stdout,).toContain('WAITING: a-note.txt stands in the inbox and the feed holds no line for it yet',);
        /**
         The feed's own line, written the way `src/watch-pi-run.ts` writes it once Pi took the note.
         */
        await writeFile(join(folder.run, 'feed.jsonl',), `${JSON.stringify({
          t: 3_000,
          kind: 'inbox',
          file: 'a-note.txt',
          sentAs: 'steer',
          success: true,
        },)}\n`,);
        /**
         What the check printed once the driver looked at it.
         */
        const looked = await runTheCommand({
          command: 'list-the-notes-a-run-was-sent-and-whether-pi-took-each.ts',
          words: [`--run-folder=${folder.run}`,],
          folder: folder.path,
        },);
        expect(looked.status,).toBe(0,);
        expect(looked.stdout,).toContain('TAKEN: a-note.txt as steer after 3 s',);
        expect(looked.stdout,).not.toContain('WAITING:',);
      },
    },),
    it({
      name: 'refuses a command line that names no run folder, for both commands',
      fn: async () => {
        await using folder = await makeRunFolder({},);
        /**
         What the send printed with no run named.
         */
        const sent = await runTheCommand({
          command: 'send-a-note-to-each-run-named.ts',
          words: [
            '--name=a-note.txt',
            `--text=${folder.noteFile}`,
          ],
          folder: folder.path,
        },);
        expect(sent.status,).not.toBe(0,);
        expect(sent.stderr,).toContain('--run-folder is required at least once',);
        /**
         What the check printed with no run named.
         */
        const checked = await runTheCommand({
          command: 'list-the-notes-a-run-was-sent-and-whether-pi-took-each.ts',
          words: [],
          folder: folder.path,
        },);
        expect(checked.status,).not.toBe(0,);
        expect(checked.stderr,).toContain('--run-folder is required at least once',);
      },
    },),
  ],
},);
