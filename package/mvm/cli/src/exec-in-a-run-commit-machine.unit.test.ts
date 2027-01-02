/**
 Controls for a typed `exec` in a machine `run-commit` made: the setup writes
 one executable file in the guest naming the account and checkout its command
 ran in, and the line a typed `exec` sends starts that file when it stands.

 The guest file's lines run here under a real `sh`, with stand-in `id`, `sudo`
 and `runuser` programs switching the faked account, so no machine and no
 root account on this computer is involved. A machine without the file runs
 the person's line unchanged.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  constants,
} from 'node:fs';
import {
  access,
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  runCommitScriptOf,
  runCommitSetupScriptOf,
  shellLineFromWords,
  START_WHERE_THE_RUN_WORKED_PATH,
  startFileLinesOf,
  startFileScriptOf,
} from '../dist/final/node/index.mjs';
import {
  withTheGuestsOwnStartFile,
} from './fixture.a-guest-does-not-see-the-start-file-of-this-computer.ts';
import {
  installGuestSyncStandIn,
} from './fixture.guest-sync-stand-in.ts';
import {
  it,
} from './fixture.test-limits.ts';

//region Fixtures

/**
 Stand-in `id`, `sudo` and `runuser` programs, written under one folder.

 The `id` stand-in answers from `FAKE_UID` and `FAKE_USER`; the other two
 report the account they were asked for in those variables and then run the
 rest of their arguments, which is the guest file again.
 */
async function installAccountStandIns(root: string,): Promise<string> {
  const bin = join(root, 'bin',);
  await mkdir(bin, { recursive: true, },);
  await writeFile(join(bin, 'id',), [
    '#!/bin/sh',
    'case "$1" in',
    `-u) printf '%s\\n' "\${FAKE_UID:-1000}" ;;`,
    `-un) printf '%s\\n' "\${FAKE_USER:-other}" ;;`,
    '*) exec /usr/bin/id "$@" ;;',
    'esac',
    '',
  ].join('\n',), { mode: 0o755, },);
  await writeFile(join(bin, 'sudo',), [
    '#!/bin/sh',
    'target=root',
    'while [ "$1" != "--" ]; do',
    '  if [ "$1" = "--user" ]; then shift; target="$1"; fi',
    '  shift',
    'done',
    'shift',
    'case "$target" in',
    'root) FAKE_UID=0 ;;',
    'ubuntu) FAKE_UID=1001 ;;',
    '*) FAKE_UID=1002 ;;',
    'esac',
    'FAKE_USER="$target"',
    'export FAKE_UID FAKE_USER',
    'exec "$@"',
    '',
  ].join('\n',), { mode: 0o755, },);
  await writeFile(join(bin, 'runuser',), [
    '#!/bin/sh',
    'shift',
    'target="$1"',
    'shift',
    'shift',
    'case "$target" in',
    'root) FAKE_UID=0 ;;',
    'ubuntu) FAKE_UID=1001 ;;',
    '*) FAKE_UID=1002 ;;',
    'esac',
    'FAKE_USER="$target"',
    'export FAKE_UID FAKE_USER',
    'exec "$@"',
    '',
  ].join('\n',), { mode: 0o755, },);
  return bin;
}

/**
 Runs one shell line under a real `sh` with the stand-ins first on PATH.
 */
function runShell({
  bin,
  cwd,
  input,
  line,
  user,
  uid,
}: {
  readonly bin: string;
  readonly cwd: string;
  readonly input?: string;
  readonly line: string;
  readonly uid: number;
  readonly user: string;
}) {
  return spawnSync('sh', ['-c', line,], {
    cwd,
    encoding: 'utf8',
    ...(input === undefined ? {} : { input, }),
    env: {
      ...process.env,
      PATH: `${bin}:${process.env.PATH ?? ''}`,
      FAKE_UID: String(uid,),
      FAKE_USER: user,
    },
  },);
}

/**
 The typed-exec line for these words, pointed at one start file.
 */
function typedLine({
  startFile,
  words,
}: {
  readonly startFile: string;
  readonly words: readonly string[];
}): string {
  return shellLineFromWords({
    osFamily: 'linux',
    startWhereRunWorked: true,
    words,
  },).replaceAll(START_WHERE_THE_RUN_WORKED_PATH, startFile,);
}

/**
 Writes the start file for one account and checkout by running the setup
 lines, as root does, with the faked account reading as root.
 */
async function writeStartFile({
  account,
  bin,
  directory,
  root,
}: {
  readonly account: string;
  readonly bin: string;
  readonly directory: string;
  readonly root: string;
}): Promise<string> {
  const path = join(root, 'mvm-start-where-the-run-works',);
  const lines = startFileLinesOf({ account, directory, path, },);
  const ran = runShell({
    bin,
    cwd: root,
    line: lines.join('\n',),
    uid: 0,
    user: 'root',
  },);
  expect(ran.status,).toBe(0,);
  expect(ran.stderr,).toBe('',);
  return path;
}

/**
 One folder holding stand-ins, a checkout and a working folder.
 */
async function typedExecFolder() {
  const root = await mkdtempDisposable(join(scratchRoot(), 'mvm-typed-exec-',),);
  await installGuestSyncStandIn({ home: root.path, },);
  const bin = await installAccountStandIns(root.path,);
  const checkout = join(root.path, 'checkout',);
  const work = join(root.path, 'work',);
  await mkdir(checkout, { recursive: true, },);
  await mkdir(work, { recursive: true, },);
  return {
    bin,
    checkout,
    root: root.path,
    work,
    [Symbol.asyncDispose]() {
      return root[Symbol.asyncDispose]();
    },
  };
}

//region The line and the file

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'a stand-in guest looks for the start file in its own folder and not on the computer it runs on',
      fn: async () => {
        expect(withTheGuestsOwnStartFile({
          command: START_WHERE_THE_RUN_WORKED_PATH,
          folder: '/guest',
        },),).toBe('/guest/mvm-start-where-the-run-works',);
      },
    },),
    it({
      name: 'builds the short prefix around a one-word line, with no comma of its own',
      fn: async () => {
        const line = shellLineFromWords({
          osFamily: 'linux',
          startWhereRunWorked: true,
          words: ['uname -a',],
        },);
        expect(line,).toBe(
          `f=${START_WHERE_THE_RUN_WORKED_PATH}; [ -x "$f" ] && exec "$f" 'uname -a'; uname -a`,
        );
        expect(line.includes(',',),).toBe(false,);
        expect(shellLineFromWords({
          osFamily: 'linux',
          words: ['uname -a',],
        },),).toBe('uname -a',);
        expect(shellLineFromWords({
          osFamily: 'windows',
          startWhereRunWorked: true,
          words: ['Get-ChildItem', 'C:\\',],
        },),).toBe('Get-ChildItem C:\\',);
      },
    },),

    it({
      name: 'writes the root start file a setup run leaves in the guest',
      fn: async () => {
        await using folder = await typedExecFolder();
        const expected = [
          '#!/bin/sh',
          '[ "$(id -u)" = 0 ] || exec sudo --non-interactive -- "$0" "$1"',
          `cd -- '${folder.checkout}' || exit 1`,
          'exec sh -c "$1"',
        ].join('\n',);
        expect(startFileScriptOf({
          account: 'root',
          directory: folder.checkout,
        },),).toBe(expected,);
        const path = await writeStartFile({
          account: 'root',
          bin: folder.bin,
          directory: folder.checkout,
          root: folder.root,
        },);
        expect(await readFile(path, 'utf8',),).toBe(`${expected}\n`,);
        await access(path, constants.X_OK,);
      },
    },),

    it({
      name: 'writes the normal-account start file a setup run leaves in the guest',
      fn: async () => {
        await using folder = await typedExecFolder();
        const expected = [
          '#!/bin/sh',
          "[ \"$(id -u)\" = 0 ] && exec runuser --user 'ubuntu' -- \"$0\" \"$1\"",
          "[ \"$(id -un)\" = 'ubuntu' ] || exec sudo --non-interactive --user 'ubuntu' -- \"$0\" \"$1\"",
          `cd -- '${folder.checkout}' || exit 1`,
          'exec sh -c "$1"',
        ].join('\n',);
        expect(startFileScriptOf({
          account: 'ubuntu',
          directory: folder.checkout,
        },),).toBe(expected,);
        const path = await writeStartFile({
          account: 'ubuntu',
          bin: folder.bin,
          directory: folder.checkout,
          root: folder.root,
        },);
        expect(await readFile(path, 'utf8',),).toBe(`${expected}\n`,);
        await access(path, constants.X_OK,);
      },
    },),

    ...([
      { account: 'root', expectedUser: 'root', uid: 1_000, user: 'other' },
      { account: 'root', expectedUser: 'root', uid: 0, user: 'root' },
      { account: 'ubuntu', expectedUser: 'ubuntu', uid: 0, user: 'root' },
      { account: 'ubuntu', expectedUser: 'ubuntu', uid: 1_000, user: 'other' },
      { account: 'ubuntu', expectedUser: 'ubuntu', uid: 1_001, user: 'ubuntu' },
    ] as const).map(function mapAccountCase(testCase,) {
      return it({
        name: `starts as ${testCase.expectedUser} in the checkout from ${testCase.user}`,
        fn: async () => {
          await using folder = await typedExecFolder();
          const startFile = await writeStartFile({
            account: testCase.account,
            bin: folder.bin,
            directory: folder.checkout,
            root: folder.root,
          },);
          const ran = runShell({
            bin: folder.bin,
            cwd: folder.work,
            line: typedLine({ startFile, words: ['id -un; pwd -P',], },),
            uid: testCase.uid,
            user: testCase.user,
          },);
          expect(ran.status,).toBe(0,);
          expect(ran.stdout,).toBe(
            `${testCase.expectedUser}\n${await realpath(folder.checkout,)}\n`,
          );
        },
      },);
    },),

    ...([
      {
        expected: `it's`,
        name: 'a quote in the line reaches the command whole through the file',
        words: ['printf %s "it\'s"',],
      },
      {
        expected: 'inside\n',
        name: 'a here-document in the line reaches the command whole through the file',
        words: ["cat <<'EOF'\ninside\nEOF",],
      },
      {
        expected: 'hi',
        name: 'a comment at the end of the line stays a comment through the file',
        words: ['printf %s hi # comment',],
      },
      {
        expected: 'hi',
        name: 'a trailing & in the line does not swallow the next line through the file',
        words: ['printf %s hi &\nwait',],
      },
      {
        expected: 'hiagain',
        name: 'a newline in the line reaches the command whole through the file',
        words: ['printf %s hi\nprintf %s again',],
      },
    ] as const).map(function mapShellCase(testCase,) {
      return it({
        name: testCase.name,
        fn: async () => {
          await using folder = await typedExecFolder();
          const startFile = await writeStartFile({
            account: 'root',
            bin: folder.bin,
            directory: folder.checkout,
            root: folder.root,
          },);
          const ran = runShell({
            bin: folder.bin,
            cwd: folder.work,
            line: typedLine({ startFile, words: testCase.words, },),
            uid: 1_000,
            user: 'other',
          },);
          expect(ran.status,).toBe(0,);
          expect(ran.stdout,).toBe(testCase.expected,);
        },
      },);
    },),

    it({
      name: 'standard input reaches the command through the file',
      fn: async () => {
        await using folder = await typedExecFolder();
        const startFile = await writeStartFile({
          account: 'ubuntu',
          bin: folder.bin,
          directory: folder.checkout,
          root: folder.root,
        },);
        const ran = runShell({
          bin: folder.bin,
          cwd: folder.work,
          input: 'hello stdin\n',
          line: typedLine({ startFile, words: ['cat',], },),
          uid: 0,
          user: 'root',
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toBe('hello stdin\n',);
      },
    },),

    it({
      name: 'exit status 7 reaches the caller through the file, for one word and for several',
      fn: async () => {
        await using folder = await typedExecFolder();
        const startFile = await writeStartFile({
          account: 'root',
          bin: folder.bin,
          directory: folder.checkout,
          root: folder.root,
        },);
        for (const words of [['exit 7',], ['sh', '-c', 'exit 7',],] as const) {
          const ran = runShell({
            bin: folder.bin,
            cwd: folder.work,
            line: typedLine({ startFile, words, },),
            uid: 1_000,
            user: 'other',
          },);
          expect(ran.status,).toBe(7,);
        }
      },
    },),

    it({
      name: 'a machine without the file runs the line as today',
      fn: async () => {
        await using folder = await typedExecFolder();
        const absent = join(folder.root, 'no-such-start-file',);
        const identity = runShell({
          bin: folder.bin,
          cwd: folder.work,
          line: typedLine({ startFile: absent, words: ['id -un; pwd -P',], },),
          uid: 1_000,
          user: 'other',
        },);
        expect(identity.status,).toBe(0,);
        expect(identity.stdout,).toBe(
          `other\n${await realpath(folder.work,)}\n`,
        );
        for (const [words, expected,] of [
          [["cat <<'EOF'\ninside\nEOF",], 'inside\n',],
          [['printf %s hi # comment',], 'hi',],
          [['printf %s hi &\nwait',], 'hi',],
          [['exit 7',], '',],
        ] as const) {
          const ran = runShell({
            bin: folder.bin,
            cwd: folder.work,
            line: typedLine({ startFile: absent, words, },),
            uid: 1_000,
            user: 'other',
          },);
          expect(ran.stdout,).toBe(expected,);
        }
      },
    },),

    it({
      name: 'both setup scripts hold the start file lines once, for the account they run as',
      fn: async () => {
        const source = {
          commit: 'a'.repeat(40,),
          remoteUrl: 'https://example.invalid/owner/repo.git',
        } as const;
        const directory = '/root/mvm-run-commit/repository';
        const rootSetup = runCommitSetupScriptOf({ repositoryDir: directory, source, },);
        const normalSetup = runCommitSetupScriptOf({
          asNormalUser: true,
          repositoryDir: directory,
          source,
        },);
        const rootOneShot = runCommitScriptOf({ repositoryDir: directory, source, words: ['true',], },);
        const normalOneShot = runCommitScriptOf({
          asNormalUser: true,
          repositoryDir: directory,
          source,
          words: ['true',],
        },);
        for (const [script, account,] of [
          [rootSetup, 'root',],
          [rootOneShot, 'root',],
          [normalSetup, 'ubuntu',],
          [normalOneShot, 'ubuntu',],
        ] as const) {
          const scriptOf = startFileScriptOf({ account, directory, },);
          const cdLine = scriptOf.split('\n',).find(function isCdLine(line,) {
            return line.startsWith('cd --',);
          },) ?? '';
          expect(script.includes(START_WHERE_THE_RUN_WORKED_PATH,),).toBe(true,);
          expect(script.split(cdLine,).length - 1,).toBe(1,);
        }
      },
    },),
    //endregion The line and the file
  ],
},);
