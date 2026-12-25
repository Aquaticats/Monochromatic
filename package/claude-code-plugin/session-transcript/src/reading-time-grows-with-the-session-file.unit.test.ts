/**
 Time to read a session file grows with the file, not with its square.

 A session file only ever gets longer, and reading it stands in front of every
 caller that asks what the worker was told, so each timing runs one shape of
 file at two sizes in turns on this thread's processor time and checks the
 ratio of the two, never an absolute time. Work in proportion to the file
 measures near 2 and work in proportion to its square near 4.

 The files are read from disk, but the clock does not count the reading
 threads, so what is compared is the work done on what was read.

 @module
 */

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  compareSessionTranscriptAgainstRequestLog,
  readConversationContext,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 72 to 80, measured
 the long session at 1.89 to 2.25, the long line at 1.66 to 2.61 and the
 request log check at 1.89 to 2.28. The same shapes measured 3.61 and more
 when their code took the square of the input.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Characters of one repetition of the long tool result, a short line as a
 program prints it.
 */
const RESULT_LINE = 'one line of what a program printed\n';

/**
 Lines of each tool result in the session that logged its requests, long enough
 that searching all of the request's text for each result costs as it would in
 a real session.
 */
const RESULT_LINES_PER_LOGGED_TURN = 16;

//endregion Bound

//region Fixtures

/**
 Scratch directory for this suite's session files, removed when the module's
 scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(
  scratchRoot(),
  'session-transcript-growth-',
),);

/**
 Logger that drops every message, so writing log lines is not part of a timing.
 */
const silent: Logger = {
  debug: function debug() {},
  error: function error() {},
  fatal: function fatal() {},
  flush: async function flush(): Promise<void> {},
  info: function info() {},
  trace: function trace() {},
  warn: function warn() {},
};

/**
 One record of a session file.
 */
type FixtureRecord = Readonly<Record<string, unknown>>;

/**
 One exchange of a session: what was typed, the answer that calls a tool, and
 the tool's result, each naming the record before it.

 @param turn - Position of the exchange in the session

 @param result - Text the tool answered

 @returns Its three records in file order
 */
function exchange({
  turn,
  result,
}: {
  readonly turn: number;
  readonly result: string;
},): readonly [FixtureRecord, FixtureRecord, FixtureRecord] {
  /**
   Position as the text every identifier of the exchange ends with.
   */
  const id = String(turn,);
  return [
    {
      type: 'user',
      uuid: `typed-${id}`,
      parentUuid: turn === 0 ? null : `result-${String(turn - 1,)}`,
      message: {
        role: 'user',
        content: `typed ${id}`,
      },
    },
    {
      type: 'assistant',
      uuid: `answer-${id}`,
      parentUuid: `typed-${id}`,
      message: {
        role: 'assistant',
        content: [
          {
            type: 'thinking',
            thinking: `thought ${id}`,
          },
          {
            type: 'text',
            text: `answer ${id}`,
          },
          {
            type: 'tool_use',
            id: `toolu_${id}`,
            name: 'Bash',
            input: { command: `ls ${id}`, },
          },
        ],
      },
    },
    {
      type: 'user',
      uuid: `result-${id}`,
      parentUuid: `answer-${id}`,
      message: {
        role: 'user',
        content: [
          {
            type: 'tool_result',
            tool_use_id: `toolu_${id}`,
            content: result,
          },
        ],
      },
    },
  ];
}

/**
 A session of many short exchanges.

 @param turns - Exchanges in the session

 @returns Records in file order
 */
function longSession(turns: number,): readonly FixtureRecord[] {
  return Array.from(
    { length: turns, },
    function exchangeAt(_unused, turn,) {
      return exchange({
        turn,
        result: `result ${String(turn,)}`,
      },);
    },
  )
    .flat();
}

/**
 A session that logged every request: after each exchange the request's new
 messages as blobs, and a record that keeps the earlier ones and names them.

 @param turns - Exchanges in the session

 @returns Records in file order
 */
function sessionWithRequestLog(turns: number,): readonly FixtureRecord[] {
  return Array.from(
    { length: turns, },
    function loggedExchangeAt(_unused, turn,) {
      /**
       Records of this exchange.
       */
      const records = exchange({
        turn,
        result: `${RESULT_LINE.repeat(RESULT_LINES_PER_LOGGED_TURN,)}${String(turn,)}`,
      },);
      /**
       One blob for each message of the exchange.
       */
      const blobs = records.map(function blobOf(record, index,) {
        return {
          type: 'api-request-blob',
          hash: `hash-${String(turn,)}-${String(index,)}`,
          message: record.message,
        };
      },);
      return [
        ...records,
        ...blobs,
        {
          type: 'api-request',
          keep: turn * records.length,
          tail: blobs.map(function hashOf(blob,) {
            return blob.hash;
          },),
        },
      ];
    },
  )
    .flat();
}

/**
 Makes the writer of session files for one shape, which writes each size once
 however many rounds ask for it.

 @param name - Shape, the start of each file's name

 @param records - Records of the session at a size

 @returns Path of the file at a size
 */
function sessionFiles({
  name,
  records,
}: {
  readonly name: string;
  readonly records: (size: number,) => readonly FixtureRecord[];
},): (size: number,) => Promise<string> {
  /**
   Files already written, by size.
   */
  const written = new Map<number, Promise<string>>();
  return async function sessionFile(size: number,): Promise<string> {
    /**
     The writing already started for this size, or one started now.
     */
    const writing = written.get(size,) ?? (async function writeSession(): Promise<string> {
      /**
       Where this shape of this size is written.
       */
      const path = join(
        scratchDirectory.path,
        `${name}-${String(size,)}.jsonl`,
      );
      /**
       One record to a line.
       */
      const lines = records(size,)
        .map(function toLine(record,) {
          return JSON.stringify(record,);
        },)
        .join('\n',);
      await writeFile(
        path,
        `${lines}\n`,
      );
      return path;
    })();
    written.set(
      size,
      writing,
    );
    return await writing;
  };
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'reads the conversation of a long session in time that grows with it',
      fn: async () => {
        /**
         Very many short records in one chain: the walk back through parents,
         the join of each result to its call and the building of the messages
         could each search what they already hold.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: sessionFiles({
            name: 'long',
            records: longSession,
          },),
          run: (transcriptPath,) =>
            readConversationContext({
              transcriptPath,
              logger: silent,
            },),
          size: 2_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'long session',
          measurement,
        },);
      },
    },),

    it({
      name: 'reads a session with a very long line in time that grows with it',
      fn: async () => {
        /**
         One tool result far longer than the blocks the file is read in from
         its end, so the line is put together from very many pieces.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: sessionFiles({
            name: 'long-line',
            records: (lines,) =>
              exchange({
                turn: 0,
                result: RESULT_LINE.repeat(lines,),
              },),
          },),
          run: (transcriptPath,) =>
            readConversationContext({
              transcriptPath,
              logger: silent,
            },),
          size: 200_000,
          // A line this long is one large allocation after another, so a
          // collection that lands on one round moves its ratio far.
          repeats: 15,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'long line',
          measurement,
        },);
      },
    },),

    it({
      name: 'checks a long session against its request log in time that grows with it',
      fn: async () => {
        /**
         Every exchange sends one request holding all messages so far, which
         the log records as how many it keeps and what it adds. Rebuilding
         every request's list, or searching every request's text for every
         message, takes the square of the session.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: sessionFiles({
            name: 'logged',
            records: sessionWithRequestLog,
          },),
          run: async (transcriptPath,) => {
            /**
             Report of the last request, which agrees with the session: the
             whole comparison ran.
             */
            const report = await compareSessionTranscriptAgainstRequestLog({
              transcriptPath,
              selector: 'latest',
              logger: silent,
            },);
            expect(report.status,).toBe('agreement',);
          },
          size: 2_000,
          repeats: 5,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'request log check',
          measurement,
        },);
      },
    },),
  ],
},);
