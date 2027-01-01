/**
 The host ssh stand-in writes its client messages into the file `-E` names and into no other place. A call that swapped
 the file and the message left a file named after the message in the folder the tests ran in.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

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
 Name of the messages file these tests give to `-E`.
 */
const MESSAGES_NAME = 'messages';

/**
 Runs the stand-in in a folder and answers how it ended.

 @param args - arguments after the stand-in's own path

 @param cwd - folder the stand-in runs in, where a swapped call would leave its file

 @returns exit status and what it wrote to standard error

 @throws when a signal ended the stand-in

 @example
 ```ts
 const { status, } = standInIn({ args: ['-O', 'check', 'host',], cwd: '/tmp/empty', });
 ```
 */
function standInIn({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): { readonly status: number; readonly said: string; } {
  /**
   The ended stand-in.
   */
  const ended = spawnSync(
    STAND_IN_RUNTIME,
    [STAND_IN_SOURCE, ...args,],
    { cwd, encoding: 'utf8', },
  );
  // No test here expects a signal to end the stand-in.
  if (ended.status === null)
    throw new Error(`the stand-in was ended by ${String(ended.signal,)} and said: ${ended.stderr}`,);
  return {
    status: ended.status,
    said: ended.stderr,
  };
}

await describe({
  name: 'the host ssh stand-in writes its messages into the messages file',
  children: [
    it({
      name: 'leaves the folder it runs in empty when no messages file is named',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-stand-in-no-file-', },);
        const { status, } = standInIn({ args: ['-O', 'check', 'example-host',], cwd: folder.path, },);
        expect(status,).toBe(255,);
        expect(await readdir(folder.path,),).toEqual([],);
      },
    },),
    it({
      name: 'writes that the connection is gone into the named file and makes no other',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-stand-in-check-', },);
        const messagesFile = join(folder.path, MESSAGES_NAME,);
        const { status, } = standInIn({ args: ['-E', messagesFile, '-O', 'check', 'example-host',], cwd: folder.path, },);
        expect(status,).toBe(255,);
        expect(await readdir(folder.path,),).toEqual([MESSAGES_NAME,],);
        expect(await readFile(messagesFile, 'utf8',),).toBe('Control socket connect(): No such file or directory\n',);
      },
    },),
    it({
      name: 'writes which operation it does not know into the named file and makes no other',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-stand-in-operation-', },);
        const messagesFile = join(folder.path, MESSAGES_NAME,);
        const { status, } = standInIn({ args: ['-E', messagesFile, '-O', 'dance', 'example-host',], cwd: folder.path, },);
        expect(status,).toBe(255,);
        expect(await readdir(folder.path,),).toEqual([MESSAGES_NAME,],);
        expect(await readFile(messagesFile, 'utf8',),).toBe('unknown -O operation dance\n',);
      },
    },),
    it({
      name: 'refuses a messages file that is no whole path, as a message in its place would be',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-stand-in-relative-', },);
        const { status, said, } = standInIn({ args: ['-E', MESSAGES_NAME, '-O', 'check', 'example-host',], cwd: folder.path, },);
        expect(status,).not.toBe(255,);
        expect(said,).toContain('names no whole path: messages',);
        expect(await readdir(folder.path,),).toEqual([],);
      },
    },),
  ],
},);
