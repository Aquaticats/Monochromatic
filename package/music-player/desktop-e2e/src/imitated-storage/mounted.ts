/**
 What mounting any imitated storage shares: what it gives back, and the helpers both families use.

 @packageDocumentation
 */

import { spawn, } from 'node:child_process';
import { writeFile, } from 'node:fs/promises';

import { run, } from './shell.ts';

/**
 A mounted storage: where the music lies, where the app keeps its own files, and how to change what is in it from
 "elsewhere" and how to take it away again.
 */
export type Mounted = {
  readonly music: string;
  readonly home: string;
  readonly dropCaches: () => Promise<void>;
  readonly hang: (ms: number,) => void;
  readonly unmount: () => Promise<void>;
};

/**
 Starts a program that keeps running beside the run.

 @returns a function that stops the program

 @example
 ```ts
 const stop = background({ command: 'sleep', args: ['60',], },);
 ```
 */
export function background(
  {
    command,
    args,
  }: {
    readonly command: string;
    readonly args: readonly string[]
  },
): () => void {
  /**
   The running program.
   */
  const child = spawn(
    command,
    [...args,],
    { stdio: [
      'ignore',
      'ignore',
      'inherit',
    ], },
  );
  return function stop(): void {
    child.kill('SIGTERM',);
  };
}

/**
 Empties the kernel's page cache, so the next start reads from the storage.

 @example
 ```ts
 await dropPageCache();
 ```
 */
export async function dropPageCache(): Promise<void> {
  await run({
    command: 'sync',
    args: [],
  },);
  await writeFile(
    '/proc/sys/vm/drop_caches',
    '3',
  );
}
