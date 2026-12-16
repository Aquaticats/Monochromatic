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
import { withShadowLogLock, } from './shadow-log-lock.ts';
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
   Hit keys already recorded, seeded once from the log tail.
   */
  const seen = new Set<string>();
  /**
   True once the seen set was seeded from the log.
   */
  let seeded = false;
  /**
   Seeds the seen set from the log's tail, once per process.

   The window is the log's last `SEEN_LOG_BYTES` bytes, 512 KiB, which holds the
   number of records the Claude Code handler of the same log keeps. A hit
   recorded before that window is not in the set, so an event carrying it again
   records it a second time; the log is trimmed to its newest records under a
   measured size bound
   (`package/pi-plugin/cost-dismissal/src/shadow-log-trim.ts`), which is what
   puts a record past the window in the first place.
   */

  async function seed(): Promise<void> {
    if (seeded) return;
    seeded = true;
    try {
      /**
       Records of the log tail this seed reads.
       */
      const { lines, } = await readShadowLogTail({ logPath, },);
      for (const line of lines) {
        /**
         Parsed record, or the skip sentinel for a malformed line.
         */
        const record = parseRecord(line,);
        if (record === NOT_PARSED) continue;
        for (const hit of record.hits) {
          seen.add(`${hit.blockHash}:${hit.sentenceIndex}:${hit.pattern}:${record.hookEvent}`,);
        }
      }
    } catch (error) {
      logger.debug(`no shadow log to read back yet: ${String(error,)}`,);
    }
  }
  /**
   Appends one record carrying only the hits new under this event,
   and keeps the log to its size bound.

   Nothing is written when every hit this event carried is already on record:
   the record's own bytes are the only thing a hit adds. A log over its bound is
   trimmed on every call, so a run of hits-free events still brings it back under
   the bound.

   @param record - Record metadata and the session's hits
   */
  async function append(record: ShadowRecord,): Promise<void> {
    await seed();
    await mkdir(
      dirname(logPath,),
      { recursive: true, },
    );
    await withShadowLogLock({
      logPath,
      work: async function appendAndTrim() {
        /**
         Hits this record contributes, in unit order.
         */
        const fresh: DismissalHit[] = [];
        for (const hit of record.hits) {
          /**
           Deduplication key of the hit under this event.
           */
          const key = `${hit.blockHash}:${hit.sentenceIndex}:${hit.pattern}:${record.hookEvent}`;
          if (seen.has(key)) continue;
          seen.add(key,);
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
 Parses one shadow-log JSONL line,
 or returns {@link NOT_PARSED} when the line is not a record.

 @param line - One JSONL line

 @returns The parsed record, or {@link NOT_PARSED}

 @example
 ```ts
 parseRecord('{"hits":[]}');
 ```
 */
function parseRecord(line: string,): ShadowRecord | typeof NOT_PARSED {
  try {
    /* oxlint-disable-next-line typescript/no-unsafe-type-assertion -- narrowing a machine-written log line after its parse succeeds */
    return JSON.parse(line,) as ShadowRecord;
  } catch (error) {
    logger.warn(`skipping an unparseable shadow line: ${String(error,)}`,);
    return NOT_PARSED;
  }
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
