/**
 A runs folder that is not there, which is what a computer that has started no run looks like, reads as an empty one: no run, no
 prompt and no batch list. Only "does not exist" is read so, and every reader is also shown a plain file standing where the folder
 goes, which it must still say.

 The commands are run as programs, each once with an empty runs folder and once with none, and must answer the same both times.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  batchFileOf,
  endedRunsSince,
  finishedPiRunsIn,
  finishedTurnsIn,
  firstAnswersOfRunsStartedSince,
  latestRunFolderOf,
  newestRunsIn,
  ownEntriesIn,
  summariesInWindow,
  theRunFolderOfTheNumberAStartReads,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The longest one command may take before it is killed and read as failed.
 */
const COMMAND_BOUND_MILLISECONDS = 60_000;

/**
 A throwaway folder holding a path no folder stands at, an empty runs folder, a plain file, and a `git` that answers nothing.

 @returns the folder and its paths, with how to remove them

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly missing: string;
  readonly empty: string;
  readonly file: string;
  readonly bins: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-missing-runs-folder-',
  ),);
  /**
   The folder of stand-in programs.
   */
  const bins = join(
    path,
    'bins',
  );
  /**
   The empty runs folder.
   */
  const empty = join(
    path,
    'empty-runs',
  );
  /**
   The plain file where a runs folder could be named.
   */
  const file = join(
    path,
    'a-file',
  );
  await Promise.all([
    mkdir(bins,),
    mkdir(empty,),
    // What makes this folder a checkout, which the commands that ask git look for from the folder they are started in.
    mkdir(join(
      path,
      '.git',
    ),),
    writeFile(
      file,
      'no folder',
    ),
  ],);
  /**
   The stand-in git, which answers every question with nothing.
   */
  const git = join(
    bins,
    'git',
  );
  await writeFile(
    git,
    '#!/usr/bin/env bash\nexit 0\n',
  );
  await chmod(
    git,
    0o700,
  );
  await writeFile(
    join(
      path,
      'note.md',
    ),
    'a note',
  );
  return {
    path,
    missing: join(
      path,
      'no-runs-yet',
    ),
    empty,
    file,
    bins,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Takes the runs folder's own path out of what a command printed, so what two runs printed can be compared.

 @param request - what was printed, and the runs folder's path

 @returns the printed text with the path named, or empty text when nothing was printed

 @example
 ```ts
 const text = masked({ printed: '/runs is empty', runsFolder: '/runs', },);
 ```
 */
function masked({
  printed,
  runsFolder,
}: {
  readonly printed: unknown;
  readonly runsFolder: string;
},): string {
  return ((typeof printed) === 'string') ? printed.replaceAll(
    runsFolder,
    '<runs folder>',
  ) : '';
}

/**
 Runs one command of this package and keeps what it answered, with the runs folder's path masked so two runs can be compared.

 @param request - the folder it runs in, the command's file, its words, and the runs folder it is given

 @returns the status and both streams

 @example
 ```ts
 const ran = await runCommandOf({ folder, command: 'a.ts', words: [], runsFolder: folder.missing, },);
 ```
 */
async function runCommandOf({
  folder,
  command,
  words,
  runsFolder,
}: {
  readonly folder: {
    readonly path: string;
    readonly bins: string;
  };
  readonly command: string;
  readonly words: readonly string[];
  readonly runsFolder: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(
      process.execPath,
      [
        new URL(
          command,
          import.meta.url,
        ).pathname,
        ...words,
        `--runs-folder=${runsFolder}`,
      ],
      {
        cwd: folder.path,
        env: {
          PATH: [
            folder.bins,
            dirname(process.execPath,),
            '/usr/bin',
          ].join(delimiter,),
          HOME: folder.path,
          DBUS_SESSION_BUS_ADDRESS: '',
        },
        encoding: 'utf8',
        timeout: COMMAND_BOUND_MILLISECONDS,
      },
    );
    return {
      status: 0,
      stdout: masked({
        printed: done.stdout,
        runsFolder,
      },),
      stderr: masked({
        printed: done.stderr,
        runsFolder,
      },),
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
      status: ((typeof failure.code) === 'number') ? failure.code : (-1),
      stdout: masked({
        printed: failure.stdout,
        runsFolder,
      },),
      stderr: masked({
        printed: failure.stderr,
        runsFolder,
      },),
    };
  }
}

/**
 Reads what a read threw.

 @param read - the read that is expected to throw

 @returns what it threw, or nothing when it answered

 @example
 ```ts
 const caught = await caughtFrom(async function read() { await latestRunFolderOf(request,); },);
 ```
 */
async function caughtFrom(read: () => Promise<unknown>,): Promise<unknown> {
  try {
    await read();
    return undefined;
  }
  catch (error) {
    return error;
  }
}

/**
 Every reader of the runs folder that answers a value, with what an empty runs folder answers.
 */
const READERS: readonly {
  readonly name: string;
  readonly read: (runsFolder: string) => Promise<unknown>;
  readonly answerOfEmpty: (answer: unknown, runsFolder: string) => void;
}[] = [
  {
    name: theRunFolderOfTheNumberAStartReads.name,
    read: async function read(runsFolder,) {
      return await theRunFolderOfTheNumberAStartReads({
        runsFolder,
        runName: 'copy-route',
      },);
    },
    answerOfEmpty: function numberOne(
      answer,
      runsFolder,
    ) {
      expect(answer,).toBe(join(
        runsFolder,
        'copy-route-1',
      ),);
    },
  },
  {
    name: latestRunFolderOf.name,
    read: async function read(runsFolder,) {
      return await latestRunFolderOf({
        runsFolder,
        runName: 'copy-route',
      },);
    },
    answerOfEmpty: function noRunFolder(answer,) {
      expect(typeof answer,).toBe('symbol',);
    },
  },
  ...[
    {
      name: finishedPiRunsIn.name,
      read: async function read(runsFolder: string,) {
        return await finishedPiRunsIn({ runsFolder, },);
      },
    },
    {
      name: finishedTurnsIn.name,
      read: async function read(runsFolder: string,) {
        return await finishedTurnsIn({ runsFolder, },);
      },
    },
    {
      name: newestRunsIn.name,
      read: async function read(runsFolder: string,) {
        return await newestRunsIn({ runsFolder, },);
      },
    },
    {
      name: endedRunsSince.name,
      read: async function read(runsFolder: string,) {
        return await endedRunsSince({
          runsFolder,
          since: 0,
        },);
      },
    },
    {
      name: summariesInWindow.name,
      read: async function read(runsFolder: string,) {
        return await summariesInWindow({
          runsFolder,
          nowSeconds: 1,
          windowSeconds: 1,
        },);
      },
    },
  ].map(function answeringNone(reader,) {
    return {
      ...reader,
      answerOfEmpty: function none(answer: unknown,) {
        expect(answer,).toEqual([],);
      },
    };
  },),
  {
    name: ownEntriesIn.name,
    read: async function read(runsFolder,) {
      return await ownEntriesIn({ runsFolder, },);
    },
    answerOfEmpty: function noEntry(answer,) {
      expect((answer as ReadonlyMap<string, unknown>).size,).toBe(0,);
    },
  },
  {
    name: firstAnswersOfRunsStartedSince.name,
    read: async function read(runsFolder,) {
      return await firstAnswersOfRunsStartedSince({
        runsFolder,
        since: 0,
        now: Date.now,
      },);
    },
    answerOfEmpty: function noRun(answer,) {
      expect(answer,).toEqual({
        runs: [],
        leftOut: [],
      },);
    },
  },
];

/**
 Every command that reads the runs folder through a reader of its own, with the words it is given here.
 */
const COMMANDS: readonly {
  readonly command: string;
  readonly words: (folder: { readonly path: string }) => readonly string[];
}[] = [
  {
    command: 'list-unmerged-branches-of-finished-rounds.ts',
    words: function words(folder,) {
      return [`--checkout-folder=${folder.path}`,];
    },
  },
  {
    command: 'hold-a-batch-until-every-named-round-has-merged.ts',
    words: function words(folder,) {
      return [
        '--order=98',
        '--batch=a-batch',
        '--round=a-round',
        `--waiting-folder=${join(folder.path, 'waiting',)}`,
        '--bound-seconds=1',
        '--period-seconds=1',
      ];
    },
  },
  ...[
    'merged:a-round',
    'ended-count:1:a-round',
  ].map(function waitingFor(item,) {
    return {
      command: 'wait-for-the-rounds-a-session-acts-on.ts',
      words: function words() {
        return [
          `--item=${item}`,
          '--bound-seconds=1',
          '--period-seconds=1',
        ];
      },
    };
  },),
  {
    command: 'resume-one-ended-round-with-a-note-from-the-session.ts',
    words: function words(folder,) {
      return [
        '--round=a-round',
        `--note=${join(folder.path, 'note.md',)}`,
        '--slug=a-note',
        `--batch-file=${join(folder.path, 'batch-of-a-note.json',)}`,
      ];
    },
  },
];

await describe({
  name: 'a runs folder that is not there',
  children: [
    ...READERS.map(function ofReader({
      name,
      read,
      answerOfEmpty,
    },) {
      return describe({
        name,
        children: [
          it({
            name: 'answers as for an empty runs folder',
            fn: async () => {
              await using folder = await makeFolder();
              answerOfEmpty(
                await read(folder.empty,),
                folder.empty,
              );
              answerOfEmpty(
                await read(folder.missing,),
                folder.missing,
              );
            },
          },),
          it({
            name: 'still says that a plain file stands where the runs folder goes',
            fn: async () => {
              await using folder = await makeFolder();
              /**
               What the read of a plain file threw.
               */
              const caught = await caughtFrom(async function readingAFile() {
                await read(folder.file,);
              },);
              expect(String(caught,),).toContain('ENOTDIR',);
            },
          },),
        ],
      },);
    },),
    describe({
      name: batchFileOf.name,
      children: [
        it({
          name: 'says that no batch list carries the name, as for an empty runs folder',
          fn: async () => {
            await using folder = await makeFolder();
            expect(await batchFileOf({
              runsFolder: folder.missing,
              batch: 'a-batch',
            },),).toEqual({ said: `no batch list in ${folder.missing} carries the name a-batch`, },);
          },
        },),
        it({
          name: 'still says that a plain file could not be read as the runs folder',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the look for a list answered.
             */
            const answer = await batchFileOf({
              runsFolder: folder.file,
              batch: 'a-batch',
            },);
            expect(JSON.stringify(answer,),).toContain('ENOTDIR',);
          },
        },),
      ],
    },),
    ...COMMANDS.map(function ofCommand({
      command,
      words,
    },) {
      return describe({
        name: `${command} ${words({ path: '', },)[0] ?? ''}`,
        children: [
          it({
            name: 'answers as it does for an empty runs folder',
            fn: async () => {
              await using folder = await makeFolder();
              /**
               What the command answered for the empty folder, which is the control.
               */
              const ofEmpty = await runCommandOf({
                folder,
                command,
                words: words(folder,),
                runsFolder: folder.empty,
              },);
              expect(ofEmpty.stderr,).not.toContain('ENOENT',);
              expect(await runCommandOf({
                folder,
                command,
                words: words(folder,),
                runsFolder: folder.missing,
              },),).toEqual(ofEmpty,);
            },
          },),
          it({
            name: 'still says that a plain file stands where the runs folder goes',
            fn: async () => {
              await using folder = await makeFolder();
              /**
               What the command answered for the file.
               */
              const ran = await runCommandOf({
                folder,
                command,
                words: words(folder,),
                runsFolder: folder.file,
              },);
              expect(`${ran.stdout}${ran.stderr}`,).toContain('ENOTDIR',);
            },
          },),
        ],
      },);
    },),
  ],
},);
