/**
 The host ssh stand-in keeps every host file below the folder a test gave it
 (`MVM_FAKE_SSH_DIR`), never in the folder it runs in. A Windows host path
 such as `C:\ProgramData\mvm\hold-<random>.tmp` names no folder on Linux, so
 a stand-in writing it as given leaves files with backslashes in their names
 in the checkout the tests run in, and Pants starts every running task again.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 Path of the stand-in source file.
 */
const STAND_IN_SOURCE = join(
  import.meta.dirname,
  'fixture.ssh-stand-in.ts',
);

/**
 Text the host file cases write, standing for no program's output.
 */
const HOST_TEXT = 'host file text';

/**
 Content as base64, as the program under test sends it.
 */
const HOST_TEXT_BASE64 = Buffer.from(
  HOST_TEXT,
  'utf8',
)
  .toString('base64',);

/**
 Encodes a PowerShell script as `-EncodedCommand` carries it (UTF-16LE
 base64), the way `scriptWords` in `host-files.ts` builds it.

 @param script - PowerShell script text

 @returns encoded command word
 */
function encodedCommandOf(script: string,): string {
  return Buffer.from(
    script,
    'utf16le',
  )
    .toString('base64',);
}

/**
 Runs the stand-in in a working folder with its state in a folder of the
 test's own.

 @param args - arguments after the stand-in's own path

 @param cwd - folder the stand-in runs in, where a host file must never land

 @param state - state folder the test gave the stand-in

 @returns exit status and what it wrote to standard error

 @example
 ```ts
 const ended = standInIn({ args: ['example-host',], cwd: '/tmp/w', state: '/tmp/s' });
 ```
 */
function standInIn({
  args,
  cwd,
  state,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly state: string;
},): { readonly said: string; readonly status: number; } {
  /**
   The ended stand-in.
   */
  const ended = spawnSync(
    STAND_IN_RUNTIME,
    [STAND_IN_SOURCE, ...args,],
    {
      cwd,
      encoding: 'utf8',
      env: {
        ...process.env,
        MVM_FAKE_SSH_DIR: state,
      },
    },
  );
  if (ended.status === null)
    throw new Error(`the stand-in was ended by ${String(ended.signal,)} and said: ${ended.stderr}`,);
  return {
    status: ended.status,
    said: ended.stderr,
  };
}

/**
 Makes the working and state folders one case runs in.

 @param parent - folder the test owns and removes

 @returns the working folder and the state folder given to the stand-in
 */
async function caseFoldersOf(parent: string,): Promise<{
  readonly cwd: string;
  readonly state: string;
}> {
  /**
   Folder the stand-in runs in.
   */
  const cwd = join(
    parent,
    'cwd',
  );
  /**
   Folder the test gives the stand-in as its state.
   */
  const state = join(
    parent,
    'state',
  );
  await mkdir(
    cwd,
    { recursive: true, },
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  return {
    cwd,
    state,
  };
}

await describe({
  name: 'the host ssh stand-in keeps host files in the folder it was given',
  children: [
    it({
      name: 'writes a Windows host file below the given folder and not in its working folder',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-stand-in-write-', },);
        const { cwd, state, } = await caseFoldersOf(folder.path,);
        /**
         PowerShell script asking for the write, in the shape `writeHostText`
         builds for a Windows host (a stand-in shape, from `host-files.ts`).
         */
        const script = String.raw`New-Item -ItemType Directory -Force -Path 'C:\ProgramData\mvm' | Out-Null; [System.IO.File]::WriteAllBytes('C:\ProgramData\mvm\written.txt', [Convert]::FromBase64String('${HOST_TEXT_BASE64}'))`;
        const { status, } = standInIn({
          args: [
            'win-host',
            'powershell',
            '-NoProfile',
            '-NonInteractive',
            '-EncodedCommand',
            encodedCommandOf(script,),
          ],
          cwd,
          state,
        },);
        expect(status,).toBe(0,);
        expect(await readdir(cwd,),).toEqual([],);
        /**
         The written file's name, whose backslashes are no folders on Linux.
         */
        const written = (await readdir(state,)).filter(function isWritten(name,) {
          return name.endsWith('written.txt',);
        },);
        expect(written,).toHaveLength(1,);
        expect(await readFile(join(state, written[0] ?? '',), 'utf8',),).toBe(HOST_TEXT,);
      },
    },),
  ],
},);
