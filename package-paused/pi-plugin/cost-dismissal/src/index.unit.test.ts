/**
 Tests for the pi cost-dismissal extension's shadow writer:
 the seen set its seed derives from the shared log,
 the bounded tail read the seed makes,
 and the record a call carrying no hit still appends.

 The suite drives the built extension through a stand-in host,
 because the seed runs behind Pi's event handlers,
 and the only report of how many bytes it read is
 {@link readShadowLogTail}'s own answer.

 Every folder a case writes lives under this suite's own scratch folder,
 one folder per case.
 @module
 */

import type {
  ExtensionAPI,
  ExtensionContext,
} from '@earendil-works/pi-coding-agent';
import type {
  DismissalHit,
} from '../dist/final/node/index.mjs';

import {
  LOCK_STALE_MS,
  withShadowLogLock,
} from '@monochromatic-dev/claude-code-plugin-source/handler/cost-dismissal/log-lock';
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
  readdir,
  readFile,
  rename,
  rmdir,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import * as builtExtension from '../dist/final/node/index.mjs';

//region The built extension and its seam

/**
 One window of shadow records a seed can read,
 with the count of bytes the read touched.
 */
type ShadowLogTail = {
  /**
   Records inside the window, oldest first,
   with a partial leading record dropped.
   */
  readonly lines: readonly string[];

  /**
   Bytes the read touched, never more than the window's bound.
   */
  readonly bytesRead: number;
};

/**
 One shadow record as the writer under test takes it.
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
   Tool the dismissal preceded, on the tool events only.
   */
  readonly toolName?: string;

  /**
   Identifier of the tool call the dismissal preceded, on the tool events only.
   */
  readonly toolUseId?: string;

  /**
   Assistant text units folded so far.
   */
  readonly textBlocks: number;

  /**
   Hits the event's session carries.
   */
  readonly hits: readonly DismissalHit[];
};

/**
 The writer under test: what it appends, and nothing else.
 */
type ShadowWriter = {
  /**
   Appends one record carrying only the hits new under this event.

   @param record - Record metadata and the session's hits
   */
  readonly append: (record: ShadowRecord,) => Promise<void>;
};

/**
 What one trim did to the log.
 */
type ShadowLogTrim = {
  /**
   Bytes the log held before the trim.
   */
  readonly bytesBefore: number;

  /**
   Bytes the log holds after the trim.
   */
  readonly bytesAfter: number;

  /**
   Whether the file was rewritten.
   */
  readonly trimmed: boolean;
};

/**
 What a trim learns about the file standing at the log's path, as this round's
 source answers it.
 */
type ShadowLogIdentity = {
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
 Reads the file standing at the log's path, in place of the trim's own read of it.
 */
type ShadowLogIdentityReader = (
  options: { readonly logPath: string },
) => Promise<ShadowLogIdentity>;

/**
 The built extension, named as this round's source provides it.

 It is read through this cast rather than its own static export list so that a
 build older than the change reports the missing seam as this suite's own
 failure, with its own words, instead of failing the module's load and hiding
 every other case behind it.
 */
const built = builtExtension as unknown as {
  readonly findSizeDismissal: (unit: string,) => readonly DismissalHit[];
  readonly recordCostDismissals: (pi: ExtensionAPI,) => void;
  readonly readShadowLogTail?: (options: { readonly logPath: string; },) => Promise<ShadowLogTail>;
  readonly SEEN_LOG_BYTES?: number;
  readonly createShadowWriter?: (logPath: string,) => ShadowWriter;
  readonly trimShadowLog?: (
    options: {
      readonly logPath: string;
      readonly readCurrentIdentity?: ShadowLogIdentityReader;
      readonly bounds?: {
        readonly staleMs: number;
        readonly retryBudgetMs: number;
        readonly retryIntervalMs: number;
      };
    },
  ) => Promise<ShadowLogTrim>;
  readonly SHADOW_LOG_MAX_BYTES?: number;
  readonly SHADOW_LOG_KEPT_BYTES?: number;
  readonly SHADOW_LOG_KEPT_DAYS?: number;
};

/**
 Environment variable the extension reads its shadow log path from.
 */
const SHADOW_LOG_ENV = 'MONOCHROMATIC_COST_DISMISSAL_LOG' as const;

/**
 Refuses a case whose seam the built extension does not carry.

 @param seam - the built extension's exports under test

 @returns the window's byte bound the build carries

 @throws when the build exports no bound, which is what a build older than the
   change answers
 */
function requireBound(seam: typeof built,): number {
  const bound = seam.SEEN_LOG_BYTES;
  if ((typeof bound) !== 'number') {
    throw new Error(
      'the built extension exports no SEEN_LOG_BYTES: its seed offers no bounded window to measure',
    );
  }
  return bound;
}

/**
 Refuses a case whose tail reader the built extension does not carry.

 @param seam - the built extension's exports under test

 @returns the tail reader the build carries

 @throws when the build exports no reader, which is what a build older than the
   change answers
 */
function requireTailReader(seam: typeof built,): NonNullable<typeof built.readShadowLogTail> {
  const reader = seam.readShadowLogTail;
  if ((typeof reader) !== 'function') {
    throw new Error(
      'the built extension exports no readShadowLogTail: its seed reports no count of the bytes it read',
    );
  }
  return reader;
}

/**
 Refuses a case whose writer the built extension does not carry.

 @param seam - the built extension's exports under test

 @returns the writer factory the build carries

 @throws when the build exports no writer, which is what a build older than the
   change answers
 */
function requireWriter(seam: typeof built,): NonNullable<typeof built.createShadowWriter> {
  const writer = seam.createShadowWriter;
  if ((typeof writer) !== 'function') {
    throw new Error(
      'the built extension exports no createShadowWriter: its writer offers no append to hold to the log rule',
    );
  }
  return writer;
}

/**
 Refuses a case whose trim the built extension does not carry.

 @param seam - the built extension's exports under test

 @returns the trim the build carries

 @throws when the build exports no trim, which is what a build older than the
   change answers
 */
function requireTrim(seam: typeof built,): NonNullable<typeof built.trimShadowLog> {
  const trim = seam.trimShadowLog;
  if ((typeof trim) !== 'function') {
    throw new Error(
      'the built extension exports no trimShadowLog: its writer keeps no log to a size bound',
    );
  }
  return trim;
}

/**
 Refuses a case whose bound the built extension does not carry.

 @param seam - the built extension's exports under test

 @returns the byte bound past which the build trims

 @throws when the build exports no bound, which is what a build older than the
   change answers
 */
function requireLogBound(seam: typeof built,): number {
  const bound = seam.SHADOW_LOG_MAX_BYTES;
  if ((typeof bound) !== 'number') {
    throw new Error(
      'the built extension exports no SHADOW_LOG_MAX_BYTES: its writer declares no size bound',
    );
  }
  return bound;
}

//endregion The built extension and its seam

//region Fixtures

/**
 Scratch folder for this suite's shadow logs, removed when this module's scope
 unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'cost-dismissal-seed-',),);

/**
 Fixture root this suite shares; `scratchDirectory` owns its removal.
 */
const SCRATCH = scratchDirectory.path;

/**
 Event the fixture hits are recorded under.
 */
const FIXTURE_EVENT = 'tool_call' as const;

/** Hit replay fixtures exercise the same session unless a test opts out. */
const WRITER_SESSION = 'writer-rule';

/**
 Short raw line sentinel for the privacy check, copied from the canary in
 `doc/troubleshooting/node-json-error-privacy-canary.md`, where Node quotes a
 short invalid input whole in its JSON.parse diagnostic.
 */
const PRIVACY_CANARY = 'q7z9k2' as const;

/**
 Assistant sentence that carries cost and dismissal together, matched from
 inside the seeded window.
 */
const INSIDE_SENTENCE = 'Quadratic, but the rows are short.';

/**
 Assistant sentence that carries cost and dismissal together, matched from
 outside the seeded window.
 */
const OUTSIDE_SENTENCE = 'A linear pass, and the table is small.';

/**
 Byte count of filler planted before the in-window record,
 chosen to sit past the window this round introduces:
 the 512 KiB bound plus 256 KiB of margin.
 */
const FILLER_BYTES = 786_432;

/**
 Largest shadow record measured in the log the incident of 2026-12-02 was
 measured against, in bytes.

 Read on 2026-12-04 from
 `~/.local/state/monochromatic/cost-dismissal/shadow.jsonl.set-aside-2026-12-02T22-00-because-its-whole-read-took-846-mib-per-hook`
 by a line-by-line pass over its 1,597,436 records:
 average 199.6 bytes, largest 917, smallest 135.
 */
const LARGEST_RECORD_BYTES = 917;

/**
 Bytes a day of hits-only records took in the log the size bound was measured
 on, the figure `src/shadow-log-trim.ts` derives its bound from:
 1,485,513 bytes of hit records over 15.362746 days.
 */
const MEASURED_HITS_ONLY_BYTES_PER_DAY = 96_696;

/**
 Bytes a fixture log is planted with.

 Four times the two weeks of hit records a trim keeps
 (`DEFAULT_LOG_MAX_AGE_DAYS`), so a planted log is past the bound however the
 writer weights its own day of headroom.
 */
const PLANTED_LOG_BYTES = MEASURED_HITS_ONLY_BYTES_PER_DAY * DEFAULT_LOG_MAX_AGE_DAYS * 4;

/**
 Milliseconds a case waits for the append its fired event started, which the
 handler runs without waiting for.
 */
const APPEND_DEADLINE_MS = 20_000;

/**
 Folder the Claude Code handler of the same log is written in.
 */
const CLAUDE_CODE_HANDLER_FOLDER = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'claude-code-plugin',
  'source',
  'src',
  'handler',
  'cost-dismissal',
);

/**
 File the Claude Code handler of the same log declares its window in.
 */
const CLAUDE_CODE_WINDOW_SOURCE = join(
  CLAUDE_CODE_HANDLER_FOLDER,
  'shadow-record.ts',
);

/**
 File the Claude Code handler of the same log declares its size bound in.
 */
const CLAUDE_CODE_TRIM_SOURCE = join(
  CLAUDE_CODE_HANDLER_FOLDER,
  'shadow-log-trim.ts',
);

/**
 One shadow record as the fixture plants it.
 */
type PlantedRecord = {
  /**
   Session the record belongs to.
   */
  readonly sessionId: string;

  /**
   Time the record claims.
   */
  readonly time: string;

  /**
   Event the record's hits were recorded under.
   */
  readonly hookEvent: string;

  /**
   Assistant text units folded so far.
   */
  readonly textBlocks: number;

  /**
   Hits the record carries.
   */
  readonly hits: readonly DismissalHit[];
};

/**
 Builds the JSONL line one planted record occupies.

 @param record - record to plant

 @returns the record's line, without its newline

 @example
 ```ts
 plantedLine({ sessionId: 's', time: 't', hookEvent: 'turn_end', textBlocks: 0, hits: [] });
 ```
 */
function plantedLine(record: PlantedRecord,): string {
  return JSON.stringify(record,);
}

/**
 Reads the one hit a fixture sentence must match.

 @param sentence - assistant prose carrying cost and dismissal together

 @returns the sentence's only hit

 @throws when the sentence matches no dismissal, which would quietly weaken the case
 */
function onlyHit(sentence: string,): DismissalHit {
  const [hit,] = built.findSizeDismissal(sentence,);
  if (hit === undefined) {
    throw new Error(`the fixture sentence matched no dismissal: ${sentence}`,);
  }
  return hit;
}

/**
 Builds the de-duplication key the writer stores one hit under.

 @param hit - hit to key

 @param hookEvent - event the hit was recorded under

 @returns the key the writer compares

 @example
 ```ts
 hitKey({ hit, hookEvent: 'tool_call' });
 ```
 */
function hitKey(
  {
    hit,
    hookEvent,
  }: {
    readonly hit: DismissalHit;
    readonly hookEvent: string;
  },
): string {
  return `${hit.blockHash}:${hit.sentenceIndex}:${hit.pattern}:${hookEvent}`;
}

/**
 Builds one record for the writer under test.

 @param hits - hits the event's session carries

 @returns the record the writer is handed

 @example
 ```ts
 writerRecord({ hits: [onlyHit(INSIDE_SENTENCE)] });
 ```
 */
function writerRecord({ hits, }: { readonly hits: readonly DismissalHit[]; },): ShadowRecord {
  return {
    sessionId: WRITER_SESSION,
    time: '2026-12-04T00:00:00.000Z',
    hookEvent: FIXTURE_EVENT,
    textBlocks: 1,
    hits,
  };
}

/**
 Writes a log of whole planted records until it holds at least the given bytes.

 Every record but the last carries no hit, and the last carries one, so a case
 can name both the record the trim must drop and the hit it must keep.

 @param options - log to write and the byte size it must reach

 @returns the planted lines, oldest first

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
): Promise<readonly string[]> {
  /**
   Planted lines, oldest first.
   */
  const planted: string[] = [];
  /**
   Bytes the planted lines take so far.
   */
  let plantedBytes = 0;
  /**
   Record the case names as the newest planted hit, written last.
   */
  const newest = plantedLine({
    sessionId: WRITER_SESSION,
    time: '2026-12-04T00:00:00.000Z',
    hookEvent: FIXTURE_EVENT,
    textBlocks: 1,
    hits: [onlyHit(OUTSIDE_SENTENCE,),],
  },);
  for (let index = 0; plantedBytes < bytes; index += 1) {
    /**
     Filler record for this position in the planted log.
     */
    const line = plantedLine({
      sessionId: `planted-${String(index,)}`,
      time: '2026-12-04T00:00:00.000Z',
      hookEvent: 'turn_end',
      textBlocks: 0,
      hits: [],
    },);
    planted.push(line,);
    plantedBytes += Buffer.byteLength(line,) + 1;
  }
  planted.push(newest,);
  await writeFile(
    logPath,
    `${planted.join('\n',)}\n`,
    'utf8',
  );
  return planted;
}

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
async function logIdentityOf(logPath: string,): Promise<ShadowLogIdentity> {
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

/**
 Reads a log's records, refusing a line that is not a whole record.

 @param logPath - shadow log to read

 @returns the log's records, oldest first

 @throws when a line is a fragment of a record rather than a whole one

 @example
 ```ts
 await readWholeRecords('/scratch/past-the-bound.jsonl');
 ```
 */
async function readWholeRecords(logPath: string,): Promise<readonly PlantedRecord[]> {
  /**
   Records the log holds, oldest first.
   */
  const records: PlantedRecord[] = [];
  /**
   Whole records of the log as its own text splits them.
   */
  const lines = (await readFile(
    logPath,
    'utf8',
  )).split('\n',)
    .filter(function isNonEmpty(line,) {
      return line !== '';
    },);
  for (const [index, line,] of lines.entries()) {
    try {
      records.push(JSON.parse(line,) as PlantedRecord,);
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

//endregion Fixtures

//region Stand-in host

/**
 One handler the stand-in host recorded.
 */
type StandInHandler = (
  event: unknown,
  ctx: unknown,
) => unknown;

/**
 A stand-in Pi host: the API the extension registers on, and what it registered.
 */
type StandInHost = {
  /**
   API handed to the extension under test.
   */
  readonly api: ExtensionAPI;

  /**
   Handlers recorded, by the event name they were registered for.
   */
  readonly handlersByEvent: ReadonlyMap<string, readonly StandInHandler[]>;
};

/**
 Creates a stand-in Pi extension API that records event subscriptions.

 Only `on` is exercised: this package registers handlers and nothing else.

 @returns the stand-in API and the handlers it recorded

 @example
 ```ts
 const host = createStandInHost();
 ```
 */
function createStandInHost(): StandInHost {
  /**
   Registrations the stand-in `on` populated.
   */
  const handlersByEvent = new Map<string, StandInHandler[]>();

  const api = {
    on(
      event: string,
      handler: StandInHandler,
    ): () => void {
      const existing = handlersByEvent.get(event,) ?? [];
      handlersByEvent.set(
        event,
        [
          ...existing,
          handler,
        ],
      );
      return function unsubscribe(): void {};
    },
  } as unknown as ExtensionAPI;

  return {
    api,
    handlersByEvent,
  };
}

/**
 Creates the handler context Pi passes beside every event.

 Pi's `ExtensionContext` has no complete stand-in short of a live Pi runtime,
 so this answers only the session manager method the recorder reads,
 which is all it reads from the context.

 @param sessionId - id the stand-in session manager answers

 @returns context stub carrying that session id

 @example
 ```ts
 createStandInContext({ sessionId: 'fixture' });
 ```
 */
function createStandInContext({ sessionId, }: { readonly sessionId: string; },): ExtensionContext {
  return {
    sessionManager: {
      getSessionId(): string {
        return sessionId;
      },
    },
  } as unknown as ExtensionContext;
}

/**
 Fires one event at the handler the extension registered for it.

 @param host - stand-in host holding the registrations

 @param event - event name to fire

 @param payload - event value Pi would deliver

 @param ctx - handler context

 @throws when the extension registered other than one handler for the event
 */
async function fire(
  {
    host,
    event,
    payload,
    ctx,
  }: {
    readonly host: StandInHost;
    readonly event: string;
    readonly payload: unknown;
    readonly ctx: ExtensionContext;
  },
): Promise<void> {
  const handlers = host.handlersByEvent.get(event,) ?? [];
  if (handlers.length !== 1) {
    throw new Error(`expected one handler for ${event}, received ${handlers.length}`,);
  }
  const [handler,] = handlers;
  if (handler === undefined) {
    throw new Error(`expected one handler for ${event}, received none`,);
  }
  await handler(
    payload,
    ctx,
  );
}

//endregion Stand-in host

//region Waiting and reading the log

/**
 Waits out one turn of the event loop, bridging the callback API of `setTimeout`.

 @returns a promise that settles after the timer
 */
function afterOneTick(): Promise<void> {
  return new Promise(function settle(resolve,) {
    setTimeout(resolve, 2,);
  },);
}

/**
 Reads the non-empty lines of a shadow log, and none when the log is absent.

 @param logPath - shadow log to read

 @returns the log's records, oldest first

 @throws when the file exists and cannot be read
 */
async function recordsIn(logPath: string,): Promise<readonly string[]> {
  try {
    const raw = await readFile(
      logPath,
      'utf8',
    );
    return splitRecords(raw,);
  } catch (error) {
    const { code, } = error as NodeJS.ErrnoException;
    if (code === 'ENOENT') return [];
    throw error;
  }
}

/**
 Splits one shadow log's text into its non-empty records.

 @param raw - whole text of the log

 @returns the log's records, oldest first

 @example
 ```ts
 splitRecords('{"hits":[]}\n'); // => ['{"hits":[]}']
 ```
 */
function splitRecords(raw: string,): readonly string[] {
  return raw.split('\n',)
    .filter(function isNonEmpty(line,) {
      return line !== '';
    },);
}

/**
 Waits, to a deadline, for the appends fired events started without waiting for.

 @param logPath - shadow log the events append to

 @param wanted - record count the wait ends at

 @returns the log's records once there are at least `wanted` of them

 @throws when the deadline passes first, naming the count that landed
 */
async function waitForRecords(
  {
    logPath,
    wanted,
  }: {
    readonly logPath: string;
    readonly wanted: number;
  },
): Promise<readonly string[]> {
  const startedAt = performance.now();
  for (;;) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- a poll reads one log state after another; parallel reads would not wait for the append */
    const records = await recordsIn(logPath,);
    if (records.length >= wanted) return records;
    if ((performance.now() - startedAt) > APPEND_DEADLINE_MS) {
      throw new Error(
        `${records.length} of ${wanted} records landed within ${APPEND_DEADLINE_MS} ms`,
      );
    }
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the wait advances one tick at a time until the deadline or the append */
    await afterOneTick();
  }
}

//endregion Waiting and reading the log

/**
 Runs one case with the shadow log path this package's writer reads.

 @param logPath - shadow log the case writes

 @param run - case body, run while the override stands

 @returns what the case answered

 @example
 ```ts
 await withShadowLog({ logPath, run: async () => {} });
 ```
 */
async function withShadowLog<T>(
  {
    logPath,
    run,
  }: {
    readonly logPath: string;
    readonly run: () => Promise<T>;
  },
): Promise<T> {
  using _override = overrideShadowLog(logPath,);
  return await run();
}

/**
 Points the extension's shadow log path at one case's file for the life of a scope.

 @param logPath - shadow log the case writes

 @returns handle whose disposal puts back the value the environment held before

 @example
 ```ts
 using override = overrideShadowLog('/scratch/shadow.jsonl');
 ```
 */
function overrideShadowLog(logPath: string,): Disposable {
  const previous = process.env[SHADOW_LOG_ENV];
  process.env[SHADOW_LOG_ENV] = logPath;
  return {
    [Symbol.dispose](): void {
      if (previous === undefined) {
        Reflect.deleteProperty(process.env, SHADOW_LOG_ENV,);
      } else {
        process.env[SHADOW_LOG_ENV] = previous;
      }
    },
  };
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    //region The seeded seen set

    describe({
      name: built.recordCostDismissals.name,
      children: [
        it({
          name: 'records a hit from inside the window once and a hit planted before it again',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'a-hit-inside-the-window-and-one-before-it',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            const insideHit = onlyHit(INSIDE_SENTENCE,);
            const outsideHit = onlyHit(OUTSIDE_SENTENCE,);
            /**
             Record carrying the hit that must fall outside the window.
             */
            const beforeWindow = plantedLine({
              sessionId: WRITER_SESSION,
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: FIXTURE_EVENT,
              textBlocks: 1,
              hits: [outsideHit,],
            },);
            /**
             Filler records measured in bytes, so the record above sits past the window.
             */
            const filler: string[] = [];
            let fillerBytes = 0;
            while (fillerBytes < FILLER_BYTES) {
              const line = plantedLine({
                sessionId: 'filler',
                time: '2026-12-04T00:00:00.000Z',
                hookEvent: 'turn_end',
                textBlocks: 0,
                hits: [],
              },);
              filler.push(line,);
              fillerBytes += Buffer.byteLength(line,) + 1;
            }
            /**
             Record carrying the hit that must fall inside the window.
             */
            const insideWindow = plantedLine({
              sessionId: WRITER_SESSION,
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: FIXTURE_EVENT,
              textBlocks: 1,
              hits: [insideHit,],
            },);
            await writeFile(
              logPath,
              [
                beforeWindow,
                ...filler,
                insideWindow,
                '',
              ].join('\n',),
              'utf8',
            );
            /**
             Records planted, so one more is the record this case waits for.
             */
            const plantedRecords = filler.length + 2;

            const records = await withShadowLog({
              logPath,
              run: async () => {
                const host = createStandInHost();
                const ctx = createStandInContext({ sessionId: WRITER_SESSION, },);
                built.recordCostDismissals(host.api,);
                await fire({
                  host,
                  event: 'message_end',
                  payload: {
                    type: 'message_end',
                    message: {
                      content: [
                        {
                          type: 'text',
                          text: INSIDE_SENTENCE,
                        },
                      ],
                    },
                  },
                  ctx,
                },);
                await fire({
                  host,
                  event: 'message_end',
                  payload: {
                    type: 'message_end',
                    message: {
                      content: [
                        {
                          type: 'text',
                          text: OUTSIDE_SENTENCE,
                        },
                      ],
                    },
                  },
                  ctx,
                },);
                await fire({
                  host,
                  event: 'tool_call',
                  payload: {
                    type: 'tool_call',
                    toolName: 'read',
                    toolCallId: 'call-1',
                    input: {},
                  },
                  ctx,
                },);
                return waitForRecords({
                  logPath,
                  wanted: plantedRecords + 1,
                },);
              },
            },);

            const appended = records.at(-1,) ?? '';
            const record = JSON.parse(appended,) as { readonly hits: readonly DismissalHit[]; };
            const appendedKeys = record.hits.map(function keyOf(hit,) {
              return hitKey({
                hit,
                hookEvent: FIXTURE_EVENT,
              },);
            },);
            expect(appendedKeys,).toEqual([hitKey({
              hit: outsideHit,
              hookEvent: FIXTURE_EVENT,
            },),],);
            expect(appendedKeys,).not.toContain(hitKey({
              hit: insideHit,
              hookEvent: FIXTURE_EVENT,
            },),);
          },
        },),
        it({
          name: 'writes no record for an event carrying no hit',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder, which the append has to create itself.
             */
            const folder = join(
              SCRATCH,
              'a-record-that-carries-no-hits',
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            const writer = requireWriter(built,)(logPath,);

            await writer.append(writerRecord({ hits: [], },),);

            expect(await recordsIn(logPath,),)
              .toHaveLength(0,);
          },
        },),
      ],
    },),

    //endregion The seeded seen set

    //region Hits only, under a size bound

    describe({
      name: 'the shadow writer',
      children: [
        it({
          name: 'counts the same hit once per session and event across writers',
          fn: async () => {
            /**
             All writers share a real log in this disposable directory.
             */
            const logPath = join(
              SCRATCH,
              'sessions-and-events',
              'shadow.jsonl',
            );
            /**
             One session repeats a hit on the same event.
             */
            const first = writerRecord({ hits: [onlyHit(INSIDE_SENTENCE,),], },);
            /**
             A different session has the identical text and event.
             */
            const next = { ...first, sessionId: 'next-session', };
            /**
             The same text on another hook is a separate observation.
             */
            const turn = { ...next, hookEvent: 'turn_end', };
            /**
             Both in-memory checks and replay must agree on the hit identity.
             */
            const writer = requireWriter(built,)(logPath,);
            await writer.append(first,);
            await writer.append(first,);
            await writer.append(next,);
            await writer.append(turn,);
            /**
             A fresh process has only the persisted records.
             */
            const restarted = requireWriter(built,)(logPath,);
            await restarted.append(next,);
            await restarted.append(first,);
            await restarted.append(turn,);
            expect(await readWholeRecords(logPath,),).toEqual([first, next, turn,],);
          },
        },),
        it({
          name: 'retains the hit in each session when writers start together',
          fn: async () => {
            /**
             The lock still prevents a duplicate from the same session.
             */
            const logPath = join(
              SCRATCH,
              'concurrent-sessions',
              'shadow.jsonl',
            );
            /**
             Only the session differs.
             */
            const original = writerRecord({ hits: [onlyHit(OUTSIDE_SENTENCE,),], },);
            /**
             A distinct session must also survive replay of the shared log.
             */
            const other = { ...original, sessionId: 'other-session', };
            /**
             Real independent writers, each with its own set of known hits.
             */
            const makeWriter = requireWriter(built,);
            await Promise.all([
              makeWriter(logPath,).append(original,),
              makeWriter(logPath,).append(other,),
              makeWriter(logPath,).append(other,),
            ],);
            /**
             Order depends on which caller obtained the lock first.
             */
            const records = await readWholeRecords(logPath,);
            expect(records,).toHaveLength([original, other,].length,);
            expect(records,).toContainEqual(original,);
            expect(records,).toContainEqual(other,);
          },
        },),
        it({
          name: 'writes no bytes when every hit is already on record',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'no-new-hit',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            const writer = requireWriter(built,)(logPath,);
            /**
             Record appended twice in turn.
             */
            const record = writerRecord({ hits: [onlyHit(INSIDE_SENTENCE,),], },);
            await writer.append(record,);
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

            await writer.append(record,);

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
          name: 'replays past malformed lines and invalid hits to the valid records after them',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'replay-past-malformed-lines',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            const hitInMixedRecord = onlyHit(INSIDE_SENTENCE,);
            const hitInLaterRecord = onlyHit(OUTSIDE_SENTENCE,);
            /**
             Valid record carrying one good hit beside invalid hit entries.
             */
            const mixedRecord = JSON.stringify({
              sessionId: WRITER_SESSION,
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: FIXTURE_EVENT,
              textBlocks: 1,
              hits: [
                null,
                'junk',
                { pattern: 'size-dismissal', blockHash: 'a'.repeat(16,), sentenceIndex: -1, },
                { pattern: 'size-dismissal', blockHash: 'b'.repeat(16,), sentenceIndex: 0.5, },
                hitInMixedRecord,
              ],
            },);
            /**
             Good record after every invalid line, carrying the second hit.
             */
            const laterRecord = plantedLine({
              sessionId: WRITER_SESSION,
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: FIXTURE_EVENT,
              textBlocks: 1,
              hits: [hitInLaterRecord,],
            },);
            /**
             Fixture lines, oldest first: malformed JSON, non-record JSON, records
             without a hits list, a mixed record, then a good later record.
             */
            const lines = [
              '{not json',
              'null',
              JSON.stringify({
                sessionId: 'planted-missing-hits',
                time: '2026-12-04T00:00:00.000Z',
                hookEvent: FIXTURE_EVENT,
                textBlocks: 1,
              },),
              JSON.stringify({
                sessionId: 'planted-null-hits',
                time: '2026-12-04T00:00:00.000Z',
                hookEvent: FIXTURE_EVENT,
                textBlocks: 1,
                hits: null,
              },),
              JSON.stringify({
                sessionId: 'planted-text-hits',
                time: '2026-12-04T00:00:00.000Z',
                hookEvent: FIXTURE_EVENT,
                textBlocks: 1,
                hits: 'not-a-list',
              },),
              mixedRecord,
              laterRecord,
            ];
            await writeFile(
              logPath,
              `${lines.join('\n',)}\n`,
              'utf8',
            );
            const before = await readFile(
              logPath,
              'utf8',
            );
            const sizeBefore = (await stat(logPath,)).size;
            const writer = requireWriter(built,)(logPath,);

            await writer.append(writerRecord({
              hits: [hitInMixedRecord, hitInLaterRecord,],
            },),);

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
          name: 'omits raw shadow-line text from diagnostics for malformed and invalid lines',
          timeout: 60_000,
          fn: async ctx => {
            /**
             Native JSON.parse diagnostic of the canary line, which proves the
             sentinel would be found if a diagnostic quoted raw input.
             */
            let nativeDiagnostic = '';
            try {
              JSON.parse(PRIVACY_CANARY,);
            } catch (error) {
              nativeDiagnostic = String(error,);
            }
            expect(nativeDiagnostic,)
              .toContain(PRIVACY_CANARY,);
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'diagnostics-omit-raw-input',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            const hit = onlyHit(INSIDE_SENTENCE,);
            /**
             Valid record whose bad field and bad hit entry both hold the sentinel.
             */
            const invalidRecord = JSON.stringify({
              sessionId: PRIVACY_CANARY,
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: FIXTURE_EVENT,
              textBlocks: 1,
              hits: [
                { pattern: 'size-dismissal', blockHash: PRIVACY_CANARY, sentenceIndex: 'zero', },
                hit,
              ],
            },);
            await writeFile(
              logPath,
              `${PRIVACY_CANARY}\n${invalidRecord}\n`,
              'utf8',
            );
            const warn = ctx.sinon.stub(console, 'warn',);
            const writer = requireWriter(built,)(logPath,);

            await writer.append(writerRecord({ hits: [hit,], },),);
            await afterOneTick();

            /**
             Diagnostics the writer emitted while replaying the tail.
             */
            const diagnostics = warn.getCalls()
              .map(function firstArgument(call,) {
                return String(call.args.at(0,),);
              },)
              .join('\n',);
            expect(diagnostics,)
              .toContain('skipping an unparseable shadow line',);
            expect(diagnostics,)
              .not.toContain(PRIVACY_CANARY,);
          },
        },),
        it({
          name: 'appends one record when two writers race for the same new hit',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'two-writers-race',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            const hit = onlyHit(INSIDE_SENTENCE,);
            const writerInput = writerRecord({ hits: [hit,], },);
            const writerOne = requireWriter(built,)(logPath,);
            const writerTwo = requireWriter(built,)(logPath,);

            await Promise.all([
              writerOne.append(writerInput,),
              writerTwo.append(writerInput,),
            ],);

            const records = await readWholeRecords(logPath,);
            expect(records,)
              .toHaveLength(1,);
            expect(records.flatMap(function hitsOf(record,) {
              return record.hits;
            },),)
              .toEqual([hit,],);
          },
        },),
        it({
          name: 'appends one record when two calls to one writer race for the same new hit',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'one-writer-two-calls-race',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            const hit = onlyHit(INSIDE_SENTENCE,);
            const writerInput = writerRecord({ hits: [hit,], },);
            const writer = requireWriter(built,)(logPath,);

            await Promise.all([
              writer.append(writerInput,),
              writer.append(writerInput,),
            ],);

            const records = await readWholeRecords(logPath,);
            expect(records,)
              .toHaveLength(1,);
            expect(records.flatMap(function hitsOf(record,) {
              return record.hits;
            },),)
              .toEqual([hit,],);
          },
        },),
        it({
          name: 'writes a hit again after an earlier append failed',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'failed-append-retry',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            await mkdir(logPath,);
            const hitInside = onlyHit(INSIDE_SENTENCE,);
            const hitOutside = onlyHit(OUTSIDE_SENTENCE,);
            const writerInput = writerRecord({ hits: [hitInside, hitOutside,], },);
            const writer = requireWriter(built,)(logPath,);
            /**
             Failure of the first append, whose log path was a directory.
             */
            let firstFailure: unknown;
            try {
              await writer.append(writerInput,);
            } catch (error) {
              firstFailure = error;
            }
            expect(String(firstFailure,),)
              .toContain('EISDIR',);

            await rmdir(logPath,);
            await writer.append(writerInput,);

            const records = await readWholeRecords(logPath,);
            expect(records,)
              .toHaveLength(1,);
            expect(records.flatMap(function hitsOf(record,) {
              return record.hits;
            },),)
              .toEqual([hitInside, hitOutside,],);
          },
        },),
        it({
          name: 'trims a log past the bound to whole newest records, keeping the newest hit',
          timeout: 60_000,
          fn: async () => {
            const bound = requireLogBound(built,);
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'past-the-bound',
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
             Planted lines, oldest first, the last carrying a hit.
             */
            const planted = await plantLogToBytes({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Byte size of the planted log, before the append.
             */
            const sizeBefore = (await stat(logPath,)).size;
            const writer = requireWriter(built,)(logPath,);
            /**
             Hit the append records, which the trim must keep.
             */
            const newestHit = onlyHit(INSIDE_SENTENCE,);

            await writer.append(writerRecord({ hits: [newestHit,], },),);

            expect((await stat(logPath,)).size,)
              .toBeLessThanOrEqual(bound,);
            /**
             Records the trimmed log holds, each one whole.
             */
            const kept = await readWholeRecords(logPath,);
            expect(kept.length,)
              .toBeLessThan(planted.length,);
            expect(kept[0],)
              .not.toBe(planted[0],);
            /**
             Hits the trimmed log holds, in record order.
             */
            const keptHits = kept.flatMap(function hitsOf(record,) {
              return record.hits;
            },);
            expect(keptHits,)
              .toContainEqual(newestHit,);
            expect(keptHits,)
              .toContainEqual(onlyHit(OUTSIDE_SENTENCE,),);
          },
        },),
        it({
          name: 'keeps every hit an append beside the trim wrote',
          timeout: 60_000,
          fn: async () => {
            const trim = requireTrim(built,);
            const bound = requireLogBound(built,);
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'an-append-beside-the-trim',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'shadow.jsonl',
            );
            await plantLogToBytes({ logPath, bytes: PLANTED_LOG_BYTES, },);
            const writer = requireWriter(built,)(logPath,);
            /**
             Hit the append beside the trim carries.
             */
            const besideHit = onlyHit(INSIDE_SENTENCE,);

            await Promise.all([
              writer.append(writerRecord({ hits: [besideHit,], },),),
              trim({ logPath, },),
            ],);

            expect((await stat(logPath,)).size,)
              .toBeLessThanOrEqual(bound,);
            /**
             Hits the trimmed log holds, in record order.
             */
            const keptHits = (await readWholeRecords(logPath,))
              .flatMap(function hitsOf(record,) {
                return record.hits;
              },);
            expect(keptHits,)
              .toContainEqual(besideHit,);
          },
        },),
      ],
    },),

    //endregion Hits only, under a size bound

    //region A log that changed under the trim

    describe({
      name: 'a trim whose log changed under it',
      children: [
        it({
          name: 'stands down when an append landed between its read and its rename',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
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
            const planted = await plantLogToBytes({ logPath, bytes: PLANTED_LOG_BYTES, },);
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
            const appendedLine = plantedLine({
              sessionId: 'appended-under-the-trim',
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: FIXTURE_EVENT,
              textBlocks: 1,
              hits: [onlyHit(INSIDE_SENTENCE,),],
            },);
            /**
             Byte size of the log the trim found at the path just before its rename.
             */
            let sizeAtTheCheck = 0;
            const trim = requireTrim(built,);

            const trimResult = await trim({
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

            expect(trimResult.bytesBefore,)
              .toBe(sizeBefore,);
            expect(await readFile(
              logPath,
              'utf8',
            ),)
              .toBe(`${planted.join('\n',)}\n${appendedLine}\n`,);
            expect(trimResult.trimmed,)
              .toBe(false,);
            expect(trimResult.bytesAfter,)
              .toBe(sizeAtTheCheck,);
            expect((await stat(logPath)).ino,)
              .toBe(inodeBefore,);
            expect(await readdir(folder,),)
              .toEqual(['shadow.jsonl',],);
          },
        },),
        it({
          name: 'leaves a log past the bound untrimmed when another holder keeps the lock past the budget',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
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
             Planted records, oldest first.
             */
            const planted = await plantLogToBytes({ logPath, bytes: PLANTED_LOG_BYTES, },);
            /**
             Lock directory a foreign holder keeps, past the short budget but
             not yet stale.
             */
            const lockPath = `${logPath}.lock`;
            await mkdir(lockPath,);
            const trim = requireTrim(built,);

            const trimResult = await trim({
              logPath,
              bounds: {
                staleMs: 60_000,
                retryBudgetMs: 40,
                retryIntervalMs: 5,
              },
            },);

            expect(trimResult.trimmed,)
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
          name: 'leaves a log untrimmed while a live Claude Code handler holds the lock, however old its folder is',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'a-live-claude-code-holder',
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
            const planted = await plantLogToBytes({ logPath, bytes: PLANTED_LOG_BYTES, },);
            const trim = requireTrim(built,);

            const trimResult = await withShadowLogLock({
              logPath,
              work: async function trimBesideTheHolder() {
                // Older than the trim's bound for a folder with no owner record, so only the holder's
                // record, which the trim has to read, keeps the lock.
                const longAgo = new Date(Date.now() - (LOCK_STALE_MS * 2),);
                await utimes(
                  `${logPath}.lock`,
                  longAgo,
                  longAgo,
                );
                return await trim({
                  logPath,
                  bounds: {
                    staleMs: LOCK_STALE_MS,
                    retryBudgetMs: 40,
                    retryIntervalMs: 5,
                  },
                },);
              },
            },);

            expect(trimResult.trimmed,)
              .toBe(false,);
            expect(await readFile(
              logPath,
              'utf8',
            ),)
              .toBe(`${planted.join('\n',)}\n`,);
          },
        },),
        it({
          name: 'stands down when another trim put a file of the same size at the path',
          timeout: 60_000,
          fn: async () => {
            /**
             This case's own folder under the suite's scratch root.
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
            const planted = await plantLogToBytes({ logPath, bytes: PLANTED_LOG_BYTES, },);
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
            const trim = requireTrim(built,);

            const trimResult = await trim({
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

            expect((await stat(logPath)).ino,)
              .toBe(replacementInode,);
            expect(trimResult.trimmed,)
              .toBe(false,);
            expect(trimResult.bytesAfter,)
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
      ],
    },),

    //endregion A log that changed under the trim

    //region The window the seed reads

    describe({
      name: 'readShadowLogTail',
      children: [
        it({
          name: 'reads no more than SEEN_LOG_BYTES from a log larger than the window',
          timeout: 60_000,
          fn: async () => {
            const bound = requireBound(built,);
            const readShadowLogTail = requireTailReader(built,);
            /**
             This case's own folder under the suite's scratch root.
             */
            const folder = join(
              SCRATCH,
              'the-bytes-the-seed-reads',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'larger-than-the-window.jsonl',
            );
            /**
             Oldest record planted, which a whole-file read would reach.
             */
            const oldest = plantedLine({
              sessionId: 'oldest',
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: 'turn_end',
              textBlocks: 0,
              hits: [],
            },);
            /**
             Newest record planted, which every window must reach.
             */
            const newest = plantedLine({
              sessionId: 'newest',
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: 'turn_end',
              textBlocks: 0,
              hits: [onlyHit(INSIDE_SENTENCE,),],
            },);
            const filler: string[] = [oldest,];
            let plantedBytes = Buffer.byteLength(oldest,) + 1;
            while (plantedBytes < (bound * 2)) {
              const line = plantedLine({
                sessionId: 'filler',
                time: '2026-12-04T00:00:00.000Z',
                hookEvent: 'turn_end',
                textBlocks: 0,
                hits: [],
              },);
              filler.push(line,);
              plantedBytes += Buffer.byteLength(line,) + 1;
            }
            filler.push(newest,);
            await writeFile(
              logPath,
              `${filler.join('\n',)}\n`,
              'utf8',
            );

            const window = await readShadowLogTail({ logPath, },);

            expect(window.bytesRead,).toBeLessThanOrEqual(bound,);
            expect(window.lines,).toContain(newest,);
            /**
             First line of the window, which must be a whole record.
             */
            const first = window.lines[0] ?? '';
            let parsed: unknown;
            try {
              parsed = JSON.parse(first,);
            } catch (error) {
              throw new Error(
                `the window's first line is a partial record: ${String(error,)}`,
                { cause: error, },
              );
            }
            expect(parsed,).toBeDefined();
          },
        },),
        it({
          name: 'reads a log smaller than the window whole',
          timeout: 60_000,
          fn: async () => {
            const readShadowLogTail = requireTailReader(built,);
            const folder = join(
              SCRATCH,
              'the-bytes-the-seed-reads',
            );
            await mkdir(
              folder,
              { recursive: true, },
            );
            const logPath = join(
              folder,
              'smaller-than-the-window.jsonl',
            );
            /**
             The log's only record.
             */
            const only = plantedLine({
              sessionId: 'only',
              time: '2026-12-04T00:00:00.000Z',
              hookEvent: 'turn_end',
              textBlocks: 0,
              hits: [],
            },);
            const text = `${only}\n`;
            await writeFile(
              logPath,
              text,
              'utf8',
            );

            const window = await readShadowLogTail({ logPath, },);

            expect(window.bytesRead,).toBe(Buffer.byteLength(text,),);
            expect(window.lines,).toEqual([only,],);
          },
        },),
      ],
    },),

    //endregion The window the seed reads

    //region The window's relation to the Claude Code handler's

    describe({
      name: 'SEEN_LOG_BYTES',
      children: [
        it({
          name: 'holds the records the Claude Code handler of the same log keeps',
          timeout: 60_000,
          fn: async () => {
            const bound = requireBound(built,);
            const source = await readFile(
              CLAUDE_CODE_WINDOW_SOURCE,
              'utf8',
            );
            /* oxlint-disable-next-line no-restricted-syntax/no-regex -- one integer on one declaration line of a fixed source file, with no input size or backtracking to bound */
            const declared = /const SEEN_LOG_LINES = (?<lines>\d+);/u.exec(source,);
            const lines = declared?.groups?.lines;
            if (lines === undefined) {
              throw new Error(
                `the Claude Code handler declares no SEEN_LOG_LINES in ${CLAUDE_CODE_WINDOW_SOURCE}`,
              );
            }
            expect(bound,).toBeGreaterThanOrEqual(Number(lines,) * LARGEST_RECORD_BYTES,);
          },
        },),
      ],
    },),

    //endregion The window's relation to the Claude Code handler's

    //region The bound's relation to the Claude Code handler's

    describe({
      name: 'SHADOW_LOG_MAX_BYTES',
      children: [
        it({
          name: 'equals the bound the Claude Code handler of the same log trims at',
          timeout: 60_000,
          fn: async () => {
            const bound = requireLogBound(built,);
            const source = await readFile(
              CLAUDE_CODE_TRIM_SOURCE,
              'utf8',
            );
            /* oxlint-disable-next-line no-restricted-syntax/no-regex -- one integer on one declaration line of a fixed source file, with no input size or backtracking to bound */
            const declared = /const MEASURED_HITS_ONLY_BYTES_PER_DAY: number = (?<rate>[\d_]+);/u.exec(source,);
            const rate = declared?.groups?.rate;
            if (rate === undefined) {
              throw new Error(
                `the Claude Code handler declares no MEASURED_HITS_ONLY_BYTES_PER_DAY in ${CLAUDE_CODE_TRIM_SOURCE}`,
              );
            }
            /**
             Bytes a day of hits-only records took, as the Claude Code handler declares it.
             */
            const declaredRate = Number(rate.replaceAll('_', ''),);
            expect(bound,)
              .toBe(declaredRate * (DEFAULT_LOG_MAX_AGE_DAYS + 1),);
            expect(built.SHADOW_LOG_KEPT_DAYS,)
              .toBe(DEFAULT_LOG_MAX_AGE_DAYS,);
            expect(built.SHADOW_LOG_KEPT_BYTES,)
              .toBe(declaredRate * DEFAULT_LOG_MAX_AGE_DAYS,);
          },
        },),
      ],
    },),

    //endregion The bound's relation to the Claude Code handler's
  ],
},);
