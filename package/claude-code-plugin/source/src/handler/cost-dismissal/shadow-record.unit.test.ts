import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { DEFAULT_LOG_MAX_AGE_DAYS, } from '@monochromatic-dev/logger-core/ts/sink/file-retention-policy.ts';
import {
  mkdtempDisposable,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import type { CostDismissalHit, } from './detect.ts';

import { SIZE_DISMISSAL, } from './patterns.ts';
import {
  appendShadowRecord,
  readRecordedKeys,
  readShadowLogTail,
  SEEN_LOG_LINES,
  SHADOW_TAIL_BYTES,
  type CostDismissalRecord,
} from './shadow-record.ts';

/**
 Scratch directory for this suite's shadow logs, removed when this module's
 scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'shadow-record-',),);

/** Fixture root this suite shares; `scratchDirectory` owns its removal. */
const SCRATCH = scratchDirectory.path;

/**
 Hook events two concurrent observations can share.
 */
const ONE_EVENT = 'pre_tool_use' as const;

/**
 Records a control plants beyond the de-duplication window,
 so the oldest of them lies outside it.
 */
const RECORDS_BEYOND_THE_WINDOW = 8;

/**
 Bytes a day of hits-only records took in the log the size bound was measured
 on.

 `shadow-log-trim.ts` names the pass, the log and the span this figure comes
 from: 1,485,513 bytes of hit records over 15.362746 days.
 */
const MEASURED_HITS_ONLY_BYTES_PER_DAY = 96_696;

/**
 Bytes a fixture log is planted with.

 Four times the two weeks of hit records a trim keeps
 (`DEFAULT_LOG_MAX_AGE_DAYS`), so a planted log is three days past the bound
 however the writer weights its own day of headroom.
 */
const PLANTED_LOG_BYTES = MEASURED_HITS_ONLY_BYTES_PER_DAY * DEFAULT_LOG_MAX_AGE_DAYS * 4;

/**
 Hits one control's concurrent appends each carry, so a lost append is named.
 */
const CONCURRENT_HIT_COUNT = 3;

/**
 Builds one shadow record carrying the given hits under one event.

 @param hookEvent - Event whose view the record belongs to

 @param hits - Hits the observation found

 @returns the record to append

 @example
 ```ts
 buildRecord({ hookEvent: 'post_tool_use', hits: [hit], });
 ```
 */
function buildRecord(
  {
    hookEvent,
    hits,
  }: {
    readonly hookEvent: string;
    readonly hits: readonly CostDismissalHit[];
  },
): CostDismissalRecord {
  return {
    sessionId: 'fixture-session',
    time: '2026-11-01T00:00:00.000Z',
    transcriptPath: join(
      SCRATCH,
      'fixture-transcript.jsonl',
    ),
    hookEvent,
    textBlocks: 1,
    hits,
  };
}

/**
 Reads every hit a log carries, across records.

 @param logPath - Shadow log to read

 @returns hits in append order

 @example
 ```ts
 await readLogHits('/scratch/shadow.jsonl');
 ```
 */
async function readLogHits(logPath: string,): Promise<CostDismissalHit[]> {
  /**
   Log text written by the appends under test.
   */
  const raw = await readFile(
    logPath,
    'utf8',
  );
  /**
   Hits across every record line, in append order.
   */
  const hits: CostDismissalHit[] = [];
  for (const line of raw.split('\n',)) {
    if (line === '') continue;
    const record = JSON.parse(line,) as CostDismissalRecord;
    hits.push(...record.hits,);
  }
  return hits;
}

/**
 Builds one record whose single hit names its place in a planted log.

 @param index - Position of the record in the planted log

 @returns the record to plant

 @example
 ```ts
 plantableRecord(0);
 ```
 */
function plantableRecord(index: number,): CostDismissalRecord {
  return buildRecord({
    hookEvent: ONE_EVENT,
    hits: [{ pattern: SIZE_DISMISSAL, blockHash: `planted-block-${String(index,)}`, sentenceIndex: index, },],
  },);
}

/**
 Builds the de-duplication key the hit of one planted record carries.

 @param index - Position of the record in the planted log

 @returns the key `readRecordedKeys` answers for that record's hit

 @example
 ```ts
 keyOfPlantedRecord(0);
 ```
 */
function keyOfPlantedRecord(index: number,): string {
  return `planted-block-${String(index,)}:${String(index,)}:${SIZE_DISMISSAL}:${ONE_EVENT}`;
}

/**
 Writes records to a log as the writer writes its lines, without its lock.

 @param options - Log to write and the records to write, in append order

 @example
 ```ts
 await plantRecords({ logPath: '/scratch/planted.jsonl', records: [plantableRecord(0)] });
 ```
 */
async function plantRecords(
  {
    logPath,
    records,
  }: {
    readonly logPath: string;
    readonly records: readonly CostDismissalRecord[];
  },
): Promise<void> {
  await writeFile(
    logPath,
    records.map(function lineOf(record,) {
      return `${JSON.stringify(record,)}\n`;
    },).join('',),
    'utf8',
  );
}

/**
 Writes a log of whole planted records until it holds at least the given bytes.

 @param options - Log to write and the byte size it must reach

 @returns the planted records, oldest first

 @example
 ```ts
 await plantLogToBytes({ logPath: '/scratch/past-the-bound.jsonl', bytes: 5_000_000 });
 ```
 */
async function plantLogToBytes(
  {
    logPath,
    bytes,
  }: {
    readonly logPath: string;
    readonly bytes: number;
  },
): Promise<readonly CostDismissalRecord[]> {
  /**
   Planted records, oldest first.
   */
  const planted: CostDismissalRecord[] = [];
  /**
   Bytes the planted lines take so far.
   */
  let plantedBytes = 0;
  for (let index = 0; plantedBytes < bytes; index += 1) {
    /**
     Record for this position in the planted log.
     */
    const record = plantableRecord(index,);
    planted.push(record,);
    plantedBytes += Buffer.byteLength(
      `${JSON.stringify(record,)}\n`,
      'utf8',
    );
  }
  await plantRecords({ logPath, records: planted, },);
  return planted;
}

/**
 Reads a log's records, refusing a line that is not a whole record.

 A trim that cut inside a record leaves a fragment a whole-record read refuses,
 which is how a control sees a partial record instead of a parse error.

 @param logPath - Shadow log to read

 @returns the log's records, oldest first

 @throws when a line is a fragment of a record rather than a whole one

 @example
 ```ts
 await readWholeRecords('/scratch/shadow.jsonl');
 ```
 */
async function readWholeRecords(logPath: string,): Promise<CostDismissalRecord[]> {
  /**
   Log text as the writer left it.
   */
  const raw = await readFile(
    logPath,
    'utf8',
  );
  /**
   Whole records found so far.
   */
  const records: CostDismissalRecord[] = [];
  for (const [index, line,] of raw.split('\n',)
    .entries()) {
    if (line === '') continue;
    try {
      records.push(JSON.parse(line,) as CostDismissalRecord,);
    } catch (error) {
      throw new Error(
        `line ${String(index,)} of ${logPath} is not a whole record: ${line.slice(
          0,
          40,
        )}`,
        { cause: error, },
      );
    }
  }
  return records;
}

/**
 Builds the single hit one control's append carries.

 @param blockHash - hash naming the block the hit sits in

 @returns the hit to record

 @example
 ```ts
 controlHit('the-newest-hit');
 ```
 */
function controlHit(blockHash: string,): CostDismissalHit {
  return {
    pattern: SIZE_DISMISSAL,
    blockHash,
    sentenceIndex: 0,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: appendShadowRecord.name,
      children: [
        //region Concurrent appends

        it({
          name: 'records one hit once across concurrent appends',
          fn: async () => {
            /**
             Log the two concurrent appends share.
             */
            const logPath = join(
              SCRATCH,
              'concurrent.jsonl',
            );
            /**
             One observation carrying a single hit,
             which both appends see identically.
             */
            const record = buildRecord({
              hookEvent: ONE_EVENT,
              hits: [{ pattern: SIZE_DISMISSAL, blockHash: 'concurrent-block', sentenceIndex: 0, },],
            },);
            await Promise.all([
              appendShadowRecord({ record, logPath, }),
              appendShadowRecord({ record, logPath, }),
            ]);
            /**
             Hits the log actually carries after both appends.
             */
            const loggedHits = await readLogHits(logPath,);
            expect(loggedHits.length,)
              .toBe(record.hits.length,);
          },
        },),

        //endregion Concurrent appends

        //region Sequential appends

        it({
          name: 'drops a hit an earlier record already carries',
          fn: async () => {
            /**
             Log the two sequential appends share.
             */
            const logPath = join(
              SCRATCH,
              'sequential.jsonl',
            );
            /**
             One observation carrying a single hit,
             appended twice in turn.
             */
            const record = buildRecord({
              hookEvent: ONE_EVENT,
              hits: [{ pattern: SIZE_DISMISSAL, blockHash: 'sequential-block', sentenceIndex: 1, },],
            },);
            await appendShadowRecord({ record, logPath, });
            await appendShadowRecord({ record, logPath, });
            /**
             Hits the log actually carries after both appends.
             */
            const loggedHits = await readLogHits(logPath,);
            expect(loggedHits.length,)
              .toBe(record.hits.length,);
          },
        },),

        it({
          name: 'keeps a separate view per hook event',
          fn: async () => {
            /**
             Log the two event views share.
             */
            const logPath = join(
              SCRATCH,
              'per-event.jsonl',
            );
            /**
             Hook events whose views stay independent.
             */
            const hookEvents = ['pre_tool_use', 'post_tool_use',] as const;
            /**
             One hit shape both events observe.
             */
            const hits = [{ pattern: SIZE_DISMISSAL, blockHash: 'per-event-block', sentenceIndex: 0, },] as const;
            await Promise.all(hookEvents.map(function appendEventView(hookEvent,) {
              return appendShadowRecord({
                record: buildRecord({
                  hookEvent,
                  hits,
                },),
                logPath,
              },);
            },),);
            /**
             Observations expected: one hit-and-event pair per hit per event.
             */
            const expectedObservations = hits.length * hookEvents.length;
            /**
             Hits the log actually carries across both event views.
             */
            const loggedHits = await readLogHits(logPath,);
            expect(loggedHits.length,)
              .toBe(expectedObservations,);
            /**
             Recorded hit-and-event keys the log exposes to later appends.
             */
            const recordedKeys = await readRecordedKeys(logPath,);
            expect(recordedKeys.size,)
              .toBe(expectedObservations,);
          },
        },),

        //endregion Sequential appends

        //region Hits only, under a size bound

        it({
          name: 'writes no bytes when every hit is already on record',
          fn: async () => {
            /**
             Log under the size bound, so nothing but the append can change it.
             */
            const logPath = join(
              SCRATCH,
              'no-new-hit.jsonl',
            );
            /**
             One observation, appended twice in turn.
             */
            const record = buildRecord({
              hookEvent: ONE_EVENT,
              hits: [controlHit('already-recorded-block',),],
            },);
            await appendShadowRecord({ record, logPath, },);
            /**
             Log text after the first append, which the second must not touch.
             */
            const before = await readFile(
              logPath,
              'utf8',
            );
            /**
             Byte size of the log after the first append.
             */
            const sizeBefore = (await stat(logPath,)).size;
            await appendShadowRecord({ record, logPath, },);
            expect((await stat(logPath,)).size,)
              .toBe(sizeBefore,);
            expect(await readFile(
              logPath,
              'utf8',
            ),)
              .toBe(before,);
          },
        },),

        it({
          name: 'trims a log past the bound to whole newest records, keeping the newest hit',
          fn: async () => {
            /**
             Log planted past the size bound.
             */
            const logPath = join(
              SCRATCH,
              'past-the-bound.jsonl',
            );
            /**
             Planted records, oldest first.
             */
            const planted = await plantLogToBytes({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Byte size of the planted log, before the append.
             */
            const sizeBefore = (await stat(logPath,)).size;
            /**
             Hit the append records, which the trim must keep.
             */
            const newestHit = controlHit('the-newest-hit',);
            await appendShadowRecord({
              record: buildRecord({
                hookEvent: ONE_EVENT,
                hits: [newestHit,],
              },),
              logPath,
            },);
            expect((await stat(logPath,)).size,)
              .toBeLessThan(sizeBefore,);
            /**
             Records the trimmed log holds, each one whole.
             */
            const kept = await readWholeRecords(logPath,);
            expect(kept.length,)
              .toBeLessThan(planted.length,);
            /**
             Hits the trimmed log holds, in record order.
             */
            const keptHits = kept.flatMap(function hitsOf(record,) {
              return record.hits;
            },);
            expect(keptHits,)
              .toContainEqual(newestHit,);
            expect(keptHits,)
              .not.toContainEqual(planted[0]?.hits[0],);
          },
        },),

        it({
          name: 'keeps every hit an append beside the trim wrote',
          fn: async () => {
            /**
             Log planted past the size bound, so the concurrent appends trim it.
             */
            const logPath = join(
              SCRATCH,
              'an-append-beside-the-trim.jsonl',
            );
            await plantLogToBytes({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Byte size of the planted log, before the appends.
             */
            const sizeBefore = (await stat(logPath,)).size;
            /**
             One hit per concurrent append, each new, so each must survive.
             */
            const appendedHits = Array.from(
              { length: CONCURRENT_HIT_COUNT, },
              function hitAt(_, index,) {
                return controlHit(`appended-beside-the-trim-${String(index,)}`,);
              },
            );
            await Promise.all(appendedHits.map(function appendHit(hit,) {
              return appendShadowRecord({
                record: buildRecord({
                  hookEvent: ONE_EVENT,
                  hits: [hit,],
                },),
                logPath,
              },);
            },),);
            expect((await stat(logPath,)).size,)
              .toBeLessThan(sizeBefore,);
            /**
             Hits the trimmed log holds, in record order.
             */
            const keptHits = (await readWholeRecords(logPath,))
              .flatMap(function hitsOf(record,) {
                return record.hits;
              },);
            for (const hit of appendedHits) {
              expect(keptHits,)
                .toContainEqual(hit,);
            }
          },
        },),

        //endregion Hits only, under a size bound
      ],
    },),

    describe({
      name: readRecordedKeys.name,
      children: [
        it({
          name: 'answers the last SEEN_LOG_LINES complete records and nothing before them',
          fn: async () => {
            /**
             Log this control plants, holding more records than the window does.
             */
            const logPath = join(
              SCRATCH,
              'window.jsonl',
            );
            /**
             Planted records, oldest first, each carrying one hit of its own.
             */
            const planted = Array.from(
              { length: SEEN_LOG_LINES + RECORDS_BEYOND_THE_WINDOW, },
              function plantedAt(_, index,) {
                return plantableRecord(index,);
              },
            );
            await plantRecords({ logPath, records: planted, },);
            /**
             Keys the read answered for the planted log.
             */
            const keys = await readRecordedKeys(logPath,);
            /**
             Key the oldest planted record carries, which the window does not reach.
             */
            const oldestKey = keyOfPlantedRecord(0,);
            expect(keys.has(oldestKey,),)
              .toBe(false,);
            for (let index = RECORDS_BEYOND_THE_WINDOW; index < planted.length; index += 1) {
              /**
               Key of one record inside the window.
               */
              const windowKey = keyOfPlantedRecord(index,);
              expect(keys.has(windowKey,),)
                .toBe(true,);
            }
            expect(keys.size,)
              .toBe(SEEN_LOG_LINES,);
          },
        },),
        it({
          name: 'skips a shadow line whose JSON value is not a record',
          fn: async () => {
            /**
             Log carrying non-object JSON lines beside one valid record.
             */
            const logPath = join(
              SCRATCH,
              'non-record-lines.jsonl',
            );
            const validRecord = plantableRecord(0,);
            await writeFile(
              logPath,
              `${JSON.stringify(validRecord,)}
null
42
"not-parsed"
[1,2]
`,
              'utf8',
            );
            /**
             Keys the read answered, which must come only from the valid record.
             */
            const keys = await readRecordedKeys(logPath,);
            expect(
              keys.has(keyOfPlantedRecord(0,),),
            )
              .toBe(true,);
            expect(keys.size,)
              .toBe(1,);
          },
        },),
      ],
    },),

    describe({
      name: readShadowLogTail.name,
      children: [
        it({
          name: 'reads no more than the bound from a log larger than it',
          fn: async () => {
            /**
             Log this control plants, larger than the byte bound.
             */
            const logPath = join(
              SCRATCH,
              'beyond-the-bound.jsonl',
            );
            /**
             Bytes one planted record takes, which sets how many of them overflow the bound.
             */
            const recordBytes = Buffer.byteLength(
              `${JSON.stringify(plantableRecord(0,),)}\n`,
              'utf8',
            );
            /**
             Records planted: twice the bound's worth, so the read must stop short of them all.
             */
            const recordCount = Math.ceil((SHADOW_TAIL_BYTES * 2) / recordBytes,);
            /**
             Planted records, oldest first.
             */
            const planted = Array.from(
              { length: recordCount, },
              function plantedAt(_, index,) {
                return plantableRecord(index,);
              },
            );
            await plantRecords({ logPath, records: planted, },);
            expect((await stat(logPath,)).size,)
              .toBeGreaterThan(SHADOW_TAIL_BYTES,);
            /**
             Tail the reader answered.
             */
            const tail = await readShadowLogTail({ logPath, },);
            expect(tail.bytesRead,)
              .toBeLessThanOrEqual(SHADOW_TAIL_BYTES,);
            /**
             Keys the read answered for the planted log.
             */
            const keys = await readRecordedKeys(logPath,);
            /**
             Key the oldest planted record carries, which the bound does not reach.
             */
            const oldestKey = keyOfPlantedRecord(0,);
            expect(keys.has(oldestKey,),)
              .toBe(false,);
            expect(keys.size,)
              .toBe(SEEN_LOG_LINES,);
          },
        },),
      ],
    },),
  ],
},);
