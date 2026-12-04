/**
 Append-only shadow record of cost-dismissal hits.

 The log lives on this machine and carries hashes and indexes only,
 never reasoning text.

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
  readFile,
  stat,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import type { CostDismissalHit, } from './detect.ts';

import { NOT_PARSED, } from './jsonl.ts';
import { withShadowLogLock, } from './log-lock.ts';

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

 Carries no reasoning text: the log lives on this machine,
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
    return parseShadowRecord(line,);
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
 Reads the shadow log back for de-duplication.

 @param options - Log to read

 @returns Tail text and the bytes read

 @example
 ```ts
 await readShadowLogTail({ logPath: '/state/shadow.jsonl' });
 ```
 */
async function readShadowLogTail(
  {
    logPath,
  }: {
    readonly logPath: string;
  },
): Promise<ShadowLogTail> {
  /**
   Byte size of the log, counted beside the read so a caller sees what was touched.
   */
  const { size, } = await stat(logPath,);
  return {
    text: await readFile(
      logPath,
      'utf8',
    ),
    bytesRead: size,
  };
}

/**
 Reads the hit keys an earlier record already carries.

 Bounded to the log's last {@link SEEN_LOG_LINES} lines,
 which covers every hit a tail re-scan can repeat.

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
   Tail of the log, absent when no log exists yet.
   */
  let tail: ShadowLogTail;
  try {
    tail = await readShadowLogTail({ logPath, },);
  } catch (error) {
    loggerForRecord.debug(`no shadow log to read back yet: ${String(error,)}`,);
    return keys;
  }
  /**
   Log lines, oldest first; the tail of them is what overlapping rescans repeat.
   */
  const lines = tail.text.split('\n',)
    .filter(function isNonEmpty(line,) {
      return line !== '';
    },);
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

 The read, deduplicate, and append steps run under the log's cross-process
 lock, so overlapping asynchronous hook invocations never record one hit twice.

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
    work: async function dedupeAndAppend() {
      /**
       Recorded keys, copied mutable so this run can extend them.
       */
      const recorded = new Set(await readRecordedKeys(logPath,),);
      /**
       Hits this record contributes, in block order.
       */
      const fresh: CostDismissalHit[] = [];
      for (const hit of record.hits) {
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
    },
  },);
}

export type { CostDismissalRecord, ShadowLogTail, };

export {
  appendShadowRecord,
  readRecordedKeys,
  readShadowLogTail,
  SEEN_LOG_LINES,
  SHADOW_LOG_ENV,
  SHADOW_TAIL_BYTES,
  shadowLogPath,
};
