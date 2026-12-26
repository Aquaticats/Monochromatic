/**
 Copies files into and out of a named Windows Sandbox through staging files in
 its attempt folder.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  removeHostFile,
} from '../hosts/host-files.ts';
import {
  readHostBinary,
  writeHostBinary,
} from './host-binary.ts';
import {
  hostPathJoin,
  sandboxTaskName,
} from './power-shell.ts';
import {
  sandboxHostOf,
  readySandboxNote,
} from './sandbox-host-context.ts';
import { runSandboxTask, } from './sandbox-task.ts';
import { shortRandomId, } from './short-random-id.ts';

//region Copy

/**
 Copies one local file into a named Windows Sandbox through a staging file in
 the attempt folder.

 @param guestPath - guest path relative to the managed work area

 @param hostPath - local file path

 @param name - machine name without mvm's prefix

 @returns the guest path as the caller asked for it

 @throws Error when the machine is unknown or the copy fails

 @example
 ```ts
 const guestPath = await pushFileToSandbox({ guestPath: 'in.bin', hostPath: './in.bin', name: 'sb-1' });
 ```
 */
export async function pushFileToSandbox({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  /**
   The host this call reaches.
   */
  const context = await sandboxHostOf();
  /**
   Ready note naming the sandbox.
   */
  const note = await readySandboxNote({
    alias: context.alias,
    name,
  },);
  /**
   Bytes of the local file.
   */
  const bytes = await readFile(hostPath,);
  /**
   Staging path on the host.
   */
  const stagePath = hostPathJoin({
    child: `upload-${shortRandomId()}`,
    folder: note.folder,
  },);
  await writeHostBinary({
    alias: context.alias,
    bytes,
    path: stagePath,
  },);
  /**
   Removes the staging file when this scope ends, whether the copy answered or
   failed.
   */
  await using stagedCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await removeHostFile({
        alias: context.alias,
        os: context.os,
        path: stagePath,
      },);
    },
  };
  /**
   What the push task answered.
   */
  const pushed = await runSandboxTask({
    alias: context.alias,
    folder: note.folder,
    operation: {
      guestPath,
      hostPath: stagePath,
      kind: 'push',
      sandboxId: note.machineId,
    },
    taskName: sandboxTaskName(note.attempt,),
    winapp: context.winapp,
  },);
  if (pushed.timedOut || (pushed.status !== 0)) {
    throw new Error(`copying ${hostPath} into Windows Sandbox ${name} on host ${context.alias} failed with status ${String(pushed.status,)}: ${pushed.stderr
      .trim()
      || pushed.stdout
        .trim()}`,);
  }
  return guestPath;
}

/**
 Copies one file out of a named Windows Sandbox through a staging file in the
 attempt folder.

 @param guestPath - guest path relative to the managed work area

 @param name - machine name without mvm's prefix

 @returns the file's bytes

 @throws Error when the machine is unknown or the copy fails

 @example
 ```ts
 const bytes = await pullFileFromSandbox({ guestPath: 'out.bin', name: 'sb-1' });
 ```
 */
export async function pullFileFromSandbox({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  /**
   The host this call reaches.
   */
  const context = await sandboxHostOf();
  /**
   Ready note naming the sandbox.
   */
  const note = await readySandboxNote({
    alias: context.alias,
    name,
  },);
  /**
   Staging path on the host.
   */
  const stagePath = hostPathJoin({
    child: `download-${shortRandomId()}`,
    folder: note.folder,
  },);
  /**
   Removes the staging file when this scope ends, whether the copy answered or
   failed.
   */
  await using stagedCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await removeHostFile({
        alias: context.alias,
        os: context.os,
        path: stagePath,
      },);
    },
  };
  /**
   What the pull task answered.
   */
  const pulled = await runSandboxTask({
    alias: context.alias,
    folder: note.folder,
    operation: {
      guestPath,
      hostPath: stagePath,
      kind: 'pull',
      sandboxId: note.machineId,
    },
    taskName: sandboxTaskName(note.attempt,),
    winapp: context.winapp,
  },);
  if (pulled.timedOut || (pulled.status !== 0)) {
    throw new Error(`copying ${guestPath} out of Windows Sandbox ${name} on host ${context.alias} failed with status ${String(pulled.status,)}: ${pulled.stderr
      .trim()
      || pulled.stdout
        .trim()}`,);
  }
  return await readHostBinary({
    alias: context.alias,
    path: stagePath,
  },);
}

//endregion Copy
