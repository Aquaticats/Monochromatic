/**
 What mounting any imitated storage shares: what it gives back, and the helpers both families use.

 @packageDocumentation
 */

import { spawn, } from 'node:child_process';
import { writeFileSync, } from 'node:fs';

import { runHoldingEventLoop, } from './shell.ts';

/**
 A mounted storage: where the library lies, where the program under test keeps its own files, where the library is
 changed from "elsewhere" (a network folder's server, else the folder itself), how to empty the page cache, how to cut
 the network and how to take the storage away again.
 */
export type Mounted = {
  readonly library: string;
  readonly elsewhere: string;
  readonly home: string;
  readonly dropCaches: () => void;
  readonly hang: (ms: number,) => void;
  readonly unmount: () => Promise<void>;
};

/**
 Starts a program that keeps running beside the run, in a process group of its own: a server may signal its whole group
 as it stops, as `smbd` does, which would end the run that stops it.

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
    {
      // A session and process group of its own, away from the run's.
      detached: true,
      stdio: [
        'ignore',
        'ignore',
        'inherit',
      ],
    },
  );
  return function stop(): void {
    child.kill('SIGTERM',);
  };
}

/**
 Empties the kernel's page cache, so the next start reads from the storage.

 @example
 ```ts
 dropPageCache();
 ```
 */
export function dropPageCache(): void {
  // Holding the event loop: one start's recording may be running, and its click follows right after.
  runHoldingEventLoop({
    command: 'sync',
    args: [],
  },);
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- part of the step before a measured click; see doc/synchronous-calls-in-the-imitated-storages.md
  writeFileSync(
    '/proc/sys/vm/drop_caches',
    '3',
  );
}
