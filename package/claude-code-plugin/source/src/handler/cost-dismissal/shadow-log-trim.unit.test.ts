/**
 Tests for the shadow log's size bound and the trim that keeps it.

 The writer's own suite holds the three controls the owner's rule turns on:
 an append with no new hit writes no bytes, a log past the bound is trimmed to
 whole newest records, and an append beside the trim loses nothing. This file
 holds the bound itself: where its numbers come from, what a trim does to a log
 at each edge, and the two cases where the log changed between the trim's read and
 its rename.
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { DEFAULT_LOG_MAX_AGE_DAYS, } from '@monochromatic-dev/logger-core/ts/sink/file-retention-policy.ts';
import {
  appendFile,
  copyFile,
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  rename,
  rmdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  MEASURED_HITS_ONLY_BYTES_PER_DAY,
  SHADOW_LOG_KEPT_BYTES,
  SHADOW_LOG_KEPT_DAYS,
  SHADOW_LOG_MAX_BYTES,
  trimShadowLog,
} from './shadow-log-trim.ts';
import { SHADOW_TAIL_BYTES, } from './shadow-record.ts';

/**
 Scratch directory for this suite's shadow logs, removed when this module's
 scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'shadow-log-trim-',),);

/** Fixture root this suite shares; `scratchDirectory` owns its removal. */
const SCRATCH = scratchDirectory.path;

/**
 A log's planted size as a multiple of the size one trim keeps, so every planted
 log is past the bound whatever day's hits its records hold.
 */
const PLANTED_MULTIPLE_OF_THE_KEPT_SIZE = 4;

/**
 Bytes a fixture log is planted with.
 */
const PLANTED_LOG_BYTES = SHADOW_LOG_KEPT_BYTES * PLANTED_MULTIPLE_OF_THE_KEPT_SIZE;

/**
 Builds one planted record line, carrying a hit of its own.

 @param index - Position of the record in the planted log

 @returns the record's line, without its newline

 @example
 ```ts
 recordLine(0);
 ```
 */
function recordLine(index: number,): string {
  return JSON.stringify({
    sessionId: 'trim-fixture',
    time: '2026-12-01T00:00:00.000Z',
    transcriptPath: join(
      SCRATCH,
      'transcript.jsonl',
    ),
    hookEvent: 'pre_tool_use',
    textBlocks: 1,
    hits: [{ pattern: 'size-dismissal', blockHash: `trim-block-${String(index,)}`, sentenceIndex: index, },],
  },);
}

/**
 Writes a log of whole planted records until it holds at least the given bytes.

 @param options - Log to write and the byte size it must reach

 @returns the planted lines, oldest first

 @example
 ```ts
 await plantLog({ logPath: '/scratch/past-the-bound.jsonl', bytes: 4_000_000 });
 ```
 */
async function plantLog(
  {
    logPath,
    bytes,
  }: {
    readonly logPath: string;
    readonly bytes: number;
  },
): Promise<readonly string[]> {
  /**
   Planted lines, oldest first.
   */
  const planted: string[] = [];
  /**
   Bytes the planted lines take so far.
   */
  let plantedBytes = 0;
  for (let index = 0; plantedBytes < bytes; index += 1) {
    /**
     Record line for this position in the planted log.
     */
    const line = recordLine(index,);
    planted.push(line,);
    plantedBytes += Buffer.byteLength(line,) + 1;
  }
  await writeFile(
    logPath,
    `${planted.join('\n',)}\n`,
    'utf8',
  );
  return planted;
}

/**
 Reads a log's non-empty lines.

 @param logPath - Shadow log to read

 @returns the log's lines, oldest first

 @example
 ```ts
 await logLines('/scratch/shadow.jsonl');
 ```
 */
async function logLines(logPath: string,): Promise<readonly string[]> {
  return (await readFile(
    logPath,
    'utf8',
  )).split('\n',)
    .filter(function isNonEmpty(line,) {
      return line !== '';
    },);
}

/**
 What a trim learns about the file standing at the log's path, as the trim takes it.
 */
type LogIdentity = {
  /**
   Byte size of the file.
   */
  readonly size: number;

  /**
   Device the file lives on.
   */
  readonly device: number;

  /**
   Inode number of the file.
   */
  readonly inode: number;
};

/**
 Answers the size and identity of the file standing at a path.

 A case hands this answer to a trim in place of the trim's own read of the path,
 so the case can change the log in the window between the trim's read and its
 rename and then report what it actually left there.

 @param logPath - path whose file to inspect

 @returns size and identity of the file at the path

 @example
 ```ts
 await logIdentityOf('/scratch/shadow.jsonl');
 ```
 */
async function logIdentityOf(logPath: string,): Promise<LogIdentity> {
  /**
   Metadata of the file standing at the path now.
   */
  const fileStat = await stat(logPath,);
  return {
    size: fileStat.size,
    device: fileStat.dev,
    inode: fileStat.ino,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the size bound',
      children: [
        it({
          name: 'is the measured rate times the logger retention, with a day of headroom above it',
          fn: async () => {
            expect(SHADOW_LOG_KEPT_DAYS,)
              .toBe(DEFAULT_LOG_MAX_AGE_DAYS,);
            expect(SHADOW_LOG_KEPT_BYTES,)
              .toBe(MEASURED_HITS_ONLY_BYTES_PER_DAY * SHADOW_LOG_KEPT_DAYS,);
            expect(SHADOW_LOG_MAX_BYTES,)
              .toBe(MEASURED_HITS_ONLY_BYTES_PER_DAY * (SHADOW_LOG_KEPT_DAYS + 1),);
          },
        },),
        it({
          name: 'keeps the window one tail read of the log reaches',
          fn: async () => {
            expect(SHADOW_LOG_KEPT_BYTES,)
              .toBeGreaterThanOrEqual(SHADOW_TAIL_BYTES,);
          },
        },),
      ],
    },),

    describe({
      name: trimShadowLog.name,
      children: [
        it({
          name: 'leaves a log inside the bound byte for byte',
          fn: async () => {
            const logPath = join(
              SCRATCH,
              'inside-the-bound.jsonl',
            );
            /**
             Planted text, written whole.
             */
            const text = `${recordLine(0,)}\n${recordLine(1,)}\n`;
            await writeFile(
              logPath,
              text,
              'utf8',
            );

            const trim = await trimShadowLog({ logPath, },);

            expect(trim.trimmed,)
              .toBe(false,);
            expect(trim.bytesBefore,)
              .toBe(Buffer.byteLength(
                text,
                'utf8',
              ),);
            expect(await readFile(
              logPath,
              'utf8',
            ),)
              .toBe(text,);
          },
        },),

        it({
          name: 'keeps the newest whole records and drops every record before them',
          fn: async () => {
            const logPath = join(
              SCRATCH,
              'past-the-bound.jsonl',
            );
            /**
             Planted lines, oldest first.
             */
            const planted = await plantLog({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Byte size of the planted log, before the trim.
             */
            const sizeBefore = (await stat(logPath,)).size;

            const trim = await trimShadowLog({ logPath, },);

            expect(trim.trimmed,)
              .toBe(true,);
            expect(trim.bytesBefore,)
              .toBe(sizeBefore,);
            expect(trim.bytesAfter,)
              .toBeLessThanOrEqual(SHADOW_LOG_KEPT_BYTES,);
            expect((await stat(logPath,)).size,)
              .toBe(trim.bytesAfter,);
            /**
             Lines the trimmed log holds, oldest first.
             */
            const kept = await logLines(logPath,);
            expect(kept.length,)
              .toBeLessThan(planted.length,);
            for (const line of kept) {
              expect(planted,)
                .toContain(line,);
            }
            expect(kept.at(-1,),)
              .toBe(planted.at(-1,),);
          },
        },),

        it({
          name: 'answers a window whose first bytes are a partial record with whole records only',
          fn: async () => {
            const logPath = join(
              SCRATCH,
              'a-partial-leading-record.jsonl',
            );
            /**
             Planted lines, oldest first, each one a whole record.
             */
            const planted = await plantLog({ logPath, bytes: PLANTED_LOG_BYTES, },);

            await trimShadowLog({ logPath, },);

            /**
             Lines the trimmed log holds, oldest first.
             */
            const kept = await logLines(logPath,);
            expect(kept[0],)
              .toBeDefined();
            for (const line of kept) {
              let parsed: unknown;
              try {
                parsed = JSON.parse(line,);
              } catch (error) {
                throw new Error(
                  `the trim left a partial record: ${line.slice(
                    0,
                    40,
                  )}`,
                  { cause: error, },
                );
              }
              expect(parsed,)
                .toBeDefined();
            }
            expect(planted,)
              .toContain(kept[0],);
          },
        },),

        it({
          name: 'drops a write that never finished at the log end',
          fn: async () => {
            const logPath = join(
              SCRATCH,
              'a-write-that-never-finished.jsonl',
            );
            await plantLog({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Fragment of a record a killed writer left without its newline.
             */
            const fragment = '{"sessionId":"torn","hits":[';
            await writeFile(
              logPath,
              fragment,
              { encoding: 'utf8', flag: 'a', },
            );

            const trim = await trimShadowLog({ logPath, },);

            expect(trim.trimmed,)
              .toBe(true,);
            /**
             Log text the trim left, which must end on a whole record.
             */
            const text = await readFile(
              logPath,
              'utf8',
            );
            expect(text.endsWith('\n',),)
              .toBe(true,);
            expect(text.includes(fragment,),)
              .toBe(false,);
          },
        },),

        it({
          name: 'answers no change when no log exists yet',
          fn: async () => {
            const logPath = join(
              SCRATCH,
              'no-log-yet',
              'shadow.jsonl',
            );

            const trim = await trimShadowLog({ logPath, },);

            expect(trim.trimmed,)
              .toBe(false,);
            expect(trim.bytesBefore,)
              .toBe(0,);
          },
        },),

        //region A log that changed under the trim

        it({
          name: 'stands down when an append landed between its read and its rename',
          fn: async () => {
            /**
             Folder holding this case's log and nothing else.
             */
            const folder = join(
              SCRATCH,
              'an-append-under-the-trim',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            /**
             Planted records, oldest first.
             */
            const planted = await plantLog({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Byte size of the planted log, before the append.
             */
            const sizeBefore = (await stat(logPath,)).size;
            /**
             Inode of the file the trim read, which a rewrite would replace.
             */
            const inodeBefore = (await stat(logPath,)).ino;
            /**
             One whole record another writer appends after the trim read its
             window, appended without the log's lock: a writer that ignores the
             lock appends exactly this way.
             */
            const appendedLine = recordLine(planted.length,);
            /**
             Byte size of the log the trim found at the path just before its rename.
             */
            let sizeAtTheCheck = 0;

            const trim = await trimShadowLog({
              logPath,
              readCurrentIdentity: async function appendThenAnswer({ logPath: path, },) {
                await appendFile(
                  path,
                  `${appendedLine}\n`,
                  'utf8',
                );
                sizeAtTheCheck = (await stat(path,)).size;
                return await logIdentityOf(path,);
              },
            },);

            expect(trim.bytesBefore,)
              .toBe(sizeBefore,);
            expect(await readFile(
              logPath,
              'utf8',
            ),)
              .toBe(`${planted.join('\n',)}\n${appendedLine}\n`,);
            expect(trim.trimmed,)
              .toBe(false,);
            expect(trim.bytesAfter,)
              .toBe(sizeAtTheCheck,);
            expect((await stat(logPath,)).ino,)
              .toBe(inodeBefore,);
            expect(await readdir(folder,),)
              .toEqual(['shadow.jsonl',],);
          },
        },),

        it({
          name: 'stands down when another trim put a file of the same size at the path',
          fn: async () => {
            /**
             Folder holding this case's log and nothing else.
             */
            const folder = join(
              SCRATCH,
              'a-file-of-the-same-size',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            /**
             Planted records, oldest first.
             */
            const planted = await plantLog({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Byte size of the planted log, which the replacement keeps.
             */
            const sizeBefore = (await stat(logPath,)).size;
            /**
             Inode of the file the trim read.
             */
            const inodeBefore = (await stat(logPath,)).ino;
            /**
             Path the replacement file is written at before it replaces the log.
             */
            const replacementPath = `${logPath}.replacement`;
            /**
             Inode of the file the replacement put at the path.
             */
            let replacementInode = 0;

            const trim = await trimShadowLog({
              logPath,
              readCurrentIdentity: async function replaceThenAnswer({ logPath: path, },) {
                await copyFile(
                  path,
                  replacementPath,
                );
                await rename(
                  replacementPath,
                  path,
                );
                replacementInode = (await stat(path,)).ino;
                return await logIdentityOf(path,);
              },
            },);

            expect((await stat(logPath,)).ino,)
              .toBe(replacementInode,);
            expect(trim.trimmed,)
              .toBe(false,);
            expect(trim.bytesAfter,)
              .toBe(sizeBefore,);
            expect(await readFile(
              logPath,
              'utf8',
            ),)
              .toBe(`${planted.join('\n',)}\n`,);
            expect(replacementInode,)
              .not.toBe(inodeBefore,);
            expect(await readdir(folder,),)
              .toEqual(['shadow.jsonl',],);
          },
        },),

        //endregion A log that changed under the trim

        it({
          name: 'leaves a log past the bound untrimmed when another holder keeps the lock past the budget',
          fn: async () => {
            /**
             Folder holding this case's log and its foreign lock.
             */
            const folder = join(
              SCRATCH,
              'a-lock-kept-past-the-budget',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            /**
             Planted lines, oldest first.
             */
            const planted = await plantLog({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Lock directory a foreign holder keeps, past the short budget but
             not yet stale.
             */
            const lockPath = `${logPath}.lock`;
            await mkdir(lockPath,);

            const trim = await trimShadowLog({
              logPath,
              bounds: {
                staleMs: 60_000,
                retryBudgetMs: 40,
                retryIntervalMs: 5,
              },
            },);

            expect(trim.trimmed,)
              .toBe(false,);
            expect(await readFile(
              logPath,
              'utf8',
            ),)
              .toBe(`${planted.join('\n',)}\n`,);
            expect((await stat(lockPath,)).isDirectory(),)
              .toBe(true,);
            await rmdir(lockPath,);
          },
        },),
        it({
          name: 'releases the lock it took',
          fn: async () => {
            /**
             Folder holding this case's log and nothing else.
             */
            const folder = join(
              SCRATCH,
              'the-lock-it-took',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            await plantLog({ logPath, bytes: PLANTED_LOG_BYTES, },);

            await trimShadowLog({ logPath, },);

            expect(await readdir(folder,),)
              .toEqual(['shadow.jsonl',],);
          },
        },),
      ],
    },),
  ],
},);
