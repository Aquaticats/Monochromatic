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
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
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
 Milliseconds a case waits for the append its fired event started, which the
 handler runs without waiting for.
 */
const APPEND_DEADLINE_MS = 20_000;

/**
 File the Claude Code handler of the same log declares its window in.
 */
const CLAUDE_CODE_WINDOW_SOURCE = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'claude-code-plugin',
  'source',
  'src',
  'handler',
  'cost-dismissal',
  'shadow-record.ts',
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
              sessionId: 'planted-before-the-window',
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
              sessionId: 'planted-inside-the-window',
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
                const ctx = createStandInContext({ sessionId: 'inside-and-before-the-window', },);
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
          name: 'appends a record that carries no hits',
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

            const records = await withShadowLog({
              logPath,
              run: async () => {
                const host = createStandInHost();
                const ctx = createStandInContext({ sessionId: 'no-hits', },);
                built.recordCostDismissals(host.api,);
                await fire({
                  host,
                  event: 'tool_call',
                  payload: {
                    type: 'tool_call',
                    toolName: 'read',
                    toolCallId: 'call-2',
                    input: {},
                  },
                  ctx,
                },);
                return waitForRecords({
                  logPath,
                  wanted: 1,
                },);
              },
            },);

            expect(records,).toHaveLength(1,);
            const record = JSON.parse(records[0] ?? '',) as {
              readonly hookEvent: string;
              readonly hits: readonly DismissalHit[];
              readonly textBlocks: number;
            };
            expect(record.hits,).toEqual([],);
            expect(record.hookEvent,).toBe(FIXTURE_EVENT,);
            expect(record.textBlocks,).toBe(0,);
          },
        },),
      ],
    },),

    //endregion The seeded seen set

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
  ],
},);
