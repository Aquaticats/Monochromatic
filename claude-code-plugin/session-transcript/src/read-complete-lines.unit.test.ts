import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  readCompleteTranscriptLines,
  type ReadCompleteTranscriptLinesOptions,
} from '../dist/final/node/index.mjs';

/**
 Scratch directory for this suite's line fixtures, removed when this module's scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'session-transcript-lines-',),);

/**
 Fixture root this suite shares; the disposable scratch directory owns its removal.
 */
const SCRATCH = scratchDirectory.path;

/**
 Length of the long fixture text, large enough to cross Node's stream chunk boundaries.
 */
const LONG_TEXT_LENGTH = 200_000;

/**
 Tail window size for the cut-first-line fixture.
 */
const CUT_WINDOW_BYTES = 64;

/**
 Writes one session fixture file under the scratch root.
 
 @param options - fixture directory, file name and file content
 
 @returns absolute path of the written fixture
 
 @example
 ```ts
 await writeFixture({ directory: SCRATCH, name: 'one.jsonl', content: '{}\n' });
 ```
 */
async function writeFixture({
  directory,
  name,
  content,
}: Readonly<{
  readonly directory: string;
  readonly name: string;
  readonly content: string;
}>): Promise<string> {
  /**
   Path of the fixture file.
   */
  const path = join(directory, name,);
  await writeFile(
    path,
    content,
    'utf8',
  );
  return path;
}

/**
 Collects every line a complete-line read yields.
 
 @param options - transcript path and optional tail window size
 
 @returns lines in yielded order
 
 @example
 ```ts
 await collectLines({ transcriptPath: path });
 ```
 */
async function collectLines(options: ReadCompleteTranscriptLinesOptions,): Promise<string[]> {
  /**
   Lines yielded by the reader.
   */
  const lines: string[] = [];
  for await (const line of readCompleteTranscriptLines(options,)) {
    lines.push(line,);
  }
  return lines;
}

/**
 Consumes a complete-line read and returns the failure it threw, if any.
 
 @param options - transcript path and optional tail window size
 
 @returns caught failure, or undefined when the read succeeded
 
 @example
 ```ts
 await readFailureOf({ transcriptPath: path, tailBytes: -1 });
 ```
 */
async function readFailureOf(options: ReadCompleteTranscriptLinesOptions,): Promise<unknown> {
  /**
   Failure caught from consuming the generator.
   */
  let caught: unknown;
  try {
    for await (const line of readCompleteTranscriptLines(options,)) {
      expect(line,).toBeDefined();
    }
  }
  catch (error: unknown) {
    caught = error;
  }
  return caught;
}

await describe({
  name: readCompleteTranscriptLines.name,
  children: [
    it({
      name: 'reads complete lines and leaves an unterminated last line unread',
      fn: async () => {
        /**
         Fixture file holding two complete lines and one partial last line.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'partial-last.jsonl',
          content: 'first\nsecond\npartial-without-newline',
        },);
        expect(await collectLines({ transcriptPath, },),).toEqual(['first', 'second',],);
      },
    },),
    it({
      name: 'yields a blank line between records as an empty string',
      fn: async () => {
        /**
         Fixture file holding a blank line between two complete lines.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'blank-line.jsonl',
          content: 'first\n\nsecond\n',
        },);
        expect(await collectLines({ transcriptPath, },),).toEqual(['first', '', 'second',],);
      },
    },),
    it({
      name: 'drops a first line cut by a tail window and keeps the complete lines after it',
      fn: async () => {
        /**
         Cut first line longer than the tail window.
         */
        const cutLine = 'x'.repeat(CUT_WINDOW_BYTES * 2,);
        /**
         Fixture file whose tail window begins inside its first line.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'cut-first.jsonl',
          content: `${cutLine}\nkept-one\nkept-two\n`,
        },);
        expect(await collectLines({
          transcriptPath,
          tailBytes: CUT_WINDOW_BYTES,
        },),).toEqual(['kept-one', 'kept-two',],);
      },
    },),
    it({
      name: 'reads the whole file when the tail window is larger than the file',
      fn: async () => {
        /**
         Fixture file shorter than the requested tail window.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'large-window.jsonl',
          content: 'first\nsecond\n',
        },);
        expect(await collectLines({
          transcriptPath,
          tailBytes: 4_096,
        },),).toEqual(['first', 'second',],);
      },
    },),
    it({
      name: 'assembles a line longer than one stream chunk without losing or splitting it',
      fn: async () => {
        /**
         Long fixture line text crossing stream chunk boundaries.
         */
        const longLine = 'z'.repeat(LONG_TEXT_LENGTH,);
        /**
         Fixture file holding the very long line and a short following line.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'long-line.jsonl',
          content: `${longLine}\nafter\n`,
        },);
        expect(await collectLines({ transcriptPath, },),).toEqual([longLine, 'after',],);
      },
    },),
    it({
      name: 'rejects a negative or fractional tail window size',
      fn: async () => {
        /**
         Fixture path used only to reach the option validation.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'tail-validation.jsonl',
          content: 'first\n',
        },);
        expect(await readFailureOf({
          transcriptPath,
          tailBytes: -1,
        },),).toBeInstanceOf(RangeError,);
        expect(await readFailureOf({
          transcriptPath,
          tailBytes: 1.5,
        },),).toBeInstanceOf(RangeError,);
      },
    },),
  ],
},);
