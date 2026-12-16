/**
 The `gh` a run's unit finds first on its `PATH`: the link this package makes in the run's `bin/` folder, and the wrapper behind
 it, which starts the account's real `gh` through `aa-exec --profile=unconfined` and answers what it answered.

 The wrapper is run as the program the link names, with fake `gh` and `aa-exec` programs of the test's own on its `PATH`, so no
 test asks GitHub or changes an AppArmor profile.

 @module
 */

import {
  chmod,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  GH_NAME_IN_A_RUN_FOLDER,
  makeTheGhOfARun,
  runCommandWithChildProcess,
} from '../dist/final/node/index.mjs';

/**
 The mode of a program a test writes, which this account alone runs.
 */
const PROGRAM_MODE = 0o700;

/**
 The name of the folder inside a run folder that holds its own programs, as the launcher makes it.
 */
const BIN_FOLDER_NAME = 'bin';

/**
 A folder of this test, removed when the test ends.
 */
type AThrowawayFolder = {
  /**
   The folder's path.
   */
  readonly path: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes one folder under the test harness's scratch root.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<AThrowawayFolder> {
  /**
   The folder this test writes its run folder and fake programs in.
   */
  const path = await mkdtemp(join(scratchRoot(), 'gh-outside-its-profile-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one executable shell program of the test's own.

 @param file - the program's path

 @param body - the lines after `#!/bin/sh`

 @example
 ```ts
 await writeProgram({ file: '/a/bin/aa-exec', body: 'exit 0\n', });
 ```
 */
async function writeProgram({
  file,
  body,
}: {
  readonly file: string;
  readonly body: string;
},): Promise<void> {
  await writeFile(file, `#!/bin/sh\n${body}`,);
  await chmod(file, PROGRAM_MODE,);
}

/**
 Writes the two fake programs one wrapper run finds on its `PATH`: `aa-exec`, which records its words and then starts what follows
 `--`, and `gh`, which prints its words and exits with the status its environment names.

 @param folder - the folder to write them in

 @returns the paths of the two programs

 @example
 ```ts
 const { gh, aaExec } = await writeFakePrograms(folder.path);
 ```
 */
async function writeFakePrograms(folder: string,): Promise<{
  readonly fakeBin: string;
  readonly gh: string;
  readonly aaExec: string;
}> {
  /**
   The folder holding both fake programs.
   */
  const fakeBin = join(folder, 'fake-bin',);
  await mkdir(fakeBin, { recursive: true, },);
  /**
   The fake real `gh`.
   */
  const gh = join(fakeBin, 'gh',);
  await writeProgram({
    file: gh,
    body: `printf 'args:%s\\n' "$*"
printf 'error:%s\\n' "$*" >&2
exit "\${FAKE_GH_STATUS:-0}"
`,
  },);
  /**
   The fake `aa-exec`.
   */
  const aaExec = join(fakeBin, 'aa-exec',);
  await writeProgram({
    file: aaExec,
    body: `printf '%s\\n' "$@" > "$AA_EXEC_ARGS_FILE"
while [ "$1" != '--' ]; do
  shift
done
shift
exec "$@"
`,
  },);
  return { fakeBin, gh, aaExec, };
}

/**
 The `PATH` a wrapper is run with: the run's `bin/` folder first, then the fake programs, then the node this test runs under, and
 no folder of this machine's own tools after them, so a fake run finds no real `aa-exec`.

 @param folder - the test's folder

 @param fakeBin - the folder of the fake programs

 @param runFolder - the run's folder

 @returns the search path

 @example
 ```ts
 const path = searchPathOf({ folder: folder.path, fakeBin, runFolder });
 ```
 */
function searchPathOf({
  folder,
  fakeBin,
  runFolder,
}: {
  readonly folder: string;
  readonly fakeBin: string;
  readonly runFolder: string;
},): string {
  return [
    join(runFolder, BIN_FOLDER_NAME,),
    fakeBin,
    dirname(process.execPath,),
    folder,
  ].join(delimiter,);
}

await describe({
  name: makeTheGhOfARun.name,
  children: [
    it({
      name: 'makes a gh link in the run\'s bin folder that names the wrapper entry',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where this run writes.
         */
        const runFolder = join(folder.path, 'runs', 'a-1',);
        await mkdir(runFolder, { recursive: true, },);

        /**
         The link this package made.
         */
        const link = await makeTheGhOfARun({
          runFolder,
          packageFolder: import.meta.dirname,
        },);

        expect(link,).toBe(join(runFolder, BIN_FOLDER_NAME, GH_NAME_IN_A_RUN_FOLDER,),);
        expect((await lstat(link,)).isSymbolicLink(),).toBe(true,);
      },
    },),
    it({
      name: 'runs the real gh through aa-exec with the unconfined profile and answers its status and streams',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where this run writes.
         */
        const runFolder = join(folder.path, 'runs', 'a-1',);
        await mkdir(runFolder, { recursive: true, },);
        /**
         The link this package made.
         */
        const link = await makeTheGhOfARun({
          runFolder,
          packageFolder: import.meta.dirname,
        },);
        const { fakeBin, gh, } = await writeFakePrograms(folder.path,);
        /**
         Where the fake aa-exec records its words.
         */
        const argsFile = join(folder.path, 'aa-exec-args.txt',);

        /**
         What the wrapper answered for a run that succeeds.
         */
        const succeeded = await runCommandWithChildProcess({
          command: link,
          words: ['--one', 'two words',],
          folder: folder.path,
          environment: {
            PATH: searchPathOf({ folder: folder.path, fakeBin, runFolder, },),
            AA_EXEC_ARGS_FILE: argsFile,
          },
        },);

        expect(succeeded.status,).toBe(0,);
        expect(succeeded.stdout,).toBe('args:--one two words\n',);
        expect(succeeded.stderr,).toBe('error:--one two words\n',);
        /**
         The words the fake aa-exec recorded.
         */
        const recorded = (await readFile(argsFile, 'utf8',)).trim()
          .split('\n',);
        expect(recorded,).toEqual([
          '--profile=unconfined',
          '--',
          gh,
          '--one',
          'two words',
        ],);

        /**
         What the wrapper answered for a run that fails.
         */
        const failed = await runCommandWithChildProcess({
          command: link,
          words: ['--fails',],
          folder: folder.path,
          environment: {
            PATH: searchPathOf({ folder: folder.path, fakeBin, runFolder, },),
            AA_EXEC_ARGS_FILE: argsFile,
            FAKE_GH_STATUS: '7',
          },
        },);

        expect(failed.status,).toBe(7,);
        expect(failed.stderr,).toBe('error:--fails\n',);
      },
    },),
    it({
      name: 'starts the real gh directly when aa-exec is not on the run\'s PATH',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where this run writes.
         */
        const runFolder = join(folder.path, 'runs', 'a-1',);
        await mkdir(runFolder, { recursive: true, },);
        /**
         The link this package made.
         */
        const link = await makeTheGhOfARun({
          runFolder,
          packageFolder: import.meta.dirname,
        },);
        /**
         A folder holding only a fake `gh`.
         */
        const fakeBin = join(folder.path, 'fake-bin-only-gh',);
        await mkdir(fakeBin, { recursive: true, },);
        await writeProgram({
          file: join(fakeBin, 'gh',),
          body: `printf 'args:%s\\n' "$*"
`,
        },);

        /**
         What the wrapper answered.
         */
        const answered = await runCommandWithChildProcess({
          command: link,
          words: ['--direct',],
          folder: folder.path,
          environment: {
            PATH: searchPathOf({ folder: folder.path, fakeBin, runFolder, },),
          },
        },);

        expect(answered.status,).toBe(0,);
        expect(answered.stdout,).toBe('args:--direct\n',);
      },
    },),
    it({
      name: 'answers 127 with a refusal naming its folder when no real gh is on the run\'s PATH',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where this run writes.
         */
        const runFolder = join(folder.path, 'runs', 'a-1',);
        await mkdir(runFolder, { recursive: true, },);
        /**
         The link this package made.
         */
        const link = await makeTheGhOfARun({
          runFolder,
          packageFolder: import.meta.dirname,
        },);
        /**
         An empty folder of fake programs.
         */
        const fakeBin = join(folder.path, 'empty-bin',);
        await mkdir(fakeBin, { recursive: true, },);

        /**
         What the wrapper answered.
         */
        const answered = await runCommandWithChildProcess({
          command: link,
          words: [],
          folder: folder.path,
          environment: {
            PATH: searchPathOf({ folder: folder.path, fakeBin, runFolder, },),
          },
        },);

        expect(answered.status,).toBe(127,);
        expect(answered.stderr,).toContain('found no real gh on its PATH',);
        expect(answered.stderr,).toContain(join(runFolder, BIN_FOLDER_NAME,),);
      },
    },),
  ],
},);
