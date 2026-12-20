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
  FIRST_END_READ_BYTES,
  readCompleteTranscriptLinesFromEnd,
} from '../dist/final/node/index.mjs';

/**
 Scratch directory for this suite's reverse-line fixtures, removed when this module's scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'session-transcript-lines-from-end-',),);

/**
 Fixture root this suite shares; the disposable scratch directory owns its removal.
 */
const SCRATCH = scratchDirectory.path;

/**
 Writes one fixture file under the scratch root.

 @param name - fixture file name

 @param content - exact file text

 @returns absolute path of the written fixture
 */
async function writeFixture({
  name,
  content,
}: {
  readonly name: string;
  readonly content: string;
}): Promise<string> {
  /**
   Path of the fixture file.
   */
  const path = join(
    SCRATCH,
    name,
  );
  await writeFile(
    path,
    content,
    'utf8',
  );
  return path;
}

/**
 Collects every complete line read backwards from a fixture.

 @param transcriptPath - fixture file to read

 @returns complete lines from last to first with their byte offsets

 @example
 ```ts
 await collectLinesFromEnd({ transcriptPath: '/fixture.jsonl' });
 ```
 */
async function collectLinesFromEnd({ transcriptPath, }: {
  readonly transcriptPath: string;
},): Promise<readonly Readonly<{
  readonly line: string;
  readonly startByte: number;
  readonly endByte: number;
}>[]> {
  /**
   Lines collected in yielded order.
   */
  const lines: Readonly<{
    readonly line: string;
    readonly startByte: number;
    readonly endByte: number;
  }>[] = [];
  for await (const entry of readCompleteTranscriptLinesFromEnd({ transcriptPath, },)) {
    lines.push(entry,);
  }
  return lines;
}

await describe({
  name: readCompleteTranscriptLinesFromEnd.name,
  children: [
    it({
      name: 'yields complete lines from last to first with byte offsets and leaves an unterminated last line unread',
      fn: async () => {
        /**
         Fixture with two complete lines and one unterminated trailing line.
         */
        const transcriptPath = await writeFixture({
          name: 'partial-last.jsonl',
          content: 'first\nsecond\npartial-without-newline',
        },);
        expect(await collectLinesFromEnd({ transcriptPath, },),).toEqual([
          { line: 'second', startByte: 6, endByte: 12, },
          { line: 'first', startByte: 0, endByte: 5, },
        ],);
      },
    },),
    it({
      name: 'yields blank lines and multi-byte text with their byte offsets',
      fn: async () => {
        /**
         Fixture with multi-byte text, a blank line and a final newline.
         */
        const transcriptPath = await writeFixture({
          name: 'blank-and-multibyte.jsonl',
          content: 'é\n\nz\n',
        },);
        expect(await collectLinesFromEnd({ transcriptPath, },),).toEqual([
          { line: 'z', startByte: 4, endByte: 5, },
          { line: '', startByte: 3, endByte: 3, },
          { line: 'é', startByte: 0, endByte: 2, },
        ],);
      },
    },),
    it({
      name: 'yields nothing for a file with no newline',
      fn: async () => {
        /**
         Fixture holding one unterminated line.
         */
        const transcriptPath = await writeFixture({
          name: 'no-newline.jsonl',
          content: 'no-newline-at-all',
        },);
        expect(await collectLinesFromEnd({ transcriptPath, },),).toEqual([],);
      },
    },),
    it({
      name: 'assembles a multi-byte line that crosses the first read block boundary',
      fn: async () => {
        /**
         Text whose first byte length alone reaches the first read block and whose characters are two bytes each.
         */
        const lineText = `head-${'é'.repeat(FIRST_END_READ_BYTES / 2,)}-tail`;
        /**
         Fixture holding that line as its only complete line.
         */
        const transcriptPath = await writeFixture({
          name: 'block-crossing-line.jsonl',
          content: `${lineText}\n`,
        },);
        /**
         Byte count of the line without its newline.
         */
        const lineByteLength = Buffer.byteLength(lineText, 'utf8',);
        expect(lineByteLength,).toBeGreaterThan(FIRST_END_READ_BYTES,);
        expect(await collectLinesFromEnd({ transcriptPath, },),).toEqual([
          { line: lineText, startByte: 0, endByte: lineByteLength, },
        ],);
      },
    },),
  ],
},);
