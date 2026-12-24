/**
 The command that turns a file of briefs into prompts, batch lists and held files: what it writes, what it prints, and what it
 refuses to write.

 Every folder here is a test's own under its temporary folder, and nothing here starts a run: the command writes files and names them.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type BriefsFolder,
  makeBriefsFolder,
  writeBriefsFile,
} from './a-file-of-briefs-fixture.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The path of the command, run from its source as a launcher runs it.
 */
const COMMAND_FILE = new URL('write-the-prompts-and-batches-of-a-file-of-briefs.ts', import.meta.url,).pathname;

/**
 A brief that carries every key and every value the command reads, written as a stand-in of a test's own.

 The shape is the session's, and no record of this repository decides it.
 */
const A_WHOLE_BRIEF = {
  kind: 'driver-host',
  name: 'a-round',
  branch_type: 'feat',
  title: 'A round that adds the command',
  body: '## What this is\n\nA round of a plan.\n\n## Your task\n\nOne thing: add the command, and its section.\n',
  report: 'what stood on main, with file and line; and what you did not run, and why.',
  files: ['package/a/src/a-round.ts',],
  waits_for: [],
  sized_as: 'cheapest safe change and one control',
};

/**
 The one file two briefs of the control name, which is the file that must keep two rounds apart.
 */
const A_FILE_TWO_ROUNDS_NAME = 'package/pi-shared/subagent-driver/README.md';

/**
 Runs the command in a folder of the test's own.

 @param folder - the folder whose runs folder and queue it writes into

 @param words - the words it is given

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ folder, words: [] });
 ```
 */
async function runTheCommand({
  folder,
  words,
}: {
  readonly folder: BriefsFolder;
  readonly words: readonly string[];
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
      COMMAND_FILE,
      ...words,
    ], {
      cwd: folder.path,
      env: {
        PATH: '/usr/bin',
        HOME: folder.path,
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

/**
 The words every run of this test is given, with the briefs file and the two folders of the test's own.

 @param folder - the folder the test made

 @param briefsFile - the file of briefs, when the test names one of its own

 @returns the command's words

 @example
 ```ts
 const words = wordsFor({ folder });
 ```
 */
function wordsFor({
  folder,
  briefsFile = join(folder.path, 'briefs.json',),
}: {
  readonly folder: BriefsFolder;
  readonly briefsFile?: string;
}): readonly string[] {
  return [
    `--briefs=${briefsFile}`,
    '--first-order=98',
    `--waiting-folder=${folder.waiting}`,
    `--runs-folder=${folder.runs}`,
    '--frame-for-a-driver-host-round=round-on-a-package-of-this-repository',
  ];
}

/**
 The batch list this test's brief is written as, found by the name a batch list carries rather than by a day this test types.

 @param folder - the folder the runs folder is in

 @param name - the round's name

 @returns the batch list's path, or nothing when the runs folder holds none of that name

 @example
 ```ts
 const batch = await batchFileOf({ folder, name: 'a-round' });
 ```
 */
async function batchFileOf({
  folder,
  name,
}: {
  readonly folder: BriefsFolder;
  readonly name: string;
}): Promise<{ readonly path?: string }> {
  /**
   The runs folder's entries of that round's name.
   */
  const named = (await readdir(folder.runs,)).filter(function isItsBatchList(entry,) {
    return entry.startsWith('batch-of-',) && entry.endsWith(`-${name}.json`,);
  },);
  return (named.length === 1) && (named[0] !== undefined)
    ? { path: join(folder.runs, named[0],), }
    : {};
}

await describe({
  name: 'write-the-prompts-and-batches-of-a-file-of-briefs',
  children: [
    it({
      name: 'writes the prompt, the batch list and the held file of a brief that waits on nothing, and prints its line',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [A_WHOLE_BRIEF,],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: wordsFor({ folder, }),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stderr,).toBe('',);
        /**
         The batch list the command wrote.
         */
        const batch = await batchFileOf({
          folder,
          name: 'a-round',
        },);
        expect(batch.path,).toBeDefined();
        expect(ran.stdout,).toBe([
          `a-round: prompt ${join(folder.runs, 'a-round-prompt.md',)}, batch list ${String(batch.path,)}, held at order 98 as 98-a-round`,
          'the next free order is 99',
          '',
        ].join('\n',),);
        /**
         The prompt as it was written.
         */
        const prompt = await readFile(join(folder.runs, 'a-round-prompt.md',), 'utf8',);
        expect(prompt,).toContain('# A round that adds the command',);
        expect(prompt,).toContain('branch `feat/a-round`',);
        expect(prompt,).toContain('## Your task',);
        expect(prompt,).toContain('Never generate synthetic host load',);
        /**
         The batch list as it was written, which holds the one entry that starts the round.
         */
        const listed: unknown = JSON.parse(await readFile(String(batch.path,), 'utf8',),);
        expect(listed,).toEqual([{
          name: 'a-round',
          branch: 'feat/a-round',
          prompt: 'a-round-prompt.md',
          provider: 'rate-limit-fallback',
          model: 'writer',
        },],);
        expect(await readdir(folder.waiting,),).toEqual(['98-a-round',],);
        expect(await readFile(join(folder.waiting, '98-a-round',), 'utf8',),).toBe('a-round\n',);
      },
    },),
    it({
      name: 'makes the runs folder of a computer that has started no run yet',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [A_WHOLE_BRIEF,],
        },);
        /**
         The test's folder with a runs folder nothing has made.
         */
        const fresh = { ...folder, runs: join(folder.path, 'no-runs-yet',), };
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder: fresh,
          words: wordsFor({ folder: fresh, }),
        },);
        expect(ran.stderr,).toBe('',);
        expect(ran.status,).toBe(0,);
        expect(await readFile(join(fresh.runs, 'a-round-prompt.md',), 'utf8',),).toContain('# A round that adds the command',);
        expect((await batchFileOf({
          folder: fresh,
          name: 'a-round',
        },)).path,).toBeDefined();
      },
    },),
    it({
      name: 'writes a brief that waits, prints that it is not held with the rounds it waits for, and holds nothing for it',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [{
            ...A_WHOLE_BRIEF,
            name: 'b-round',
            waits_for: ['a-round',],
          },],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: wordsFor({ folder, }),
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('written and not held: it waits for a-round',);
        expect(ran.stdout.trimEnd(),).toContain('the next free order is 98');
        expect(await readdir(folder.waiting,),).toEqual([],);
        expect(await readdir(folder.runs,),).toContain('b-round-prompt.md',);
      },
    },),
    it({
      name: 'refuses a file whose two briefs name one file and the later one does not wait for the earlier, and names both',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [
            {
              ...A_WHOLE_BRIEF,
              name: 'a-round',
              files: [A_FILE_TWO_ROUNDS_NAME,],
              waits_for: [],
            },
            {
              ...A_WHOLE_BRIEF,
              name: 'b-round',
              files: [A_FILE_TWO_ROUNDS_NAME,],
              waits_for: [],
            },
          ],
        },);
        // A held batch the session wrote before this file, which the refusal must leave where it is.
        await writeFile(join(folder.waiting, '97-a-batch-held-before',), 'a-batch-held-before\n',);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: wordsFor({ folder, }),
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toBe('',);
        expect(ran.stderr,).toBe(`${join(folder.path, 'briefs.json',)}: brief 2 (b-round) names ${A_FILE_TWO_ROUNDS_NAME}, which brief 1 (a-round) also names, and it does not wait for a-round. The later round must wait for the earlier one, so two rounds stay off one file.\n`,);
        // Nothing is written for either brief, and the queue is what it was.
        expect(await readdir(folder.runs,),).toEqual([],);
        expect(await readdir(folder.waiting,),).toEqual(['97-a-batch-held-before',],);
      },
    },),
    it({
      name: 'holds the briefs that wait on nothing at the orders after the first, and skips the ones that wait',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [
            {
              ...A_WHOLE_BRIEF,
              name: 'a-round',
              files: ['package/a/src/a-round.ts',],
            },
            {
              ...A_WHOLE_BRIEF,
              name: 'b-round',
              files: ['package/a/src/b-round.ts',],
              waits_for: ['a-round',],
            },
            {
              ...A_WHOLE_BRIEF,
              name: 'c-round',
              files: ['package/a/src/c-round.ts',],
            },
          ],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: wordsFor({ folder, }),
        },);
        expect(ran.status,).toBe(0,);
        expect((await readdir(folder.waiting,)).toSorted(),).toEqual(['98-a-round', '99-c-round',],);
        expect(ran.stdout.trimEnd()
          .split('\n',)
          .at(-1,),).toBe('the next free order is 100',);
      },
    },),
    it({
      name: 'writes nothing for a round the session already handled, and takes no order for it',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [
            {
              ...A_WHOLE_BRIEF,
              name: 'a-round',
              files: ['package/a/src/a-round.ts',],
            },
            {
              ...A_WHOLE_BRIEF,
              name: 'b-round',
              files: ['package/a/src/b-round.ts',],
            },
          ],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            ...wordsFor({ folder, }),
            '--already-handled=a-round',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('a-round: the session has already handled it, so nothing is written for it',);
        expect(await readdir(folder.runs,),).toContain('b-round-prompt.md',);
        expect(await readdir(folder.runs,),).not.toContain('a-round-prompt.md',);
        expect(await readdir(folder.waiting,),).toEqual(['98-b-round',],);
      },
    },),
    it({
      name: 'names the provider and model the caller gives in each entry',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [A_WHOLE_BRIEF,],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            ...wordsFor({ folder, }),
            '--provider=neuralwatt',
            '--model=nw-large',
          ],
        },);
        expect(ran.status,).toBe(0,);
        /**
         The batch list the command wrote.
         */
        const batch = await batchFileOf({
          folder,
          name: 'a-round',
        },);
        /**
         The one entry the batch list holds.
         */
        const [entry,] = JSON.parse(await readFile(String(batch.path,), 'utf8',),) as readonly Record<string, unknown>[];
        expect(entry,).toMatchObject({
          provider: 'neuralwatt',
          model: 'nw-large',
        },);
      },
    },),
    it({
      name: 'refuses a driver-host brief when the caller named no frame, and writes nothing of the file',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [A_WHOLE_BRIEF,],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: wordsFor({ folder, }).filter(function namesNoFrame(word,) {
            return !word.startsWith('--frame-for-a-driver-host-round=',);
          },),
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('--frame-for-a-driver-host-round is required',);
        expect(ran.stdout,).toBe('',);
        expect(await readdir(folder.runs,),).toEqual([],);
        expect(await readdir(folder.waiting,),).toEqual([],);
      },
    },),
    it({
      name: 'writes a wrapper-rented brief from the rented machine frame, and not from the frame the caller names for a driver-host brief',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [{
            ...A_WHOLE_BRIEF,
            kind: 'wrapper-rented',
          },],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            ...wordsFor({ folder, }).filter(function namesNoFrame(word,) {
              return !word.startsWith('--frame-for-a-driver-host-round=',);
            },),
            '--frame-for-a-driver-host-round=read-only-round',
          ],
        },);
        expect(ran.status,).toBe(0,);
        /**
         The prompt as it was written.
         */
        const prompt = await readFile(join(folder.runs, 'a-round-prompt.md',), 'utf8',);
        expect(prompt,).toContain('Nothing on this workstation is installed, enabled, masked, loaded or removed by you',);
        // The read-only frame's own line, which a wrapper round does not carry: a wrapper round changes the Git wrapper's crate on a
        // rented machine, so it is handed the frame of one.
        expect(prompt,).not.toContain('Start no guest and no machine',);
      },
    },),
    it({
      name: 'refuses a file the checks refuse, naming the brief and the key, and writes no prompt for any brief of it',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [
            {
              ...A_WHOLE_BRIEF,
              name: 'a-round',
              files: ['package/a/src/a-round.ts',],
            },
            {
              ...A_WHOLE_BRIEF,
              name: 'b-round',
              files: ['package/a/src/b-round.ts',],
            },
            {
              ...A_WHOLE_BRIEF,
              name: 'c-round',
              files: ['package/a/src/c-round.ts',],
            },
            {
              ...A_WHOLE_BRIEF,
              name: 'd-round',
              files: ['package/a/src/d-round.ts',],
              kind: 'wide',
            },
          ],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: wordsFor({ folder, }),
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('brief 4 (d-round) has kind "wide"',);
        expect(ran.stdout,).toBe('',);
        expect(await readdir(folder.runs,),).toEqual([],);
        expect(await readdir(folder.waiting,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a frame this package has none of, and writes nothing',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [A_WHOLE_BRIEF,],
        },);
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            ...wordsFor({ folder, }).filter(function namesNoFrame(word,) {
              return !word.startsWith('--frame-for-a-driver-host-round=',);
            },),
            '--frame-for-a-driver-host-round=a-round-of-some-other-kind',
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('--frame-for-a-driver-host-round names no frame this package has',);
        expect(await readdir(folder.runs,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a file of briefs that is not there, rather than writing anything',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: wordsFor({ folder, }),
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toBe('',);
        expect(await readdir(folder.runs,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a line that names no briefs file, no first order or no waiting folder, and prints its usage',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        /**
         What the command printed with no briefs file named.
         */
        const noBriefs = await runTheCommand({
          folder,
          words: [
            '--first-order=98',
            `--waiting-folder=${folder.waiting}`,
          ],
        },);
        expect(noBriefs.status,).toBe(1,);
        expect(noBriefs.stderr,).toContain('--briefs is required.',);
        /**
         What the command printed with no first order named.
         */
        const noOrder = await runTheCommand({
          folder,
          words: [
            `--briefs=${join(folder.path, 'briefs.json',)}`,
            `--waiting-folder=${folder.waiting}`,
          ],
        },);
        expect(noOrder.status,).toBe(1,);
        expect(noOrder.stderr,).toContain('--first-order is required.',);
        /**
         What the command printed with no waiting folder named.
         */
        const noWaitingFolder = await runTheCommand({
          folder,
          words: [
            `--briefs=${join(folder.path, 'briefs.json',)}`,
            '--first-order=98',
          ],
        },);
        expect(noWaitingFolder.status,).toBe(1,);
        expect(noWaitingFolder.stderr,).toContain('--waiting-folder is required.',);
      },
    },),
    it({
      name: 'refuses a first order that is no whole number above zero',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        await writeBriefsFile({
          path: join(folder.path, 'briefs.json',),
          briefs: [A_WHOLE_BRIEF,],
        },);
        expect((await runTheCommand({
          folder,
          words: [
            ...wordsFor({ folder, }),
            '--first-order=98.5',
          ].filter(function namesOne(word,) {
            return (!word.startsWith('--first-order=',)) || word.endsWith('=98.5',);
          },),
        },)).stderr,).toContain('--first-order must be a whole number above zero',);
      },
    },),
    it({
      name: 'prints its usage when the caller asks for it, and writes nothing',
      fn: async () => {
        await using folder = await makeBriefsFolder();
        /**
         What the command printed.
         */
        const ran = await runTheCommand({
          folder,
          words: ['--help',],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('Usage: write-the-prompts-and-batches-of-a-file-of-briefs',);
        expect(ran.stdout,).toContain('--briefs=<file>',);
      },
    },),
  ],
},);
