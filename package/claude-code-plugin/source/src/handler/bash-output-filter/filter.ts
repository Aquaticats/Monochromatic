/**
 Filter pipeline for Bash tool output.
 
 `runFilter` is the entry-point function called by the per-plugin filter shim.
 It streams stdin, holding at most {@link heldOutputBoundBytes}'s number of
 bytes: the held part is filtered, every byte past it is forwarded unfiltered
 as it arrives, and one line on stderr names the bound and counts the bytes
 forwarded.
 
 Which failures keep the tool output: a failed stdin read still forwards every
 byte that reached the filter before the stream broke, and a failed
 transformation writes the input back unchanged. Both report on stderr, which
 carries no hook protocol. Losing a command's output is worse than showing it
 unfiltered.
 
 @module
 */

import {
  once,
} from 'node:events';
import type {
  Writable,
} from 'node:stream';

import {
  isDigit,
} from '@monochromatic-dev/agent-harness-shared-text-scan/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  collapseCwdPaths,
  collapseHomePaths,
  collapseRepeatedChars,
  flushRepeated,
  shouldStripLine,
  truncateLine,
} from './filter-transforms.ts';

/**
 Module logger for the filter pipeline.
 */
const loggerForFilter = tagged({ tag: 'bash-output-filter', },);

//region Held-output bound

/**
 Environment variable Claude Code reads to size how much of a Bash command's
 output reaches the model.
 */
const HARNESS_READ_BACK_VARIABLE = 'BASH_MAX_OUTPUT_LENGTH';

/**
 Characters of a command's output Claude Code reads back when
 {@link HARNESS_READ_BACK_VARIABLE} is unset: that variable's documented default
 of 30,000 (https://code.claude.com/docs/en/env-vars).
 */
const HARNESS_READ_BACK_CHARS_DEFAULT = 30_000;

/**
 Largest read-back window the same variable can declare, 150,000 characters per
 the same page, `BASH_MAX_OUTPUT_LENGTH`: "default: 30000; maximum: 150000".
 A larger number is clamped to it, because the harness reads no more and holding
 more would only cost the filter memory.
 */
const HARNESS_READ_BACK_CHARS_CEILING = 150_000;

/**
 Bytes one UTF-8 code point can take at most, so a read-back window of `n`
 characters covers at most `4n` bytes whatever text fills it.
 */
const MAX_UTF8_BYTES_PER_CODE_POINT = 4;

/**
 Bytes of a command's output the filter holds for filtering, and past which it
 forwards the arriving bytes unfiltered.
 
 The harness's own read-back window read as bytes: the filter holds
 {@link MAX_UTF8_BYTES_PER_CODE_POINT} bytes for each character that window can
 carry, so the part it filters covers every byte the harness could keep, and no
 command's output size decides how much memory the filter holds.
 
 @param env - environment the harness gives the piped command
 
 @returns bytes the filter holds at most, 120,000 by default and 600,000 at the ceiling
 
 @example
 ```ts
 heldOutputBoundBytes({ BASH_MAX_OUTPUT_LENGTH: '4000' }); // 16000
 ```
 */
function heldOutputBoundBytes(env: Readonly<NodeJS.ProcessEnv>,): number {
  return readBackChars(env,) * MAX_UTF8_BYTES_PER_CODE_POINT;
}

/**
 Read-back window the harness declares, in characters, or its documented
 default when the variable is absent or unusable.
 
 @param env - environment the harness gives the piped command
 
 @returns characters the harness reads back, at most {@link HARNESS_READ_BACK_CHARS_CEILING}
 */
function readBackChars(env: Readonly<NodeJS.ProcessEnv>,): number {
  /**
   Value as the harness's variable spells it, absent when it is unset.
   */
  const declared = env[HARNESS_READ_BACK_VARIABLE];
  if ((declared === undefined) || (!isDecimalDigits(declared,)))
    return HARNESS_READ_BACK_CHARS_DEFAULT;
  /**
   Declared window, clamped to the harness's own ceiling.
   */
  const declaredChars = Math.trunc(Number(declared,),);
  if (declaredChars <= 0)
    return HARNESS_READ_BACK_CHARS_DEFAULT;
  return Math.min(
    declaredChars,
    HARNESS_READ_BACK_CHARS_CEILING,
  );
}

/**
 Whether `value` is a non-empty run of decimal digits, the only shape the
 harness reads as a character count.
 
 @param value - candidate character count
 
 @returns whether every character of the value is a decimal digit
 
 @example
 ```ts
 isDecimalDigits('30000'); // true
 isDecimalDigits('30k');   // false
 ```
 */
function isDecimalDigits(value: string,): boolean {
  if (value.length === 0)
    return false;
  for (const character of value) {
    if (!isDigit(character,))
      return false;
  }
  return true;
}

//endregion
/**
 Applies all filter transformations to raw tool output.
 
 @param input - raw stdout/stderr text from the Bash tool
 
 @returns filtered text with boilerplate, long lines, duplicates, and trailing
   whitespace removed
 
 @example
 ```ts
 filterOutput('hello\nhello\nhello\nworld'); // 'hello (x3 repeated lines)\nworld'
 ```
 */
function filterOutput(input: string,): string {
  return collapseLines(input.split('\n',),)
    .join('\n',);
}

/**
 Applies per-line transformations and collapses consecutive duplicates,
 returning the resulting lines.
 
 Helper-function shape: encapsulates the mutable state machine
 (`prevLine`, `repeatCount`) needed to detect and collapse runs of
 identical lines without leaking those bindings to callers.
 
 @param lines - raw lines from the input, before transformations
 
 @returns processed lines with duplicates collapsed via {@link flushRepeated}
 
 @example
 ```ts
 const out = collapseLines(['hello', 'hello', 'world']);
 ```
 */
function collapseLines(lines: readonly string[],): string[] {
  /**
   Output buffer that receives each line (or `(xN)` marker) once duplicates are flushed.
   */
  const result: string[] = [];
  /**
   Last line emitted, compared against the next line to detect runs of duplicates.
   */
  let prevLine = '';
  /**
   Number of consecutive occurrences of `prevLine` so far in the current run.
   */
  let repeatCount = 0;

  for (const rawLine of lines) {
    /**
     Line with trailing whitespace removed before pattern checks and pipeline transforms.
     */
    const trimmed = rawLine.trimEnd();

    if (shouldStripLine(trimmed,))
      continue;

    /**
     Trimmed line after runs of identical characters are collapsed.
     */
    const collapsed = collapseRepeatedChars(trimmed,);
    /**
     Same line with absolute paths under the cwd rewritten as relative paths.
     */
    const relative = collapseCwdPaths(collapsed,);
    /**
     Same line with paths under the user's home rewritten as `~/...`.
     */
    const shortened = collapseHomePaths(relative,);
    /**
     Fully-processed line, possibly truncated when too long to display.
     */
    const processed = truncateLine(shortened,);

    if ((processed === prevLine) && (repeatCount > 0))
      repeatCount++;
    else {
      result.push(
        ...flushRepeated({
          line: prevLine,
          count: repeatCount,
        },),
      );
      prevLine = processed;
      repeatCount = 1;
    }
  }

  result.push(
    ...flushRepeated({
      line: prevLine,
      count: repeatCount,
    },),
  );

  return result;
}

//region Streaming the output

/**
 Byte a line ends with, and the byte the held part is cut after so that no line
 is filtered twice or split across the two parts.
 */
const NEWLINE_BYTE = 0x0A;

/**
 Sentinel for a read that ran to the end of the stream without failing, so that
 the failure stays a plain `Error` wherever one is carried.
 */
const READ_WHOLE: unique symbol = Symbol('bash-output-filter/stdin-read-whole',);

/**
 What streaming one command's output did, which the caller reports on stderr.
 */
type StreamedOutput = {
  /**
   Bytes that reached the filter.
   */
  readonly receivedBytes: number;

  /**
   Bytes written through unfiltered, past the cut and past the bound.
   */
  readonly forwardedBytes: number;

  /**
   Why the read stopped before the end of the stream; absent when it read whole.
   */
  readonly failure?: Error;
};

/**
 Largest offset at or below `limit` where the held bytes end between code
 points, found by decoding each candidate head and checking that it encodes back
 to the same bytes.
 
 At most {@link MAX_UTF8_BYTES_PER_CODE_POINT} candidates are tried, so bytes
 that are not UTF-8 at all cannot turn the search into a scan of the held part.
 
 @param bytes - held bytes, none of them written yet
 
 @param limit - furthest offset the cut may take
 
 @returns offset that does not split a code point where one can be found
 
 @example
 ```ts
 codePointBoundary({ bytes: Buffer.from('✳✳', 'utf8'), limit: 4 }); // 3
 ```
 */
function codePointBoundary(
  {
    bytes,
    limit,
  }: {
    readonly bytes: Buffer;
    readonly limit: number;
  },
): number {
  /**
   Furthest the cut steps back before the search gives up on a whole code point.
   */
  const floor = Math.max(
    limit - MAX_UTF8_BYTES_PER_CODE_POINT,
    0,
  );
  for (let cut = limit; cut > floor; cut -= 1) {
    /**
     Candidate head, decoded and encoded again to see whether the cut splits a code point.
     */
    const decoded = bytes.subarray(
      0,
      cut,
    )
      .toString('utf8',);
    if (Buffer.byteLength(decoded,) === cut)
      return cut;
  }
  return floor;
}

/**
 Offset in a held buffer where the filtered part ends.
 
 The cut lands after a newline when the buffer holds one, so that no line is
 filtered twice or split across the two parts; without a newline it steps back
 to the start of the last UTF-8 code point, so that neither part decodes with a
 replacement character.
 
 @param bytes - held bytes, none of them written yet
 
 @param boundBytes - how many of them the filter holds at most
 
 @returns byte offset of the cut, from zero to the buffer's length
 
 @example
 ```ts
 filteringCut({ bytes: Buffer.from('ab\ncd'), boundBytes: 6 }); // 3
 ```
 */
function filteringCut(
  {
    bytes,
    boundBytes,
  }: {
    readonly bytes: Buffer;
    readonly boundBytes: number;
  },
): number {
  /**
   Bytes the cut can fall in: the held part, never more than the bound.
   */
  const limit = Math.min(
    boundBytes,
    bytes.length,
  );
  if (limit === 0)
    return 0;
  /**
   Last newline inside `limit`, or -1 when that part holds no whole line.
   */
  const lastNewline = bytes.lastIndexOf(
    NEWLINE_BYTE,
    limit - 1,
  );
  if (lastNewline !== (-1))
    return lastNewline + 1;
  return codePointBoundary({
    bytes,
    limit,
  },);
}

/**
 Tool output filtered, or the bytes as they arrived when the pipeline throws.
 
 @param bytes - tool output to filter
 
 @returns filtered text, or the same bytes decoded unchanged
 
 @example
 ```ts
 filteredOrUnchanged({ bytes: Buffer.from('a\na\na\n') });
 ```
 */
function filteredOrUnchanged({ bytes, }: { readonly bytes: Buffer; },): string {
  try {
    return filterOutput(bytes.toString('utf8',),);
  }
  catch (error: unknown) {
    // The unfiltered bytes still reach stdout; the diagnostic says why they were
    // not filtered, so a permanently failing transform is visible.
    loggerForFilter.warn(`filtering failed, writing the input unchanged: ${String(error,)}`,);
    return bytes.toString('utf8',);
  }
}

/**
 Writes one chunk, waiting when the writer asks for that first.
 
 A command printing a gigabyte is forwarded chunk by chunk, so this wait is what
 keeps a slow reader from making the filter buffer the whole output again inside
 Node's stream.
 
 @param output - writer carrying the tool output
 
 @param chunk - bytes or text to write
 
 @example
 ```ts
 await writeThrough({ output: process.stdout, chunk: 'line\n' });
 ```
 */
async function writeThrough(
  {
    output,
    chunk,
  }: {
    readonly output: Writable;
    readonly chunk: string | Buffer;
  },
): Promise<void> {
  if (output.write(chunk,))
    return;
  await once(
    output,
    'drain',
  );
}

/**
 Writes the held part of a command's output: the bytes before the cut through
 the filter, and the bytes after it unchanged.
 
 @param held - chunks whose total is the bound
 
 @param output - writer carrying the tool output
 
 @param boundBytes - size of the held part, and so the furthest the cut can fall
 
 @returns bytes of the held part written unfiltered
 
 @example
 ```ts
 await writeHeldHead({ held: [Buffer.from('ab\ncd')], output, boundBytes: 6 }); // 2
 ```
 */
async function writeHeldHead(
  {
    held,
    output,
    boundBytes,
  }: {
    readonly held: readonly Buffer[];
    readonly output: Writable;
    readonly boundBytes: number;
  },
): Promise<number> {
  /**
   Held bytes joined once, so that the cut is taken over the whole part.
   */
  const bytes = Buffer.concat(held,);
  /**
   Offset where the filtered part ends and the forwarded part begins.
   */
  const cut = filteringCut({
    bytes,
    boundBytes,
  },);
  await writeThrough({
    output,
    chunk: filteredOrUnchanged({ bytes: bytes.subarray(
      0,
      cut,
    ), },),
  },);
  /**
   Held bytes past the cut, which the filter stops rewriting.
   */
  const tail = bytes.subarray(cut,);
  if (tail.length === 0)
    return 0;
  await writeThrough({
    output,
    chunk: tail,
  },);
  return tail.length;
}

/**
 Streams a command's output to a writer, filtering the part it holds and
 forwarding the rest as it arrives.
 
 The held part goes through {@link filterOutput}; past the bound every chunk is
 written through unchanged. Output that never reaches the bound is filtered
 whole, exactly as it was before the bound existed.
 
 @param input - stream carrying the command's output
 
 @param output - writer carrying what the model sees
 
 @param boundBytes - bytes held for filtering
 
 @returns bytes received, bytes forwarded unfiltered, and why a read stopped early
 
 @example
 ```ts
 await streamOutput({ input: process.stdin, output: process.stdout, boundBytes: 120_000 });
 ```
 */
async function streamOutput(
  {
    input,
    output,
    boundBytes,
  }: {
    readonly input: NodeJS.ReadableStream;
    readonly output: Writable;
    readonly boundBytes: number;
  },
): Promise<StreamedOutput> {
  /**
   Held chunks, whose total never passes the bound.
   */
  const held: Buffer[] = [];
  /**
   Bytes held so far, the running total checked against the bound.
   */
  let heldBytes = 0;
  /**
   Bytes that reached the filter, which the failure line reports.
   */
  let receivedBytes = 0;
  /**
   Bytes written through unfiltered, both past the cut and past the bound.
   */
  let forwardedBytes = 0;
  /**
   Whether the held part has been filtered and written out.
   */
  let headWritten = false;
  /**
   Why the read stopped before the end of the stream, or {@link READ_WHOLE}.
   */
  let outcome: Error | typeof READ_WHOLE = READ_WHOLE;

  try {
    for await (const chunk of input) {
      /**
       One arriving chunk as bytes, whatever the stream delivered.
       */
      const bytes = Buffer.isBuffer(chunk,)
        ? chunk
        : Buffer.from(chunk,);
      receivedBytes += bytes.length;
      if (headWritten) {
        forwardedBytes += bytes.length;
        await writeThrough({
          output,
          chunk: bytes,
        },);
        continue;
      }
      /**
       Bytes still free in the held part; crossing it starts the forwarding.
       */
      const room = boundBytes - heldBytes;
      if (bytes.length <= room) {
        held.push(bytes,);
        heldBytes += bytes.length;
        continue;
      }
      held.push(bytes.subarray(
        0,
        room,
      ),);
      heldBytes = boundBytes;
      headWritten = true;
      forwardedBytes += await writeHeldHead({
        held,
        output,
        boundBytes,
      },);
      held.length = 0;
      /**
       Rest of the chunk that crossed the bound, forwarded with the ones after it.
       */
      const pastBound = bytes.subarray(room,);
      forwardedBytes += pastBound.length;
      await writeThrough({
        output,
        chunk: pastBound,
      },);
    }
  }
  catch (error: unknown) {
    outcome = Error.isError(error,)
      ? error
      : new Error(String(error,),);
  }

  if (!headWritten) {
    await writeThrough({
      output,
      chunk: filteredOrUnchanged({ bytes: Buffer.concat(held,), },),
    },);
  }
  /**
   What the caller reports: the bytes that arrived, the bytes forwarded
   unfiltered, and a read failure when there was one.
   */
  const streamed: StreamedOutput = {
    receivedBytes,
    forwardedBytes,
    ...(outcome === READ_WHOLE ? {} : { failure: outcome, }),
  };
  return streamed;
}

/**
 Streams a command's output to a writer and reports on stderr what it did: the
 bytes a failed read still forwarded, and the bytes the bound left unfiltered.
 
 @param input - stream carrying the command's output
 
 @param output - writer carrying what the model sees
 
 @param diagnostics - writer for the lines describing what happened, never stdout
 
 @param boundBytes - bytes held for filtering
 
 @example
 ```ts
 await filterOutputTo({
   input: process.stdin,
   output: process.stdout,
   diagnostics: process.stderr,
   boundBytes: 120_000,
 });
 ```
 */
async function filterOutputTo(
  {
    input,
    output,
    diagnostics,
    boundBytes,
  }: {
    readonly input: NodeJS.ReadableStream;
    readonly output: Writable;
    readonly diagnostics: Writable;
    readonly boundBytes: number;
  },
): Promise<void> {
  /**
   What the streaming pass did, reported below.
   */
  const streamed = await streamOutput({
    input,
    output,
    boundBytes,
  },);

  /**
   Read failure the diagnostic reports, absent when the stream was read whole.
   */
  const { failure, } = streamed;
  if (failure !== undefined) {
    // stderr is safe here: stdout carries the tool output this filter exists to keep.
    diagnostics.write(`bash-output-filter: stdin read failed after ${String(streamed.receivedBytes,)} bytes, forwarding them unfiltered: ${failure.message}\n`,);
  }
  if (streamed.forwardedBytes > 0) {
    diagnostics.write(`bash-output-filter: output passed the filter's ${String(boundBytes,)}-byte bound, forwarding ${String(streamed.forwardedBytes,)} bytes after it unfiltered\n`,);
  }
}

//endregion

/**
 Entry-point for the filter script. Streams stdin through
 {@link filterOutputTo}, holding at most {@link heldOutputBoundBytes}'s number of
 bytes for filtering and forwarding the rest unfiltered.
 
 @example
 ```ts
 await runFilter();
 ```
 */
async function runFilter(): Promise<void> {
  await filterOutputTo({
    input: process.stdin,
    output: process.stdout,
    diagnostics: process.stderr,
    boundBytes: heldOutputBoundBytes(process.env,),
  },);
}

export {
  filterOutput,
  filterOutputTo,
  heldOutputBoundBytes,
  runFilter,
};
