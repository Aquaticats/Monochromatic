/**
 The bytes an add moved on the disk, read from its process tree the way the wrapper reads a process it watches, and what counts as
 work between two looks.

 The records these controls read are the shape `/proc/<pid>/io` and `/proc/<pid>/stat` have: the two `/io` lines are the wrapper's
 own (`read_bytes` and `write_bytes` in `package/git-policy/cli/src/native/push/push_progress_meter.rs`), and the `stat` line is one
 the kernel writes, with the program's name in parentheses before the fields.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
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
  type ProcessOfAnAddsTree,
  aTreeNoLookHasSeen,
  lookAtTheTreeOfAnAdd,
  movedSinceTheLookBefore,
} from '../dist/final/node/index.mjs';

//region The records of a process folder a control writes

/**
 A `/proc/<pid>/stat` line's fields after the program's name, which the kernel writes as the state, the parent and the rest.

 The twenty-second field of the whole line, `starttime`, is what the controls here put in `stat` so a look can say which process a
 number is; the fields between are the kernel's own and the controls leave them as a process that moved nothing would write them.
 */
const STAT_LINE = '12345 (a stand-in) S 1 12345 12345 0 -1 4194560 0 0 0 0 0 0 0 0 20 0 1 0 4711 0 0';

/**
 Writes one process's records into a folder standing in for `/proc`.

 @param folder - the process folder to write into, which stands in for `/proc`

 @param pid - the process the records are of

 @param readBytes - the bytes its `io` record says it caused to come from the block layer

 @param writeBytes - the bytes its `io` record says it caused to go there

 @param children - the processes the kernel's own record says it started

 @returns nothing, because the records are the whole effect

 @example
 ```ts
 await writeAProcess({ folder, pid: 12_345, readBytes: 0, writeBytes: 1_024 });
 ```
 */
async function writeAProcess({
  folder,
  pid,
  readBytes,
  writeBytes,
  children = '',
}: {
  readonly folder: string;
  readonly pid: number;
  readonly readBytes: number;
  readonly writeBytes: number;
  readonly children?: string;
},): Promise<void> {
  /**
   The process's own folder.
   */
  const processFolder = join(
    folder,
    String(pid,),
  );
  await mkdir(
    join(processFolder, 'task', String(pid,),),
    { recursive: true, },
  );
  await writeFile(
    join(processFolder, 'io',),
    `rchar: 999999\nwchar: 999999\nsyscr: 1\nsyscw: 1\nread_bytes: ${String(readBytes,)}\nwrite_bytes: ${String(writeBytes,)}\n`,
    'utf8',
  );
  await writeFile(
    join(processFolder, 'stat',),
    STAT_LINE,
    'utf8',
  );
  await writeFile(
    join(processFolder, 'task', String(pid,), 'children',),
    children,
    'utf8',
  );
}

/**
 A folder a control throws away.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-add-bytes-',),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        { recursive: true, force: true, },
      );
    },
  };
}

//endregion The records of a process folder a control writes

await describe({
  name: '',
  children: [
    describe({
      name: lookAtTheTreeOfAnAdd.name,
      children: [
        it({
          name: 'reads the bytes a process caused to come from the block layer and to go there, counting what a line to a pipe never moves',
          fn: async () => {
            await using folder = await makeFolder();
            await writeAProcess({
              folder: folder.path,
              pid: 12_345,
              readBytes: 4_096,
              writeBytes: 8_192,
            },);
            expect(await lookAtTheTreeOfAnAdd({
              rootPid: 12_345,
              processFolder: folder.path,
            },),).toEqual([{
              pid: 12_345,
              started: 4_711,
              bytes: 12_288,
            },],);
          },
        },),
        it({
          name: 'follows the processes a process started, which is where a copy of files does its work',
          fn: async () => {
            await using folder = await makeFolder();
            await writeAProcess({
              folder: folder.path,
              pid: 12_345,
              readBytes: 0,
              writeBytes: 0,
              children: '23456',
            },);
            await writeAProcess({
              folder: folder.path,
              pid: 23_456,
              readBytes: 1_024,
              writeBytes: 2_048,
            },);
            /**
             Every process of the tree, by its number.
             */
            const tree = await lookAtTheTreeOfAnAdd({
              rootPid: 12_345,
              processFolder: folder.path,
            },);
            expect(tree.map(function itsNumber(process: ProcessOfAnAddsTree,) {
              return process.pid;
            },),).toEqual([12_345, 23_456,],);
          },
        },),
        it({
          name: 'reads no process of a tree whose records are not there, which is a process that ended',
          fn: async () => {
            await using folder = await makeFolder();
            expect(await lookAtTheTreeOfAnAdd({
              rootPid: 999_999,
              processFolder: folder.path,
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: movedSinceTheLookBefore.name,
      children: [
        it({
          name: 'counts a process it has not seen as work, because a tree read late would otherwise look still',
          fn: async () => {
            /**
             What the first look at a tree says.
             */
            const look = movedSinceTheLookBefore({
              tree: aTreeNoLookHasSeen(),
              processes: [{
                pid: 12_345,
                started: 7,
                bytes: 0,
              },],
            },);
            expect(look.moved,).toBe(true,);
          },
        },),
        it({
          name: 'counts no work when no process moved a byte since the look before',
          fn: async () => {
            /**
             What the first look saw.
             */
            const first = movedSinceTheLookBefore({
              tree: aTreeNoLookHasSeen(),
              processes: [{
                pid: 12_345,
                started: 7,
                bytes: 4_096,
              },],
            },);
            /**
             What the next look says of a tree that moved nothing.
             */
            const next = movedSinceTheLookBefore({
              tree: first.tree,
              processes: [{
                pid: 12_345,
                started: 7,
                bytes: 4_096,
              },],
            },);
            expect(next.moved,).toBe(false,);
          },
        },),
        it({
          name: 'counts work when a process moved more bytes, and when the kernel gave the number to another process',
          fn: async () => {
            /**
             What the first look saw.
             */
            const first = movedSinceTheLookBefore({
              tree: aTreeNoLookHasSeen(),
              processes: [{
                pid: 12_345,
                started: 7,
                bytes: 4_096,
              },],
            },);
            expect(movedSinceTheLookBefore({
              tree: first.tree,
              processes: [{
                pid: 12_345,
                started: 7,
                bytes: 8_192,
              },],
            },).moved,).toBe(true,);
            // A process the kernel started again at that number is another process, and its bytes are work.
            expect(movedSinceTheLookBefore({
              tree: first.tree,
              processes: [{
                pid: 12_345,
                started: 8,
                bytes: 0,
              },],
            },).moved,).toBe(true,);
          },
        },),
        it({
          name: 'counts no work for a process that ended, whose bytes are gone with it',
          fn: async () => {
            /**
             What the first look saw.
             */
            const first = movedSinceTheLookBefore({
              tree: aTreeNoLookHasSeen(),
              processes: [
                {
                  pid: 12_345,
                  started: 7,
                  bytes: 4_096,
                },
                {
                  pid: 23_456,
                  started: 7,
                  bytes: 4_096,
                },
              ],
            },);
            expect(movedSinceTheLookBefore({
              tree: first.tree,
              processes: [{
                pid: 12_345,
                started: 7,
                bytes: 4_096,
              },],
            },).moved,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
