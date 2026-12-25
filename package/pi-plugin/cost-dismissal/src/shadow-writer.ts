/**
 The shadow writer of the shared cost-dismissal log.

 It appends a record only when at least one hit in it is new,
 keeps the log to its newest whole records under a measured size bound,
 and takes the log's lock around both,
 so its appends serialize with each other and with the Claude Code handler's.
 A section that cannot take the lock does not run.

 Kept apart from the extension so the extension file stays under the linter's
 line limit and the writer can be driven on its own
 (`package/pi-plugin/cost-dismissal/src/index.unit.test.ts`).

 @module
 */

import { withShadowLogLock, } from '@monochromatic-dev/claude-code-plugin-source/handler/cost-dismissal/log-lock';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ReadonlyDeep, } from 'type-fest';
import {
  appendFile,
  mkdir,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import type { DismissalHit, } from './detect.ts';
import { SIZE_DISMISSAL, } from './patterns.ts';
import { readShadowLogTail, } from './shadow-log-tail.ts';
import { trimShadowLogUnderLock, } from './shadow-log-trim.ts';

/**
 Module logger for the shadow writer.
 */
const logger = tagged({ tag: 'pi-cost-dismissal-writer', },);

/**
 Environment variable overriding the shadow log path,
 for tests and disposable runs.
 */
const SHADOW_LOG_ENV = 'MONOCHROMATIC_COST_DISMISSAL_LOG' as const;

/**
 One shadow record, appended per event.
 */
type ShadowRecord = {
  /**
   Session the event belongs to.
   */
  readonly sessionId: string;

  /**
   Time the record was written.
   */
  readonly time: string;

  /**
   pi event that produced this observation.
   */
  readonly hookEvent: string;

  /**
   Tool the dismissal preceded,
   on the tool events only.
   */
  readonly toolName?: string;

  /**
   Identifier of the tool call the dismissal preceded,
   on the tool events only.
   */
  readonly toolUseId?: string;

  /**
   Assistant text units folded so far.
   */
  readonly textBlocks: number;

  /**
   Hits not recorded by an earlier event of this kind.
   */
  readonly hits: readonly DismissalHit[];
};

/**
 Resolves the shared shadow log path,
 the same file the Claude Code and DeepSeek Harness legs write.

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
 Shadow writer for the shared log,
 created once per extension load.
 */
type ShadowWriter = {
  /**
   Appends one record carrying only the hits new under this event.

   @param record - Record metadata and the session's hits
   */
  readonly append: (record: ShadowRecord,) => Promise<void>;
};

/**
 Reports whether a parsed JSON value is a non-null, non-array object.

 @param value - parsed JSON value under test

 @returns whether the value can carry named fields

 @example
 ```ts
 isJsonObject({}); // => true
 isJsonObject([]); // => false
 ```
 */
function isJsonObject(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reports whether one parsed entry has the shape of a dismissal hit.

 @param value - parsed JSON hit entry under test

 @returns whether the entry carries a known pattern, block hash and sentence index

 @example
 ```ts
 isDismissalHit({ pattern: 'size-dismissal', blockHash: 'a'.repeat(16), sentenceIndex: 0 }); // => true
 ```
 */
function isDismissalHit(value: unknown,): value is DismissalHit {
  if (!isJsonObject(value,)) return false;
  return (value.pattern === SIZE_DISMISSAL)
    && ((typeof value.blockHash) === 'string')
    && ((typeof value.sentenceIndex) === 'number')
    && Number.isInteger(value.sentenceIndex,)
    && (value.sentenceIndex >= 0);
}

/**
 Names a caught value without its message, which may quote the input.

 @param error - caught value

 @returns class name for an error, otherwise the value's type

 @example
 ```ts
 caughtValueName(new SyntaxError('raw input')); // => 'SyntaxError'
 ```
 */
function caughtValueName(error: unknown,): string {
  return Error.isError(error,) ? error.name : typeof error;
}

/**
 Distinguish the same dismissal in different Pi sessions and hook events.
 Encode fields together so punctuation in a session name cannot join keys.

 @param sessionId - session whose repetitions count together

 @param hit - hit to key

 @param hookEvent - event the hit was recorded under

 @returns stable identity for this observation in memory and on replay

 @example
 ```ts
 hitKey({ sessionId, hit, hookEvent: 'tool_call' });
 ```
 */
function hitKey(
  {
    sessionId,
    hit,
    hookEvent,
  }: {
    readonly sessionId: string;
    readonly hit: DismissalHit;
    readonly hookEvent: string;
  },
): string {
  return JSON.stringify([
    sessionId,
    hookEvent,
    hit.blockHash,
    hit.sentenceIndex,
    hit.pattern,
  ],);
}

/**
 Creates the shadow writer for one shared log.

 Hits an earlier record already carries under the same event name are dropped.

 @param logPath - Shadow log to append to

 @returns The writer, frozen

 @example
 ```ts
 createShadowWriter('/state/shadow.jsonl');
 ```
 */
function createShadowWriter(logPath: string,): ShadowWriter {
  /**
   Hit keys already recorded by this process or read from the log tail.
   */
  const seen = new Set<string>();
  /**
   Reads the log's tail into the seen set.

   The window is the log's last `SEEN_LOG_BYTES` bytes, 512 KiB, which holds the
   number of records the Claude Code handler of the same log keeps. A hit
   recorded before that window is not in the set, so an event carrying it again
   records it a second time; the log is trimmed to its newest records under a
   measured size bound
   (`package/pi-plugin/cost-dismissal/src/shadow-log-trim.ts`), which is what
   puts a record past the window in the first place. Malformed lines, non-record
   objects and invalid hits are skipped so valid later records still replay.
   */
  async function rememberTail(): Promise<void> {
    try {
      /**
       Records of the log tail this read returned.
       */
      const { lines, } = await readShadowLogTail({ logPath, },);
      for (const line of lines) {
        /**
         Parsed record, or the skip sentinel for a line that is not a record.
         */
        const record = parseRecord(line,);
        if (record === NOT_PARSED) continue;
        for (const hit of record.hits) {
          seen.add(hitKey({
            sessionId: record.sessionId,
            hit,
            hookEvent: record.hookEvent,
          },),);
        }
      }
    } catch (error) {
      logger.debug(`no shadow log to read back yet: ${String(error,)}`,);
    }
  }
  /**
   Appends one record carrying only the hits new under this event,
   and keeps the log to its size bound.

   The tail is read under the log's lock before deduplicating, so a hit another
   writer appended since this process last looked is already on record and only
   one append lands. Hit keys stay in this process's seen set across calls, and
   a hit joins it only after its record's bytes were appended, so a failed write
   can be tried again.

   Nothing is written when every hit this event carried is already on record:
   the record's own bytes are the only thing a hit adds. A log over its bound is
   trimmed on every call, so a run of hits-free events still brings it back under
   the bound.

   @param record - Record metadata and the session's hits
   */
  async function append(record: ShadowRecord,): Promise<void> {
    await mkdir(
      dirname(logPath,),
      { recursive: true, },
    );
    await withShadowLogLock({
      logPath,
      work: async function appendAndTrim() {
        /**
         A peer can only add to the set of hits we should skip.
         When none of these hits can be new, the trim still runs.
         */
        const hasCandidate = record
          .hits
          .some(function unseenHit(hit,) {
            return !seen.has(hitKey({
              sessionId: record.sessionId,
              hit,
              hookEvent: record.hookEvent,
            },),);
          },);
        if (!hasCandidate) return await trimShadowLogUnderLock({ logPath, },);
        await rememberTail();
        /**
         Hits this record contributes, in unit order.
         */
        const fresh: DismissalHit[] = [];
        /**
         Keys of the fresh hits not yet added to the seen set.
         */
        const freshKeys = new Set<string>();
        for (const hit of record.hits) {
          /**
           Deduplication key of the hit under this event.
           */
          const key = hitKey({
            sessionId: record.sessionId,
            hit,
            hookEvent: record.hookEvent,
          },);
          if (seen.has(key) || freshKeys.has(key)) continue;
          freshKeys.add(key,);
          fresh.push(hit,);
        }
        if (fresh.length > 0) {
          await appendFile(
            logPath,
            `${JSON.stringify({
              ...record,
              hits: fresh,
            },)}\n`,
            'utf8',
          );
          for (const key of freshKeys) seen.add(key,);
        }
        return await trimShadowLogUnderLock({ logPath, },);
      },
    },);
  }
  /**
   Frozen writer handed to the extension.
   */
  const writer = Object.freeze({ append, },);
  return writer;
}

/**
 Sentinel returned when a log line does not parse into its record shape.
 */
const NOT_PARSED = 'not-parsed' as const;

/**
 Outcome of parsing one line's JSON text before its record shape is checked.
 */
type JsonParseOutcome =
  | {
    readonly ok: true;
    readonly value: unknown;
  }
    | { readonly ok: false; };

/**
 Parses one line as JSON, logging only the error class name on failure.

 JSON.parse diagnostics can quote raw input
 (`doc/troubleshooting/node-json-error-privacy-canary.md`), so the message is
 never logged.

 @param line - One JSONL line

 @returns parsed value, or a failed outcome

 @example
 ```ts
 parseJsonLine('{"hits":[]}');
 ```
 */
function parseJsonLine(line: string,): JsonParseOutcome {
  try {
    return {
      ok: true,
      value: JSON.parse(line,),
    };
  } catch (error) {
    logger.warn(`skipping an unparseable shadow line: ${caughtValueName(error,)}`,);
    return { ok: false, };
  }
}

/**
 Parses one shadow-log JSONL line,
 or returns {@link NOT_PARSED} when the line is not a record.

 Diagnostics carry the rejection reason and, for an unparseable line, only the
 error class name. Malformed hits are skipped individually so valid hits in the
 same record and valid later records still replay.

 @param line - One JSONL line

 @returns The parsed record, or {@link NOT_PARSED}

 @example
 ```ts
 parseRecord('{"hits":[]}');
 ```
 */
function parseRecord(line: string,): ShadowRecord | typeof NOT_PARSED {
  /**
   Parsed line, which must be a JSON object to count as a record.
   */
  const parsed = parseJsonLine(line,);
  if (!parsed.ok) return NOT_PARSED;
  if (!isJsonObject(parsed.value,)) {
    logger.warn('skipping a shadow line that is not a JSON object',);
    return NOT_PARSED;
  }
  /**
   Named fields of the parsed JSON object.
   */
  const {
    sessionId,
    time,
    hookEvent,
    toolName,
    toolUseId,
    textBlocks,
    hits,
  } = parsed.value;
  if (((typeof sessionId) !== 'string')
    || ((typeof time) !== 'string')
    || ((typeof hookEvent) !== 'string')
    || ((typeof textBlocks) !== 'number')
    || ((toolName !== undefined) && ((typeof toolName) !== 'string'))
    || ((toolUseId !== undefined) && ((typeof toolUseId) !== 'string'))) {
    logger.warn('skipping a shadow line whose record fields are missing or invalid',);
    return NOT_PARSED;
  }
  if (!Array.isArray(hits,)) {
    logger.warn('skipping a shadow line whose hits are not a list',);
    return NOT_PARSED;
  }
  /**
   Valid hits of this record, in their original order.
   */
  const validHits: DismissalHit[] = [];
  for (const hit of hits) {
    if (isDismissalHit(hit,)) validHits.push(hit,);
  }
  /**
   Count of hit entries this record carried that were not valid hits.
   */
  const skippedHits = hits.length - validHits.length;
  if (skippedHits > 0) {
    logger.warn(`skipping ${String(skippedHits,)} invalid hit entries in a shadow line`,);
  }
  return {
    sessionId,
    time,
    hookEvent,
    ...(toolName === undefined ? {} : { toolName, }),
    ...(toolUseId === undefined ? {} : { toolUseId, }),
    textBlocks,
    hits: validHits,
  };
}

export type {
  ShadowRecord,
  ShadowWriter,
};

export {
  createShadowWriter,
  SHADOW_LOG_ENV,
  shadowLogPath,
};
