/**
 Append-only shadow record of cost-dismissal hits.

 The log lives on this machine and carries hashes and indexes only,
 never the scanned text.

 @module
 */

import type { ReadonlyDeep, } from 'type-fest';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  makeOwnedFileParser,
  type OwnedFileParser,
} from '../../runtime/handler-runtime.ts';
import {
  appendFile,
  mkdir,
  open,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import type { CostDismissalHit, } from './detect.ts';

import {
  isRecord,
  NOT_PARSED,
} from './jsonl.ts';
import { readTailWindow, } from './read-tail-bytes.ts';
import { withShadowLogLock, } from './log-lock.ts';
import { trimShadowLogUnderLock, } from './shadow-log-trim.ts';

/**
 Module logger for shadow-record reads and writes.
 */
const loggerForRecord = tagged({ tag: 'cost-dismissal-record', },);

/**
 Environment variable overriding the shadow log path,
 for tests and disposable runs.
 */
const SHADOW_LOG_ENV = 'MONOCHROMATIC_COST_DISMISSAL_LOG' as const;

/**
 Log lines read back for de-duplication,
 so overlapping tail reads across stops do not re-record one hit.
 */
const SEEN_LOG_LINES = 512;

/**
 Bytes of the shadow log read back per event.

 Holds {@link SEEN_LOG_LINES} records at the largest record the writer was
 measured to write, with room to spare: 512 records of 917 bytes is 469,504
 bytes, and 917 is the largest of the 1,597,436 records a log measured on
 2026-12-04 held (199.6 bytes on average, 135 the smallest).
 */
const SHADOW_TAIL_BYTES = 1_048_576;

/**
 One shadow record, appended per stop.

 Carries no scanned text: the log lives on this machine,
 and everything recorded here is safe to read back as metadata.
 */
type CostDismissalRecord = {
  /**
   Session the stop belongs to.
   */
  readonly sessionId: string;

  /**
   Time the record was written.
   */
  readonly time: string;

  /**
   Transcript the scan read.
   */
  readonly transcriptPath: string;

  /**
   Hook event that produced this observation,
   since each event sees a different part of the turn.
   */
  readonly hookEvent: string;

  /**
   Tool the dismissal preceded,
   on the tool events only,
   so the record attributes it to an action.
   */
  readonly toolName?: string;

  /**
   Identifier of the tool call the dismissal preceded,
   on the tool events only.
   */
  readonly toolUseId?: string;

  /**
   Assistant text units the tail scan examined:
   thinking blocks, summary entries, and visible message text,
   whatever the runtime provides.
   */
  readonly textBlocks: number;

  /**
   Hits not recorded by an earlier stop of this session.
   */
  readonly hits: readonly CostDismissalHit[];
};

/**
 Parser for one shadow log line, asserted once for every reader.
 */
const parseShadowRecord: OwnedFileParser<CostDismissalRecord> = makeOwnedFileParser<CostDismissalRecord>();

/**
 Parses one shadow-log JSONL line,
 or returns {@link NOT_PARSED} when the line is not a record.

 @param line - One JSONL line

 @returns The parsed record, or {@link NOT_PARSED}

 @example
 ```ts
 parseRecord('{"hits":[]}');
 ```
 */
function parseRecord(line: string,): CostDismissalRecord | typeof NOT_PARSED {
  try {
    /**
     Parsed value, which must be an object to count as a shadow record.
     */
    const parsed = parseShadowRecord(line,);
    if (!isRecord(parsed,)) {
      loggerForRecord.warn('skipping a shadow line that is not a JSON object',);
      return NOT_PARSED;
    }
    return parsed;
  } catch (error) {
    loggerForRecord.warn(`skipping an unparseable shadow line: ${String(error,)}`,);
    return NOT_PARSED;
  }
}

/**
 Resolves the shadow log path from ambient configuration.

 @param env - Environment to read the override from

 @returns Path of the append-only shadow log

 @example
 ```ts
 shadowLogPath({}); // => '<home>/.local/state/monochromatic/cost-dismissal/shadow.jsonl'
 ```
 */
function shadowLogPath(env: ReadonlyDeep<NodeJS.ProcessEnv>,): string {
  /**
   Configured override, empty when the environment carries none.
   */
  const override = env[SHADOW_LOG_ENV] ?? '';
  if (override === '') {
    return join(
      homedir(),
      '.local',
      'state',
      'monochromatic',
      'cost-dismissal',
      'shadow.jsonl',
    );
  }
  return override;
}

/**
 Tail of the shadow log as one read returned it,
 with the bytes the read touched.
 */
type ShadowLogTail = {
  /**
   Tail text, oldest line first.
   */
  readonly text: string;

  /**
   Bytes the read touched, so a caller can hold the read to its bound.
   */
  readonly bytesRead: number;
};

/**
 Reads the last {@link SHADOW_TAIL_BYTES} bytes of the shadow log, or the whole
 log when it is smaller.

 Starts at the log's last byte minus the bound, clamped at 0, reads only those
 bytes, and drops the tail's first line when the read began after the log's
 first byte, the shape of the transcript tail read in `transcript-read.ts`.

 @param logPath - Shadow log to read

 @param maxBytes - Byte bound of the read, {@link SHADOW_TAIL_BYTES} by default

 @returns Tail text and the bytes read

 @example
 ```ts
 await readShadowLogTail({ logPath: '/state/shadow.jsonl' });
 ```
 */
async function readShadowLogTail(
  {
    logPath,
    maxBytes = SHADOW_TAIL_BYTES,
  }: {
    readonly logPath: string;
    readonly maxBytes?: number;
  },
): Promise<ShadowLogTail> {
  /**
   Open handle, so the size and the bytes come from one file.
   */
  await using handle = await open(
    logPath,
    'r',
  );
  /**
   Byte size of the log, which places the tail's start.
   */
  const { size, } = await handle.stat();
  /**
   Offset of the first byte read, clamped so a log inside the bound reads whole.
   */
  const start = Math.max(
    0,
    size - maxBytes,
  );
  /**
   Tail bytes the file actually delivered and nothing before them.
   */
  const buffer = await readTailWindow({
    handle,
    start,
    length: size - start,
  },);
  /**
   Tail text as the file holds it.
   */
  const text = buffer.toString('utf8',);
  /**
   Tail lines, the first of them partial when the read began mid-line.
   */
  const lines = text.split('\n',);
  /**
   Complete tail lines, which drop that partial one when the read began mid-file.
   */
  const completeLines = (start === 0)
    ? lines
    : lines.slice(1,);
  return {
    text: completeLines.join('\n',),
    bytesRead: buffer.length,
  };
}

/**
 Reads the shadow log's complete tail lines,
 and none when no log exists yet.

 @param logPath - Shadow log to read

 @returns Tail lines, oldest first, empty when the log cannot be read

 @example
 ```ts
 await readShadowLogLines('/state/shadow.jsonl');
 ```
 */
async function readShadowLogLines(logPath: string,): Promise<readonly string[]> {
  try {
    /**
     Tail text and the bytes the read touched.
     */
    const { text, } = await readShadowLogTail({ logPath, },);
    return text.split('\n',)
      .filter(function isNonEmpty(line,) {
        return line !== '';
      },);
  } catch (error) {
    loggerForRecord.debug(`no shadow log to read back yet: ${String(error,)}`,);
    return [];
  }
}

/**
 Reads the hit keys an earlier record already carries.

 Reads only the log's last {@link SHADOW_TAIL_BYTES} bytes, which hold every
 record {@link SEEN_LOG_LINES} lines can reach, and answers the keys of the
 last {@link SEEN_LOG_LINES} records among them,
 so the bytes read never grow with the log's length.

 @param logPath - Shadow log to read

 @returns Keys of the form `blockHash:sentenceIndex:pattern:hookEvent`

 @example
 ```ts
 await readRecordedKeys('/state/shadow.jsonl');
 ```
 */
async function readRecordedKeys(logPath: string,): Promise<ReadonlySet<string>> {
  /**
   Keys already recorded by earlier stops.
   */
  const keys = new Set<string>();
  /**
   Log lines of the tail, oldest first, which is what overlapping rescans repeat.
   */
  const lines = await readShadowLogLines(logPath,);
  for (const line of lines.slice(-SEEN_LOG_LINES,)) {
    /**
     Parsed record, or the skip sentinel for a malformed line.
     */
    const record = parseRecord(line,);
    if (record === NOT_PARSED) continue;
    for (const hit of record.hits) {
      keys.add(`${hit.blockHash}:${hit.sentenceIndex}:${hit.pattern}:${record.hookEvent}`,);
    }
  }
  return keys;
}

/**
 Appends one shadow record to the log,
 dropping hits an earlier record already carries.

 Nothing is written when no hit is new: the record's own bytes are the only thing
 a hit adds, and every other field is metadata about an event that a later record
 overrides. A log over its size bound is trimmed on every call, so a run of
 hits-free events still brings it back under the bound.

 The read, deduplicate, append and trim steps run under the log's cross-process
 lock, so overlapping asynchronous hook invocations never record one hit twice
 and never lose an append to a trim. A section that cannot take the lock does
 not run.

 @param record - Record to append

 @param logPath - Shadow log to append to

 @example
 ```ts
 await appendShadowRecord({ record, logPath: '/state/shadow.jsonl' });
 ```
 */
async function appendShadowRecord(
  {
    record,
    logPath,
  }: {
    readonly record: CostDismissalRecord;
    readonly logPath: string;
  },
): Promise<void> {
  await mkdir(
    dirname(logPath,),
    { recursive: true, },
  );
  await withShadowLogLock({
    logPath,
    work: async function dedupeAppendAndTrim() {
      /**
       Hits this event's session carries.
       */
      const { hits, } = record;
      if (hits.length > 0) {
        /**
         Recorded keys, copied mutable so this run can extend them.
         */
        const recorded = new Set(
          await readRecordedKeys(logPath,),
        );
        /**
         Hits this record contributes, in block order.
         */
        const fresh: CostDismissalHit[] = [];
        for (const hit of hits) {
          /**
           Deduplication key of the hit under this event,
           so one event's observation never repeats
           while the other events keep their own view.
           */
          const key = `${hit.blockHash}:${hit.sentenceIndex}:${hit.pattern}:${record.hookEvent}`;
          if (recorded.has(key)) continue;
          recorded.add(key,);
          fresh.push(hit,);
        }
        /**
         True when every hit this event observed is already on record.
         */
        const nothingNew = fresh.length === 0;
        if (!nothingNew) {
          /**
           Record as written: the same metadata with only new hits.
           */
          const written: CostDismissalRecord = {
            ...record,
            hits: fresh,
          };
          await appendFile(
            logPath,
            `${JSON.stringify(written,)}\n`,
            'utf8',
          );
        }
      }
      await trimShadowLogUnderLock({ logPath, },);
    },
  },);
}

export type {
  CostDismissalRecord,
  ShadowLogTail,
};

export {
  appendShadowRecord,
  readRecordedKeys,
  readShadowLogTail,
  SEEN_LOG_LINES,
  SHADOW_LOG_ENV,
  SHADOW_TAIL_BYTES,
  shadowLogPath,
};
