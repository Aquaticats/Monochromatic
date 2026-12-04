/**
 The next free machine prefix's command, run as a program: the two lines it prints, and the three places that keep a prefix out of
 its walk.

 The command, its walk and its readers are the real files of this package, run against a stand-in `git` on a `PATH` of the test's
 own and a runs folder the test fills, so nothing here reads this checkout's own tree, asks a provider anything or rents a machine.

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
  PROMPT_FILE_ENDING,
  prefixesOfTheWalk,
} from '../dist/final/node/index.mjs';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 The command's entry, run from source so this exercises the file the task runs.
 */
const COMMAND = new URL('next-free-machine-prefix.ts', import.meta.url,).pathname;

/**
 How long one run of the command may take. It reads a folder the test filled and asks a stand-in git two questions, so the bound
 only keeps a command that hangs from holding the test.
 */
const COMMAND_MILLISECONDS = 60_000;

/**
 The text a stand-in git prints for a grep it refuses an option of, copied from a real run on this machine
 (`keep/main-tree-labels-read-2026-12-04-r2.stderr.txt` beside this round's report holds the whole capture).
 */
const REAL_UNKNOWN_OPTION_LINE = `error: unknown option \`no-filename'`;

/**
 Quotes one text for a bash word, so a line holding a backtick or a quote arrives as itself.

 @param text - the text to quote

 @returns the text as one single-quoted bash word

 @example
 ```ts
 const word = bashQuoted("error: unknown option `no-filename'",);
 ```
 */
function bashQuoted(text: string,): string {
  return `'${text.replaceAll('\'', '\'\\\'\'',)}'`;
}

/**
 A folder a test throws away, holding the stand-in programs and the runs folder.
 */
type Folder = {
  readonly path: string;
  readonly bins: string;
  readonly runs: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder with a program folder and a runs folder.

 @param name - what the folder holds, so a reader of the scratch root knows which test left it

 @returns the folder

 @example
 ```ts
 await using folder = await makeFolder('a-prompt-names-up');
 ```
 */
async function makeFolder(name: string,): Promise<Folder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    `pi-machine-prefix-${name}-`,
  ),);
  /**
   Where the stand-in programs live.
   */
  const bins = join(path, 'bin',);
  /**
   Where the prompts and the run folders live.
   */
  const runs = join(path, 'pi-runs',);
  await mkdir(bins,);
  await mkdir(runs,);
  // The folder marks itself as a checkout, so the command reads its checkout folder from the marker rather than walking up to this
  // machine's own checkout: the tree it asks about is the one the stand-in git answers for.
  await mkdir(join(path, '.git',),);
  return {
    path,
    bins,
    runs,
    async [Symbol.asyncDispose]() {
      await chmod(runs, 0o700,).catch(function alreadyListable() {
        return undefined;
      },);
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes the stand-in `git` the command asks, which answers the two questions the command puts to it and refuses anything else.

 The stand-in is a stand-in: no claim about real git rests on it, and each of its answers is the shape this test needs told apart
 (a branch that is there, a tree with labels, a tree with none, and a read that failed).

 @param folder - the folder the program lives in

 @param verifyStatus - the status the branch check ends with

 @param grepStatus - the status the tree read ends with

 @param grepLines - what the tree read prints on standard output

 @param grepError - what the tree read complains about, when it complains

 @example
 ```ts
 await writeStandInGit({ folder: bins, verifyStatus: 0, grepStatus: 0, grepLines: ['xb-r1'], });
 ```
 */
async function writeStandInGit({
  folder,
  verifyStatus,
  grepStatus,
  grepLines = [],
  grepError = '',
}: {
  readonly folder: string;
  readonly verifyStatus: number;
  readonly grepStatus: number;
  readonly grepLines?: readonly string[];
  readonly grepError?: string;
}): Promise<void> {
  /**
   The program's file.
   */
  const file = join(folder, 'git',);
  await writeFile(file, [
    '#!/usr/bin/env bash',
    'case "$*" in',
    `  rev-parse*) exit ${String(verifyStatus,)} ;;`,
    `  grep*) ${
      grepError === ''
        ? ''
        : `printf '%s\\n' ${bashQuoted(grepError,)} >&2; `
    }${grepLines.length === 0 ? '' : `printf '%s\\n' ${grepLines.map(bashQuoted,).join(' ',)}; `}exit ${
      String(grepStatus,)
    } ;;`,
    '  *) printf \'%s\\n\' "the stand-in git was asked something else: $*" >&2; exit 96 ;;',
    'esac',
    '',
  ].join('\n',),);
  await chmod(file, 0o700,);
}

/**
 Writes one prompt the runs folder holds.

 @param folder - the folder whose runs folder holds it

 @param name - the prompt's own name, without the ending a prompt has

 @param text - what the prompt says

 @example
 ```ts
 await writePrompt({ folder, name: 'a-round', text: 'begins `up-`' });
 ```
 */
async function writePrompt({
  folder,
  name,
  text,
}: {
  readonly folder: Folder;
  readonly name: string;
  readonly text: string;
}): Promise<void> {
  await writeFile(
    join(
      folder.runs,
      `${name}${PROMPT_FILE_ENDING}`,
    ),
    `${text}\n`,
  );
}

/**
 Runs the command with the folder's programs first on `PATH`.

 @param folder - the folder whose stand-in git and runs folder the command reads

 @param words - the command's own words

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ folder, words: [`--runs-folder=${folder.runs}`,], });
 ```
 */
async function runTheCommand({
  folder,
  words,
}: {
  readonly folder: Folder;
  readonly words: readonly string[];
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command answered.
     */
    const ended = await execFileAsync(
      process.execPath,
      [
        COMMAND,
        ...words,
      ],
      {
        cwd: folder.path,
        encoding: 'utf8',
        timeout: COMMAND_MILLISECONDS,
        killSignal: 'SIGKILL',
        env: {
          ...process.env,
          PATH: [
            folder.bins,
            process.env['PATH'] ?? '',
          ].join(delimiter,),
        },
      },
    );
    return {
      status: 0,
      stdout: ended.stdout,
      stderr: ended.stderr,
    };
  }
  catch (caught) {
    /**
     What a command that failed reported, read field by field because a failure carries the status it exited with.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly message?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    /**
     The status it exited with, or minus one when it never ran to an exit.
     */
    const status = ((typeof failure.code) === 'number') ? failure.code : (-1);
    if (status === (-1)) {
      throw new Error(
        `the command could not be run: ${String(failure.message,)}`,
        { cause: caught, },
      );
    }
    return {
      status,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

await describe({
  name: 'next-free-machine-prefix',
  children: [
    it({
      name: 'prints the prefix alone on its first line, and one line naming what each place held out of the walk',
      fn: async () => {
        await using folder = await makeFolder('the-two-lines',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 0,
          grepLines: [
            'xb-r1',
            '--prefix yc-',
          ],
        },);
        await writePrompt({
          folder,
          name: 'a-round',
          text: 'A machine of this round begins `up-`.',
        },);
        await writePrompt({
          folder,
          name: 'another-round',
          text: 'The gate machine begin `ue-`.',
        },);
        /**
         What the command answered: `ua` and `ub` the caller named as standing, `ue` and `up` a prompt names, `xb` and `yc` a
         label of the tree holds, so the habit walk's first free prefix is `uc`.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--also-used=ua',
            '--also-used=ub',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stderr,).toBe('',);
        /**
         The two lines, split so the first is the prefix alone.
         */
        const lines = ran.stdout.split('\n',);
        expect(lines[0],).toBe('uc',);
        expect(lines[1],).toBe(
          '2 prompt(s) read; 6 prefix(es) skipped (2 named by a prompt, 2 held by a label of main\'s tree, 2 named as standing by the caller); 1 label(s) of main\'s tree',
        );
        expect(lines,).toHaveLength(3,);
      },
    },),
    it({
      name: 'does not hand out a prefix a prompt under the runs folder names',
      fn: async () => {
        await using folder = await makeFolder('a-prompt-names-two',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 1,
        },);
        await writePrompt({
          folder,
          name: 'a-round',
          text: 'A machine of this round begins `up-`.',
        },);
        await writePrompt({
          folder,
          name: 'another-round',
          text: 'The gate machine begin `ue-`.',
        },);
        // `ua` to `ud` stand, which puts the walk's first free prefix on `ue` unless the prompts are read: two prompts naming `up-`
        // and `ue-` then leave `uf`.
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--also-used=ua',
            '--also-used=ub',
            '--also-used=uc',
            '--also-used=ud',
          ],
        },);
        expect(ran.status,).toBe(0,);
        /**
         What the command answered, as its own first line.
         */
        const prefix = ran.stdout.split('\n',)[0];
        expect(prefix,).toBe('uf',);
        expect(prefix,).not.toBe('ue',);
        expect(prefix,).not.toBe('up',);
        expect(ran.stdout,).toContain('2 prompt(s) read',);
        expect(ran.stdout,).toContain('2 named by a prompt',);
      },
    },),
    it({
      name: 'does not hand out a prefix a label of the checkout\'s tree holds',
      fn: async () => {
        await using folder = await makeFolder('a-label-of-the-tree',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 0,
          grepLines: [
            'xb-r1',
            '--prefix yc-',
          ],
        },);
        // The walk starts at `xa`, which stands, so without the read the answer would be `xb`, a label this tree holds.
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--series=x',
            '--also-used=xa',
          ],
        },);
        expect(ran.status,).toBe(0,);
        /**
         What the command answered, as its own first line.
         */
        const prefix = ran.stdout.split('\n',)[0];
        expect(prefix,).toBe('xc',);
        expect(prefix,).not.toBe('xb',);
        expect(prefix,).not.toBe('yc',);
        expect(ran.stdout,).toContain('2 held by a label of main\'s tree',);
      },
    },),
    it({
      name: 'does not hand out a prefix the caller names as standing',
      fn: async () => {
        await using folder = await makeFolder('the-caller-names-one',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 1,
        },);
        /**
         What the command answered with `ua` named as standing and no place holding another prefix.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--also-used=ua',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout.split('\n',)[0],).toBe('ub',);
        expect(ran.stdout,).toContain('1 named as standing by the caller',);
      },
    },),
    it({
      name: 'refuses when the checkout\'s grep fails, and hands out no prefix',
      fn: async () => {
        await using folder = await makeFolder('a-grep-that-failed',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 128,
          grepError: REAL_UNKNOWN_OPTION_LINE,
        },);
        /**
         What the command answered about a tree whose read ended 128.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--series=x',
            '--also-used=xa',
          ],
        },);
        expect(ran.status,).toBe(1,);
        // A tree nobody read is never "no label of that prefix": nothing stands where the prefix would go.
        expect(ran.stdout,).toBe('',);
        expect(ran.stderr.trim(),).toContain('git grep',);
        expect(ran.stderr.trim(),).toContain('128',);
        expect(ran.stderr.trim().split('\n',),).toHaveLength(1,);
      },
    },),
    it({
      name: 'hands out a prefix when the grep found no label at all',
      fn: async () => {
        await using folder = await makeFolder('a-tree-with-no-label',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 1,
        },);
        /**
         What the command answered for a tree git answered `1` about, which is a tree with no label rather than a read that failed.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--series=ua',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout.split('\n',)[0],).toBe('ua',);
        expect(ran.stdout,).toContain('0 label(s) of main\'s tree',);
      },
    },),
    it({
      name: 'refuses when origin/main is not there, and hands out no prefix',
      fn: async () => {
        await using folder = await makeFolder('no-origin-main',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 1,
          grepStatus: 0,
        },);
        /**
         What the command answered about a checkout whose branch it could not verify.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--series=x',
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toBe('',);
        expect(ran.stderr.trim(),).toContain('origin/main',);
        expect(ran.stderr.trim().split('\n',),).toHaveLength(1,);
      },
    },),
    it({
      name: 'refuses a read git complained about although it exited zero',
      fn: async () => {
        await using folder = await makeFolder('a-complaining-grep',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 0,
          grepLines: ['xb-r1',],
          grepError: 'warning: something about the tree',
        },);
        /**
         What the command answered about a read that printed a label but complained too.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--series=x',
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toBe('',);
        expect(ran.stderr.trim(),).toContain('warning: something about the tree',);
      },
    },),
    it({
      name: 'walks the series the caller named',
      fn: async () => {
        await using folder = await makeFolder('a-named-series',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 1,
        },);
        /**
         What the command answered for the series `qa`, which no habit-order walk reaches first.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--series=qa',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout.split('\n',)[0],).toBe('qa',);
      },
    },),
    it({
      name: 'refuses a series that is no series',
      fn: async () => {
        await using folder = await makeFolder('a-refused-series',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 1,
        },);
        /**
         What the command answered about a series holding a hyphen.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--series=u-',
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toBe('',);
        expect(ran.stderr,).toContain('--series must be one or more letters a to z',);
        expect(ran.stderr,).toContain('Usage: next-free-machine-prefix',);
      },
    },),
    it({
      name: 'refuses when every prefix of the series is named, and hands out none of them',
      fn: async () => {
        await using folder = await makeFolder('every-prefix-named',);
        await writeStandInGit({
          folder: folder.bins,
          verifyStatus: 0,
          grepStatus: 1,
        },);
        /**
         What the command answered when every prefix of the `u` walk stood.
         */
        const ran = await runTheCommand({
          folder,
          words: [
            `--runs-folder=${folder.runs}`,
            '--series=u',
            ...prefixesOfTheWalk('u',).map(function named(prefix,) {
              return `--also-used=${prefix}`;
            },),
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toBe('',);
        expect(ran.stderr,).toContain('every prefix of the series u is named',);
      },
    },),
    it({
      name: 'answers --help with its usage line and a zero status',
      fn: async () => {
        await using folder = await makeFolder('the-help-word',);
        /**
         What the command answered the help word with, before it read a place at all.
         */
        const ran = await runTheCommand({
          folder,
          words: ['--help',],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toBe('Usage: next-free-machine-prefix [--series=<letters>] [--runs-folder=<folder>] [--checkout-folder=<folder>]\n',);
      },
    },),
  ],
},);
