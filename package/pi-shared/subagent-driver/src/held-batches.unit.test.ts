/**
 The queue of held batches: the order a pass reads the files in, the name each file carries, the file a hold writes, and the file a
 started batch moves.

 Every folder is one of the test's own under its temporary folder, and nothing here starts a batch or asks a manager.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  utimes,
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
  batchNameOfHeldFile,
  heldBatchesIn,
  heldBatchesOf,
  heldFileLeftLineOf,
  holdBatch,
  isHeldFileName,
  markBatchStarted,
  orderOfHeldFile,
} from '../dist/final/node/index.mjs';

/**
 A waiting folder and a started folder, in a folder the test throws away.

 @param names - the files the waiting folder is written with, by name and content

 @returns the two folders and how to remove them

 @example
 ```ts
 await using folders = await makeFolders({ names: { '98-a': 'a' }, },);
 ```
 */
async function makeFolders({
  names,
}: {
  readonly names: Readonly<Record<string, string>>;
}): Promise<{
  readonly waiting: string;
  readonly started: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder both folders live in.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-held-batches-',),);
  /**
   The folder of held batches.
   */
  const waiting = join(path, 'waiting',);
  /**
   The folder a started batch's file moves to.
   */
  const started = join(path, 'started',);
  await mkdir(waiting, { recursive: true, },);
  await mkdir(started, { recursive: true, },);
  await Promise.all(Object.entries(names,)
    .map(async function writeOne([name, content,],) {
      await writeFile(join(waiting, name,), content,);
    },));
  return {
    waiting,
    started,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: orderOfHeldFile.name,
      children: [
        it({
          name: 'reads the number a held file\'s name begins with, and nothing from a name that begins with none',
          fn: async () => {
            expect(orderOfHeldFile({ file: '98-a-round', },),).toEqual({ order: 98, },);
            expect(orderOfHeldFile({ file: '100-a-round', },),).toEqual({ order: 100, },);
            expect(orderOfHeldFile({ file: 'no-number-a-round', },),).toEqual({},);
            expect(orderOfHeldFile({ file: '-a-round', },),).toEqual({},);
            expect(orderOfHeldFile({ file: 'x7-a-round', },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: isHeldFileName.name,
      children: [
        it({
          name: 'skips a dotted name, which is a file another writer is making',
          fn: async () => {
            expect(isHeldFileName({ name: '98-a', },),).toBe(true,);
            expect(isHeldFileName({ name: '.98-a', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: heldBatchesOf.name,
      children: [
        it({
          name: 'starts order 100 after 98 and 99, which sorting the names as text does not',
          fn: async () => {
            /**
             The queue, in the order the folder lists it.
             */
            const held = heldBatchesOf({
              names: ['100-c', '98-a', '99-b', '.97-being-written',],
              batchNames: { '100-c': 'c', '98-a': 'a', '99-b': 'b', },
              waitedSeconds: { '100-c': 5, '98-a': 5, '99-b': 5, },
            },);
            expect(held.map(function fileOf(batch,) {
              return batch.file;
            },),).toEqual(['98-a', '99-b', '100-c',],);
          },
        },),
        it({
          name: 'starts a file whose name carries no order after every file that has one',
          fn: async () => {
            expect(heldBatchesOf({
              names: ['a-round', '7-b',],
              batchNames: { 'a-round': 'a', '7-b': 'b', },
              waitedSeconds: {},
            },)
              .map(function fileOf(batch,) {
                return batch.file;
              },),).toEqual(['7-b', 'a-round',],);
          },
        },),
        it({
          name: 'reads a file\'s content as the batch\'s name, with the line ending a writer left out',
          fn: async () => {
            expect(heldBatchesOf({
              names: ['98-a',],
              batchNames: { '98-a': 'a-round\n', },
              waitedSeconds: { '98-a': 620, },
            },),).toEqual([{
              file: '98-a',
              batch: 'a-round',
              order: 98,
              waitedSeconds: 620,
            },],);
          },
        },),
      ],
    },),
    describe({
      name: heldBatchesIn.name,
      children: [
        it({
          name: 'reads the folder as it stands, with each file\'s own name, content and age',
          fn: async () => {
            await using folders = await makeFolders({ names: {
              '98-a-round': 'a-round\n',
              '99-b-round': 'b-round\n',
              '.100-c-being-written': 'c-round\n',
            }, },);
            /**
             The clock the age is read from, which is the clock the files' own times are written on.
             */
            const nowMilliseconds = Date.now();
            await utimes(join(folders.waiting, '98-a-round',), new Date(nowMilliseconds - 620_000,), new Date(nowMilliseconds - 620_000,),);
            await utimes(join(folders.waiting, '99-b-round',), new Date(nowMilliseconds - 3_600_000,), new Date(nowMilliseconds - 3_600_000,),);
            /**
             The queue.
             */
            const held = await heldBatchesIn({
              folder: folders.waiting,
              nowMilliseconds,
            },);
            expect(held.map(function fileOf(batch,) {
              return batch.file;
            },),).toEqual(['98-a-round', '99-b-round',],);
            expect(held[0]?.batch,).toBe('a-round',);
            expect(held[0]?.waitedSeconds,).toBeGreaterThanOrEqual(619,);
            expect(held[0]?.waitedSeconds,).toBeLessThanOrEqual(621,);
            expect(held[1]?.waitedSeconds,).toBeGreaterThanOrEqual(3_600,);
          },
        },),
        it({
          name: 'makes a waiting folder the day-old scratch cleaner removed while it stood empty, and reads it as an empty queue',
          fn: async () => {
            await using folders = await makeFolders({ names: {}, },);
            // systemd-tmpfiles ages a directory by its access and modification times only (`man 5 tmpfiles.d`, the age-by
            //  default `abcmABM`), so an empty waiting folder nobody wrote into for a day is removed whole, as the folder of
            //  2026-12-01 was at 05:24 on 2026-12-06.
            await rm(folders.waiting, { recursive: true, },);
            expect(await heldBatchesIn({
              folder: folders.waiting,
              nowMilliseconds: Date.now(),
            },),).toEqual([],);
            expect(await readdir(folders.waiting,),).toEqual([],);
          },
        },),
        it({
          name: 'reads a folder of no held batch as an empty queue',
          fn: async () => {
            await using folders = await makeFolders({ names: {}, },);
            expect(await heldBatchesIn({
              folder: folders.waiting,
              nowMilliseconds: Date.now(),
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: batchNameOfHeldFile.name,
      children: [
        it({
          name: 'reads the name a held file gives, and nothing for a file that has left the folder',
          fn: async () => {
            await using folders = await makeFolders({ names: { '98-a-round': 'a-round\n', }, },);
            expect(await batchNameOfHeldFile({
              folder: folders.waiting,
              file: '98-a-round',
            },),).toEqual({ batch: 'a-round', },);
            expect(await batchNameOfHeldFile({
              folder: folders.waiting,
              file: '99-gone',
            },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: holdBatch.name,
      children: [
        it({
          name: 'writes one held file whose content is the batch\'s name, under a name no pass reads while it is written',
          fn: async () => {
            await using folders = await makeFolders({ names: {}, },);
            await holdBatch({
              folder: folders.waiting,
              order: '98',
              batch: 'a-round',
            },);
            expect(await readdir(folders.waiting,),).toEqual(['98-a-round',],);
            expect(await readFile(join(folders.waiting, '98-a-round',), 'utf8',),).toBe('a-round\n',);
          },
        },),
      ],
    },),
    describe({
      name: markBatchStarted.name,
      children: [
        it({
          name: 'moves a started batch\'s file out of the waiting folder and leaves the folder it moved to holding it',
          fn: async () => {
            await using folders = await makeFolders({ names: { '98-a-round': 'a-round\n', }, },);
            await markBatchStarted({
              waitingFolder: folders.waiting,
              startedFolder: folders.started,
              file: '98-a-round',
            },);
            expect(await readdir(folders.waiting,),).toEqual([],);
            expect(await readdir(folders.started,),).toEqual(['98-a-round',],);
            expect(await readFile(join(folders.started, '98-a-round',), 'utf8',),).toBe('a-round\n',);
          },
        },),
      ],
    },),
    describe({
      name: heldFileLeftLineOf.name,
      children: [
        it({
          name: 'names the file and says nothing is started for it',
          fn: async () => {
            expect(heldFileLeftLineOf({ file: '98-a-round', },),).toBe('the held file 98-a-round left the folder after this pass listed it; nothing is started for it',);
          },
        },),
      ],
    },),
  ],
},);
