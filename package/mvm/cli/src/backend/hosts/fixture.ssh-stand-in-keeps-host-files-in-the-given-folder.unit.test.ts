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
  stat,
  writeFile,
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
 Finds files of one name below a folder.

 @param folder - folder to walk

 @param name - file name to find

 @returns paths of the files found
 */
async function filesNamed({
  folder,
  name,
}: {
  readonly folder: string;
  readonly name: string;
},): Promise<readonly string[]> {
  /**
   Paths found so far.
   */
  const found: string[] = [];
  /**
   Folders still to walk.
   */
  const pending = [folder,];
  while (pending.length > 0) {
    /**
     Next folder to walk.
     */
    const next = pending.pop() ?? '';
    /**
     Entries of that folder.
     */
    // oxlint-disable-next-line no-await-in-loop -- one folder listed per walk step
    const entries = await readdir(next,);
    for (const entry of entries) {
      /**
       Path of one entry.
       */
      const path = join(
        next,
        entry,
      );
      if (entry === name) {
        found.push(path,);
        continue;
      }
      // oxlint-disable-next-line no-await-in-loop -- one entry checked per walk step
      if ((await stat(path,)).isDirectory())
        pending.push(path,);
    }
  }
  return found;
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
        const written = await filesNamed({
          folder: state,
          name: 'written.txt',
        },);
        expect(written,).toHaveLength(1,);
        expect(await readFile(written[0] ?? '', 'utf8',),).toBe(HOST_TEXT,);
      },
    },),
    it({
      name: 'moves a Windows temporary hold file below the given folder and leaves no temporary behind',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-stand-in-move-', },);
        const { cwd, state, } = await caseFoldersOf(folder.path,);
        /**
         Temporary path the exclusive create writes first, named as
         `hostTempFilePath` names it for a Windows host.
         */
        const temp = String.raw`C:\ProgramData\mvm\hold-11111111-2222-4333-8444-555555555555.tmp`;
        /**
         PowerShell script of the exclusive create, in the shape
         `createHostFileExclusively` builds for a Windows host.
         */
        const script = `New-Item -ItemType Directory -Force -Path 'C:\\ProgramData\\mvm' | Out-Null; [System.IO.File]::WriteAllBytes('${temp}', [Convert]::FromBase64String('${HOST_TEXT_BASE64}')); try { [IO.File]::Move('${temp}', 'C:\\ProgramData\\mvm\\hold.json'); Write-Output 'CREATED' } catch { Write-Output 'EXISTS' }`;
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
        const created = await filesNamed({
          folder: state,
          name: 'hold.json',
        },);
        expect(created,).toHaveLength(1,);
        expect(await readFile(created[0] ?? '', 'utf8',),).toBe(HOST_TEXT,);
        expect(await filesNamed({
          folder: state,
          name: 'hold-11111111-2222-4333-8444-555555555555.tmp',
        },),).toEqual([],);
      },
    },),
    it({
      name: 'copies a file to a Windows host path below the given folder and not in its working folder',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-stand-in-scp-', },);
        const { cwd, state, } = await caseFoldersOf(folder.path,);
        /**
         Local file the copy starts from.
         */
        const local = join(
          folder.path,
          'local.txt',
        );
        await writeFile(
          local,
          HOST_TEXT,
        );
        const { status, } = standInIn({
          args: [
            '--scp',
            local,
            String.raw`win-host:C:\ProgramData\mvm\copied.txt`,
          ],
          cwd,
          state,
        },);
        expect(status,).toBe(0,);
        expect(await readdir(cwd,),).toEqual([],);
        const copied = await filesNamed({
          folder: state,
          name: 'copied.txt',
        },);
        expect(copied,).toHaveLength(1,);
        expect(await readFile(copied[0] ?? '', 'utf8',),).toBe(HOST_TEXT,);
      },
    },),
    it({
      name: 'refuses a host file path that names no folder below the given folder',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-stand-in-relative-', },);
        const { cwd, state, } = await caseFoldersOf(folder.path,);
        /**
         PowerShell script asking for a write at a path relative to the
         folder the stand-in runs in.
         */
        const script = `[System.IO.File]::WriteAllBytes('relative-write.txt', [Convert]::FromBase64String('${HOST_TEXT_BASE64}'))`;
        const { status, said, } = standInIn({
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
        expect(status,).not.toBe(0,);
        expect(said,).toContain('relative-write.txt',);
        expect(await readdir(cwd,),).toEqual([],);
      },
    },),
  ],
},);
