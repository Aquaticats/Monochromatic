/**
 Pipeline tests for the Bash output filter.
 
 `filterOutput` and the line-collapsing state machine it drives carry the
 branches the filter's own comments argue about: the dedup threshold, runs of
 empty lines, runs interrupted part-way, and the order the transforms run in.
 These cases pin the shipped pipeline rather than the individual predicates,
 which `filter-patterns.unit.test.ts` and `filter-transforms.unit.test.ts`
 cover on their own.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  spawnSync,
} from 'node:child_process';
import {
  createWriteStream,
  type WriteStream,
} from 'node:fs';
import {
  mkdtempDisposable,
  readFile,
} from 'node:fs/promises';
import {
  once,
} from 'node:events';
import {
  randomUUID,
} from 'node:crypto';
import {
  join,
} from 'node:path';
import {
  Readable,
} from 'node:stream';
import {
  fileURLToPath,
} from 'node:url';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  CWD_PREFIX,
  DEDUP_THRESHOLD,
  HOME_DIR,
  MAX_LINE_LENGTH,
  MAX_REPEATED_CHARS,
  PATH_PREFIX_ABSENT,
} from './filter-patterns.ts';
import {
  filterOutput,
  filterOutputTo,
  heldOutputBoundBytes,
  runFilter,
} from './filter.ts';

/**
 Absolute path of the filter module, resolved from this file so the child
 process imports the same source regardless of the working directory.
 */
const FILTER_PATH = fileURLToPath(new URL('filter.ts', import.meta.url,),);

/**
 Directory whose `node_modules` resolves the package's workspace dependencies
 for the child script.
 */
const PACKAGE_ROOT = fileURLToPath(new URL('../..', import.meta.url,),);

/**
 Text the failing stream delivers before it breaks, so losing it would show.
 */
const PARTIAL_TOOL_OUTPUT = 'first line of tool output\nsecond line\n';

/**
 Child script: replaces `process.stdin` with a stream that delivers
 {@link PARTIAL_TOOL_OUTPUT} and then fails, and runs the real filter over it.
 */
const STDIN_FAILURE_SCRIPT = [
  `const { Readable, } = await import('node:stream');`,
  `const { runFilter, } = await import(${JSON.stringify(FILTER_PATH,)});`,
  `const stream = new Readable({ read() {} });`,
  `stream.push(${JSON.stringify(PARTIAL_TOOL_OUTPUT,)});`,
  `setImmediate(function fail() {`,
  `  stream.destroy(new Error('simulated stdin failure',));`,
  `});`,
  `Object.defineProperty(process, 'stdin', { value: stream, configurable: true });`,
  `await runFilter();`,
].join('\n',);

/**
 Characters of a command's output the harness reads back in the controls
 below, handed to the filter as `BASH_MAX_OUTPUT_LENGTH`. Small, so a fixture
 that passes the bound stays cheap; the harness's own default is 30,000.
 */
const HARNESS_READ_BACK_CHARS = 1_000;

/**
 Bytes one UTF-8 code point can take at most, so a harness window of `n`
 characters covers at most `4n` bytes of a command's output.
 */
const MAX_UTF8_BYTES_PER_CODE_POINT = 4;

/**
 Bytes of output the filter holds for filtering under
 {@link HARNESS_READ_BACK_CHARS}, as this suite states the bound's rule.
 */
const BOUND_BYTES = HARNESS_READ_BACK_CHARS * MAX_UTF8_BYTES_PER_CODE_POINT;

/**
 Child script: the real filter entry point over the child's own stdin.
 */
const RUN_FILTER_SCRIPT = [
  `const { runFilter, } = await import(${JSON.stringify(FILTER_PATH,)});`,
  `await runFilter();`,
].join('\n',);

/**
 Runs the real filter entry point over `input` fed to its standard input.
 
 @param input - tool output the child reads as its stdin
 
 @param harnessReadBackChars - window the child is told the harness reads back,
   which sizes the filter's bound
 
 @returns captured stdout, stderr, and whether the run never finished
 */
function runFilterOverStdin(
  {
    input,
    harnessReadBackChars = HARNESS_READ_BACK_CHARS,
  }: {
    readonly input: string;
    readonly harnessReadBackChars?: number;
  },
): {
  readonly stderr: string;
  readonly stdout: string;
  readonly timedOut: boolean;
} {
  /**
   Child run, bounded so a hung stream cannot stall the suite, told the
   harness's read-back window through the variable its owner reads.
   */
  const result = spawnSync(
    'node',
    [
      '--input-type=module-typescript',
      '-e',
      RUN_FILTER_SCRIPT,
    ],
    {
      cwd: PACKAGE_ROOT,
      encoding: 'utf8',
      env: {
        ...process.env,
        BASH_MAX_OUTPUT_LENGTH: String(harnessReadBackChars,),
      },
      input,
      timeout: 30_000,
    },
  );
  return {
    stderr: result.stderr,
    stdout: result.stdout,
    timedOut: result.error !== undefined,
  };
}

/**
 Output under the filter's bound, carrying one of each transformation: a
 noise line, a run at the dedup threshold, an over-long line, and trailing
 whitespace. ASCII only, so a byte count and a character count agree.
 */
const OUTPUT_UNDER_BOUND = `${[
  ' create mode 100644 x',
  'same',
  'same',
  'same',
  'y'.repeat(MAX_LINE_LENGTH + 1,),
  'trailing   ',
  'done',
].join('\n',)}\n`;

/**
 Line long enough that the truncation transform rewrites it, placed past the
 filter's bound so a filter that rewrote it would show.
 */
const OVER_LONG_LINE_PAST_BOUND = 'y'.repeat(MAX_LINE_LENGTH * 2,);

/**
 Output past the filter's bound: a run that only the held part collapses,
 then distinct filler lines carrying the fixture past the bound, then the
 over-long line, then a closing marker. ASCII only, so a byte count and a
 character count agree.
 */
const OUTPUT_PAST_BOUND = `${[
  ...Array.from(
    { length: DEDUP_THRESHOLD, },
    function repeatedLine(): string {
      return 'same';
    },
  ),
  ...Array.from(
    { length: 400, },
    function fillerLine(_, index,): string {
      return `filler ${String(index,)}`;
    },
  ),
  OVER_LONG_LINE_PAST_BOUND,
  'END',
].join('\n',)}\n`;

/**
 Characters Claude Code reads back when `BASH_MAX_OUTPUT_LENGTH` is unset, from
 that variable's documented default.
 */
const HARNESS_DEFAULT_READ_BACK_CHARS = 30_000;

/**
 Largest read-back window `BASH_MAX_OUTPUT_LENGTH` can declare, from that
 variable's documented maximum.
 */
const HARNESS_READ_BACK_CHARS_CEILING = 150_000;

/**
 Bound for a run that must hold all of a fixture: far past anything the unit
 controls hand it.
 */
const LARGE_BOUND_BYTES = 1_000_000;

/**
 Harness window the small-bound controls declare, chosen so that
 {@link SMALL_BOUND_BYTES} lands inside a line of {@link SMALL_INPUT}.
 */
const SMALL_HARNESS_CHARS = 2;

/**
 Bytes the filter holds under {@link SMALL_HARNESS_CHARS}: a harness window of
 `n` characters covers at most `4n` bytes.
 */
const SMALL_BOUND_BYTES = SMALL_HARNESS_CHARS * MAX_UTF8_BYTES_PER_CODE_POINT;

/**
 Chunks of output whose first chunk crosses {@link SMALL_BOUND_BYTES}.
 */
const SMALL_INPUT_CHUNKS = [
  'aa\nbb\ncc\n',
  'dd\n',
];

/**
 Full text of {@link SMALL_INPUT_CHUNKS}, which the bound must leave whole.
 */
const SMALL_INPUT = SMALL_INPUT_CHUNKS.join('',);

/**
 Byte length of the part {@link SMALL_BOUND_BYTES} keeps: the cut lands after
 the last newline inside the bound.
 */
const SMALL_HELD_BYTES = 'aa\nbb\n'.length;

/**
 Bytes {@link SMALL_BOUND_BYTES} leaves unfiltered.
 */
const SMALL_FORWARDED_BYTES = SMALL_INPUT.length - SMALL_HELD_BYTES;

/**
 Output that crosses {@link SMALL_BOUND_BYTES} and carries nothing the
 transforms rewrite, so filtering it and forwarding it give the same bytes.
 */
const OUTPUT_ABOVE_SMALL_BOUND = SMALL_INPUT;

/**
 One character UTF-8 encodes in three bytes, so that a bound can fall inside it.
 */
const MULTI_BYTE_CHARACTER = '✳';

/**
 Character a decoder writes for bytes it cannot decode, which a cut inside a
 code point would leave behind.
 */
const REPLACEMENT_CHARACTER = '\uFFFD';

/**
 Scratch folder holding what the writing controls receive, removed when this
 module's scope unwinds.
 */
await using scratchFolder = await mkdtempDisposable(join(scratchRoot(), 'bash-output-filter-',),);

/**
 A writer collecting everything the filter writes, into a file of its own so
 that the engine's backpressure is real rather than a stand-in's.
 */
type FileWriter = {
  readonly stream: WriteStream;
  readonly waits: number;
  readonly text: () => Promise<string>;
};


/**
 Makes a writer that collects what the filter writes into a file of its own.
 
 @param slow - whether the writer asks the filter to wait after every chunk, as
   a reader slower than the command does
 
 @returns the writable, how often it asked for a wait, and what it received
 */
function makeFileWriter({ slow, }: { readonly slow: boolean; },): FileWriter {
  /**
   File this writer collects into, unique so writers never share one.
   */
  const path = join(scratchFolder.path, `${randomUUID()}.log`,);
  /**
   Writable backed by that file, with a small buffer when it must ask for waits.
   */
  const stream = createWriteStream(path, {
    highWaterMark: slow ? 1 : LARGE_BOUND_BYTES,
  },);
  /**
   Times the writable asked the filter to wait for it.
   */
  let waits = 0;
  stream.on('drain', function countedDrain(): void {
    waits += 1;
  },);
  /**
   The writer as the filter sees it, plus what the test reads back.
   */
  const writer: FileWriter = {
    stream,
    get waits(): number {
      return waits;
    },
    text: async function text(): Promise<string> {
      stream.end();
      await once(
        stream,
        'close',
      );
      return readFile(
        path,
        'utf8',
      );
    },
  };
  return writer;
}

/**
 Byte offset where the held part of `input` ends: after the last newline at or
 before the bound, which is where the filter can stop holding text without
 splitting a line.
 
 @param input - tool output whose first bytes stay under the bound
 
 @returns length of the part the filter holds, in bytes
 */
function heldPartEnd(input: string,): number {
  /**
   Last newline inside the window the filter holds, or -1 when it holds no whole line.
   */
  const lastNewline = input.slice(0, BOUND_BYTES,)
    .lastIndexOf('\n',);
  return lastNewline === (-1) ? BOUND_BYTES : lastNewline + 1;
}

/**
 Runs the filter with a stdin stream that fails mid-read.
 
 @returns captured stdout, stderr, and whether the run never finished
 */
function runFilterOverFailingStdin(): {
  readonly stderr: string;
  readonly stdout: string;
  readonly timedOut: boolean;
} {
  /**
   Child run, bounded so a hung stream cannot stall the suite.
   */
  const result = spawnSync(
    'node',
    [
      '--input-type=module-typescript',
      '-e',
      STDIN_FAILURE_SCRIPT,
    ],
    {
      cwd: PACKAGE_ROOT,
      encoding: 'utf8',
      input: '',
      timeout: 30_000,
    },
  );
  return {
    stderr: result.stderr,
    stdout: result.stdout,
    timedOut: result.error !== undefined,
  };
}

await describe({
  name: filterOutput.name,
  children: [
    it({
      name: 'returns the empty string for empty input',
      fn: async () => {
        expect(filterOutput('',),).toBe('',);
      },
    },),
    it({
      name: 'keeps a run below the dedup threshold verbatim',
      fn: async () => {
        /**
         Line repeated one time fewer than the collapse threshold.
         */
        const repeated = Array.from(
          { length: DEDUP_THRESHOLD - 1, },
          function repeatLine(): string {
            return 'hello';
          },
        ).join('\n',);
        expect(filterOutput(repeated,),).toBe(repeated,);
      },
    },),
    it({
      name: 'collapses a run that reaches the dedup threshold',
      fn: async () => {
        /**
         Line repeated exactly the collapse threshold number of times.
         */
        const repeated = Array.from(
          { length: DEDUP_THRESHOLD, },
          function repeatLine(): string {
            return 'hello';
          },
        ).join('\n',);
        expect(filterOutput(repeated,),)
          .toBe(`hello (x${String(DEDUP_THRESHOLD,)} repeated lines)`,);
      },
    },),
    it({
      name: 'keeps a single occurrence of a line',
      fn: async () => {
        expect(filterOutput('hello',),).toBe('hello',);
      },
    },),
    it({
      name: 'collapses a run of empty lines past the threshold',
      fn: async () => {
        /**
         Blank run exactly at the collapse threshold.
         */
        const blankRun = '\n'.repeat(DEDUP_THRESHOLD - 1,);
        expect(filterOutput(blankRun,),)
          .toBe(` (x${String(DEDUP_THRESHOLD,)} repeated lines)`,);
      },
    },),
    it({
      name: 'keeps a run that is interrupted before the threshold',
      fn: async () => {
        expect(filterOutput('a\na\nb\na\na',),).toBe('a\na\nb\na\na',);
      },
    },),
    it({
      name: 'collapses two separate long runs independently',
      fn: async () => {
        /**
         Marker the pipeline emits for a collapsed run of `line`.
         */
        const marker = (line: string,): string => `${
          line
        } (x${String(DEDUP_THRESHOLD,)} repeated lines)`;
        /**
         Two runs of the threshold length, written as one input buffer.
         */
        const twoRuns = [
          ...Array.from(
            { length: DEDUP_THRESHOLD, },
            function firstRun(): string {
              return 'a';
            },
          ),
          ...Array.from(
            { length: DEDUP_THRESHOLD, },
            function secondRun(): string {
              return 'b';
            },
          ),
        ].join('\n',);
        expect(filterOutput(twoRuns,),)
          .toBe(`${marker('a',)}\n${marker('b',)}`,);
      },
    },),
    it({
      name: 'strips noise lines before deduplication',
      fn: async () => {
        /**
         Noise line the git-mode predicate claims, appearing as a run so a
         dedup-before-strip order would leave a marker behind.
         */
        const noiseRun = Array.from(
          { length: DEDUP_THRESHOLD, },
          function noiseLine(): string {
            return ' create mode 100644 foo.ts';
          },
        ).join('\n',);
        expect(filterOutput(`${noiseRun}\nreal output`,),)
          .toBe('real output',);
      },
    },),
    it({
      name: 'trims trailing whitespace before comparing lines',
      fn: async () => {
        expect(
          filterOutput(
            Array.from(
              { length: DEDUP_THRESHOLD, },
              function paddedLine(): string {
                return 'hello   ';
              },
            ).join('\n',),
          ),
        ).toBe(`hello (x${String(DEDUP_THRESHOLD,)} repeated lines)`,);
      },
    },),
    it({
      name: 'truncates an over-long line through the pipeline',
      fn: async () => {
        /**
         Single output line one character over the truncation limit.
         */
        const overLong = 'x'.repeat(MAX_LINE_LENGTH + 1,);
        expect(filterOutput(overLong,),)
          .toBe(`${'x'.repeat(MAX_LINE_LENGTH,)}... [${String(MAX_LINE_LENGTH + 1,)} chars]`,);
      },
    },),
    it({
      name: 'collapses a line-initial working-directory path',
      fn: async () => {
        if (CWD_PREFIX === PATH_PREFIX_ABSENT) {
          // Nothing to collapse here; the filter must then pass the line through.
          expect(filterOutput('/repo/src/index.ts',),).toBe('/repo/src/index.ts',);
          return;
        }
        expect(filterOutput(`${CWD_PREFIX}src/index.ts`,),).toBe('src/index.ts',);
      },
    },),
    it({
      name: 'collapses a line-initial home path',
      fn: async () => {
        if (HOME_DIR === PATH_PREFIX_ABSENT) {
          expect(filterOutput('/home/alice/notes.md',),).toBe('/home/alice/notes.md',);
          return;
        }
        expect(filterOutput(`${HOME_DIR}/notes.md`,),).toBe('~/notes.md',);
      },
    },),
    it({
      name: 'collapses long character runs in a surviving line',
      fn: async () => {
        /**
         Run of a non-word character long enough for the character collapse.
         */
        const separator = '='.repeat(MAX_LINE_LENGTH,);
        expect(filterOutput(separator,),)
          .toBe(`${'='.repeat(MAX_REPEATED_CHARS,)} (x${String(MAX_LINE_LENGTH,)} repeated characters)`,);
      },
    },),

    describe({
      name: heldOutputBoundBytes.name,
      children: [
        it({
          name: 'reads the harness window out of the environment as bytes',
          fn: async () => {
            expect(heldOutputBoundBytes({
              BASH_MAX_OUTPUT_LENGTH: String(HARNESS_READ_BACK_CHARS,),
            },),)
              .toBe(BOUND_BYTES,);
          },
        },),
        it({
          name: 'falls back to the harness default window when the variable is unset',
          fn: async () => {
            expect(heldOutputBoundBytes({},),)
              .toBe(HARNESS_DEFAULT_READ_BACK_CHARS * MAX_UTF8_BYTES_PER_CODE_POINT,);
          },
        },),
        it({
          name: 'clamps a window past the largest the harness declares',
          fn: async () => {
            expect(heldOutputBoundBytes({
              BASH_MAX_OUTPUT_LENGTH: String(HARNESS_READ_BACK_CHARS_CEILING * 2,),
            },),)
              .toBe(HARNESS_READ_BACK_CHARS_CEILING * MAX_UTF8_BYTES_PER_CODE_POINT,);
          },
        },),
        ...[
          '30000k',
          '0',
          '',
          ' 4000',
        ].map(function unreadableWindow(value,) {
          return it({
            name: `keeps the harness default window for the value ${JSON.stringify(value,)}`,
            fn: async () => {
              expect(heldOutputBoundBytes({ BASH_MAX_OUTPUT_LENGTH: value, },),)
                .toBe(HARNESS_DEFAULT_READ_BACK_CHARS * MAX_UTF8_BYTES_PER_CODE_POINT,);
            },
          },);
        },),
      ],
    },),

    describe({
      name: filterOutputTo.name,
      children: [
        it({
          name: 'filters output that never reaches the bound exactly as filterOutput does',
          fn: async () => {
            /**
             Writer collecting everything the filter writes for the model.
             */
            const output = makeFileWriter({ slow: false, },);
            /**
             Writer collecting the lines the filter reports.
             */
            const diagnostics = makeFileWriter({ slow: false, },);
            await filterOutputTo({
              input: Readable.from([PARTIAL_TOOL_OUTPUT,],),
              output: output.stream,
              diagnostics: diagnostics.stream,
              boundBytes: LARGE_BOUND_BYTES,
            },);
            expect(await output.text(),)
              .toBe(filterOutput(PARTIAL_TOOL_OUTPUT,),);
            expect(await diagnostics.text(),)
              .toBe('',);
          },
        },),
        it({
          name: 'forwards the bytes past the bound unchanged and counts them on stderr',
          fn: async () => {
            /**
             Writer collecting everything the filter writes for the model.
             */
            const output = makeFileWriter({ slow: false, },);
            /**
             Writer collecting the lines the filter reports.
             */
            const diagnostics = makeFileWriter({ slow: false, },);
            await filterOutputTo({
              input: Readable.from(SMALL_INPUT_CHUNKS,),
              output: output.stream,
              diagnostics: diagnostics.stream,
              boundBytes: SMALL_BOUND_BYTES,
            },);
            expect(await output.text(),)
              .toBe(SMALL_INPUT,);
            expect(await diagnostics.text(),)
              .toBe(`bash-output-filter: output passed the filter's ${String(SMALL_BOUND_BYTES,)}-byte bound, forwarding ${String(SMALL_FORWARDED_BYTES,)} bytes after it unfiltered\n`,);
          },
        },),
        it({
          name: 'starts the forwarded part at the code point after the cut, not inside one',
          fn: async () => {
            /**
             Writer collecting everything the filter writes for the model.
             */
            const output = makeFileWriter({ slow: false, },);
            /**
             Output of three three-byte characters, the second of which the bound splits.
             */
            const multiByte = MULTI_BYTE_CHARACTER.repeat(3,);
            await filterOutputTo({
              input: Readable.from([Buffer.from(multiByte, 'utf8',),],),
              output: output.stream,
              diagnostics: makeFileWriter({ slow: false, },).stream,
              boundBytes: SMALL_BOUND_BYTES,
            },);
            /**
             Everything the filter wrote for the model, read back once.
             */
            const written = await output.text();
            expect(written,)
              .toBe(multiByte,);
            expect(written,)
              .not.toContain(REPLACEMENT_CHARACTER,);
          },
        },),
        it({
          name: 'decodes a multi-byte character split across two chunks',
          fn: async () => {
            /**
             Writer collecting everything the filter writes for the model.
             */
            const output = makeFileWriter({ slow: false, },);
            /**
             UTF-8 bytes of one character, split mid-sequence across two chunks.
             */
            const encoded = Buffer.from(MULTI_BYTE_CHARACTER, 'utf8',);
            await filterOutputTo({
              input: Readable.from([
                encoded.subarray(
                  0,
                  1,
                ),
                encoded.subarray(1,),
              ],),
              output: output.stream,
              diagnostics: makeFileWriter({ slow: false, },).stream,
              boundBytes: LARGE_BOUND_BYTES,
            },);
            expect(await output.text(),)
              .toBe(MULTI_BYTE_CHARACTER,);
          },
        },),
        it({
          name: 'keeps the bytes that arrived when the stream fails part-way',
          fn: async () => {
            /**
             Writer collecting everything the filter writes for the model.
             */
            const output = makeFileWriter({ slow: false, },);
            /**
             Writer collecting the lines the filter reports.
             */
            const diagnostics = makeFileWriter({ slow: false, },);
            /**
             Stream that delivers one line and then fails.
             */
            const stream = new Readable({ read() {}, },);
            stream.push(PARTIAL_TOOL_OUTPUT,);
            /**
             Filter run over that stream, which must keep the bytes and report the failure.
             */
            const run = filterOutputTo({
              input: stream,
              output: output.stream,
              diagnostics: diagnostics.stream,
              boundBytes: LARGE_BOUND_BYTES,
            },);
            setImmediate(function fail() {
              stream.destroy(new Error('simulated stdin failure',),);
            },);
            await run;
            expect(await output.text(),)
              .toBe(PARTIAL_TOOL_OUTPUT,);
            expect(await diagnostics.text(),)
              .toContain('simulated stdin failure',);
          },
        },),
        it({
          name: 'keeps the bytes past the bound when the read fails after them',
          fn: async () => {
            /**
             Writer collecting everything the filter writes for the model.
             */
            const output = makeFileWriter({ slow: false, },);
            /**
             Writer collecting the lines the filter reports.
             */
            const diagnostics = makeFileWriter({ slow: false, },);
            /**
             Stream that delivers more than the bound before it fails.
             */
            const stream = new Readable({ read() {}, },);
            stream.push(OUTPUT_ABOVE_SMALL_BOUND,);
            /**
             Filter run that crosses the bound and then loses the stream.
             */
            const run = filterOutputTo({
              input: stream,
              output: output.stream,
              diagnostics: diagnostics.stream,
              boundBytes: SMALL_BOUND_BYTES,
            },);
            setImmediate(function fail() {
              stream.destroy(new Error('simulated stdin failure',),);
            },);
            await run;
            expect(await output.text(),)
              .toBe(OUTPUT_ABOVE_SMALL_BOUND,);
            /**
             Lines the filter reported, read back once.
             */
            const reported = await diagnostics.text();
            expect(reported,)
              .toContain('simulated stdin failure',);
            expect(reported,)
              .toContain(`${String(SMALL_BOUND_BYTES,)}-byte bound`,);
          },
        },),
        it({
          name: 'waits for a slow writer to ask for more instead of buffering past it',
          fn: async () => {
            /**
             Writer that asks the filter to wait after every chunk, standing in for
             a reader slower than the command.
             */
            const output = makeFileWriter({ slow: true, },);
            await filterOutputTo({
              input: Readable.from([
                OUTPUT_ABOVE_SMALL_BOUND,
                OUTPUT_ABOVE_SMALL_BOUND,
              ],),
              output: output.stream,
              diagnostics: makeFileWriter({ slow: false, },).stream,
              boundBytes: SMALL_BOUND_BYTES,
            },);
            expect(await output.text(),)
              .toBe(OUTPUT_ABOVE_SMALL_BOUND + OUTPUT_ABOVE_SMALL_BOUND,);
            expect(output.waits,)
              .toBeGreaterThan(0,);
          },
        },),
      ],
    },),

    describe({
      name: 'runFilter over output under the filter\'s bound',
      children: [
        it({
          name: 'writes every byte of it, filtered as before, and says nothing on stderr',
          fn: async () => {
            /**
             Filter run over output that never reaches the bound.
             */
            const run = runFilterOverStdin({ input: OUTPUT_UNDER_BOUND, },);
            expect(run.timedOut,)
              .toBe(false,);
            expect(run.stdout,)
              .toBe(filterOutput(OUTPUT_UNDER_BOUND,),);
            expect(run.stderr,)
              .toBe('',);
          },
        },),
      ],
    },),

    describe({
      name: 'runFilter over output past the filter\'s bound',
      children: [
        it({
          name: 'writes every byte it was given, filtered before the bound and unchanged after it',
          fn: async () => {
            /**
             Byte offset where the held, filtered part of the fixture ends.
             */
            const heldPartBytes = heldPartEnd(OUTPUT_PAST_BOUND,);
            /**
             First bytes of the fixture, which the filter holds and rewrites.
             */
            const heldPart = OUTPUT_PAST_BOUND.slice(0, heldPartBytes,);
            /**
             Remaining bytes of the fixture, which the filter forwards as they arrive.
             */
            const forwardedPart = OUTPUT_PAST_BOUND.slice(heldPartBytes,);
            /**
             Filter run over the long fixture.
             */
            const run = runFilterOverStdin({ input: OUTPUT_PAST_BOUND, },);
            expect(run.timedOut,)
              .toBe(false,);
            expect(run.stdout,)
              .toBe(filterOutput(heldPart,) + forwardedPart,);
            expect(run.stdout,)
              .toContain(OVER_LONG_LINE_PAST_BOUND,);
            expect(run.stderr.trimEnd(),)
              .toContain(`${String(BOUND_BYTES,)}-byte bound`,);
            expect(run.stderr.trimEnd(),)
              .toContain(`${String(forwardedPart.length,)} bytes after it unfiltered`,);
            expect(run.stderr.trimEnd()
              .split('\n',),)
              .toHaveLength(1,);
          },
        },),
      ],
    },),

    describe({
      name: 'runFilter when the stdin read fails',
      children: [
        it({
          name: 'forwards the partial tool output and reports the failure on stderr',
          fn: async () => {
            /**
             Filter run over the failing stream.
             */
            const run = runFilterOverFailingStdin();
            expect(run.timedOut,)
              .toBe(false,);
            expect(run.stdout,)
              .toBe(PARTIAL_TOOL_OUTPUT,);
            expect(run.stderr,)
              .toContain('simulated stdin failure',);
          },
        },),
      ],
    },),
  ],
},);
