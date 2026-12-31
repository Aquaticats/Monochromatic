/**
 A text far longer than a command line of Windows holds reaches a file on a
 Windows host whole, written over and created alike. The stand-in for `ssh`
 refuses a longer command line, as `cmd.exe` does.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createHostFileExclusively,
  writeHostText,
} from '../../../dist/final/node/index.mjs';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 Name of the stand-in Windows host.
 */
const ALIAS = 'windows-host-for-large-texts';

/**
 Text whose script is several times as long as the 8,191 characters a command
 line of Windows holds, and far below what this computer can start a program
 with, so that the host is the one that refuses. It holds signs outside ASCII.
 */
const LARGE_TEXT = Array.from(
  { length: 200, },
  function lineOf(_, index,) {
    return `line ${String(index,)} says "ü", '€' and nothing else\n`;
  },
)
  .join('',);

await using state = await mkdtempDisposable(join(
  scratchRoot(),
  'large-text-',
),);
/**
 Folder the stand-in host keeps its files in.
 */
const root = join(
  state.path,
  'root',
);
await mkdir(root,);
await writeFile(
  join(
    state.path,
    `${ALIAS}.json`,
  ),
  JSON.stringify({ mode: 'ok', },),
);
Object.assign(
  process.env,
  {
    MVM_FAKE_HOST_ALIAS: ALIAS,
    MVM_FAKE_SSH_DIR: state.path,
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      join(
        import.meta.dirname,
        'fixture.ssh-stand-in.ts',
      ),
    ],),
    XDG_RUNTIME_DIR: runtimeFolderOfThisTestFile(),
  },
);

await describe({
  name: 'a text longer than a command line of Windows',
  concurrency: 1,
  children: [
    it({
      name: 'is written to a file on the host whole',
      fn: async () => {
        const path = join(root, 'written.txt',);
        await writeHostText({
          alias: ALIAS,
          os: 'windows',
          path,
          text: LARGE_TEXT,
        },);
        expect(await readFile(path, 'utf8',),).toBe(LARGE_TEXT,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'is written whole to a file that must not stand yet',
      fn: async () => {
        const path = join(root, 'created.txt',);
        expect(await createHostFileExclusively({
          alias: ALIAS,
          os: 'windows',
          path,
          text: LARGE_TEXT,
        },),).toBe(true,);
        expect(await readFile(path, 'utf8',),).toBe(LARGE_TEXT,);
      },
      timeout: 60_000,
    },),
  ],
},);
