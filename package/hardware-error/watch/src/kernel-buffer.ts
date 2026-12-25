// The kernel's ring buffer, read with the command the unit names for it: once at a start, and again at
// every counter pass so a line the journal never stored is recorded without waiting for a restart.
//
// Each line keeps the kernel's own stamp, so the journal's record of the same line and the buffer's copy
// are one finding, and two lines of one text at two stamps stay two findings. The counter pass bounds the
// command with a deadline, so a buffer command that never returns cannot hold a pass past the next one.

import { readBufferLine, } from './buffer-lines.ts';
import {
  classifyRecord,
  keptLine,
} from './classify.ts';
import { bootInstantIso, } from './clock.ts';
import {
  commandFailureReason,
  runCommand,
} from './commands.ts';
import { KERNEL_BUFFER_COMMAND_DEADLINE_MS, } from './constants.ts';
import type {
  Finding,
  KernelBufferSnapshot,
  OptionalRead,
} from './types.ts';

/**
 Places one line the buffer command printed: the text the classifier reads, the time the line is dated with,
 and the kernel's own stamp when the line carries one.
 
 @param line - one line as the command printed it
 
 @param fallbackAt - the time to date a line that carries no stamp with
 
 @param bootTimeSeconds - the boot's start, which turns a stamp into a wall-clock time
 
 @returns the text, the time, and the stamp when there is one

 @example
 ```ts
 placeBufferLine({ line: '[ 2550.381148] clocksource: x', fallbackAt: at, bootTimeSeconds, },);
 ```
 */
function placeBufferLine({
  line,
  fallbackAt,
  bootTimeSeconds,
}: Readonly<{
  line: string;
  fallbackAt: string;
  bootTimeSeconds: number;
}>): Readonly<{
  text: string;
  at: string;
  kernelStampUsec?: number;
}> {
  /**
   The line's stamp and the text after it, or the absence when the command printed it without one.
   */
  const read = readBufferLine(line,);
  if (!read.found) {
    return {
      text: line,
      at: fallbackAt,
    };
  }
  /**
   The stamp's microseconds, which the line is dated by.
   */
  const { sinceBootUsec, } = read.value;
  /**
   The text the kernel stamped, which the classifier reads.
   */
  const { text, } = read.value;
  /**
   The wall-clock time that stamp names, or an empty string when the boot time is unknown.
   */
  const stamped = bootInstantIso({
    bootTimeSeconds,
    sinceBootUsec,
  },);
  return {
    text,
    at: stamped === '' ? fallbackAt : stamped,
    kernelStampUsec: sinceBootUsec,
  };
}

/**
 Reads the command the unit named for the kernel's ring buffer, and hands the text after each line's own stamp
 to the same classifier the journal reader uses, because a ring-buffer line is the kernel's own text.
 
 Each line keeps the kernel's stamp it was printed with, so the line is dated by the kernel's own clock rather
 than by the moment this read ran the command, and so the journal's record of the same line is recognised as
 the same line.
 
 @param words - the command and its arguments
 
 @param at - ISO 8601 time of the read, which a line with no stamp of its own is dated with
 
 @param bootTimeSeconds - the boot's start, which turns a line's stamp into a wall-clock time
 
 @param signal - aborts the command when the watch ends
 
 @param deadlineMs - how long the command may run; absent means the shipped bound
 
 @returns the findings the buffer held, or why the command did not answer

 @example
 ```ts
 await readKernelBuffer({ words: ['dmesg'], at, bootTimeSeconds, },);
 ```
 */
export async function readKernelBuffer({
  words,
  at,
  bootTimeSeconds,
  signal,
  deadlineMs,
}: Readonly<{
  words: readonly string[];
  at: string;
  bootTimeSeconds: number;
  signal?: AbortSignal;
  deadlineMs?: number;
}>): Promise<OptionalRead> {
  /**
   What the command printed.
   */
  const output = await runCommand({
    words,
    signal: signal ?? new AbortController().signal,
    deadlineMs: deadlineMs ?? KERNEL_BUFFER_COMMAND_DEADLINE_MS,
  },);
  if (!output.ok) {
    return {
      answered: false,
      why: commandFailureReason(output,),
    };
  }
  /**
   The findings the buffer's lines held.
   */
  const findings: Finding[] = [];
  for (const line of output.text
    .split('\n',)) {
    /**
     The line's text, the time it is dated with, and the kernel's stamp when it carries one.
     */
    const placed = placeBufferLine({
      line,
      fallbackAt: at,
      bootTimeSeconds,
    },);
    /**
     What the classifier made of one buffer line, which the kernel wrote.
     */
    const classification = classifyRecord({
      message: placed.text,
      transport: 'kernel',
      at: placed.at,
    },);
    if ((!classification.found) || (classification.value
      .verdict
      === 'lookalike')) continue;
    findings.push({
      ...classification.value,
      at: placed.at,
      message: keptLine(placed.text,),
      source: 'kernel-buffer',
      ...(placed.kernelStampUsec === undefined ? {} : { kernelStampUsec: placed.kernelStampUsec, }),
    },);
  }
  return {
    answered: true,
    findings,
  };
}

/**
 What one counter pass's read of the kernel's ring buffer gave.
 */
export type KernelBufferPassResult = Readonly<{
  /**
   The snapshot the next pass compares with: the latest successful read's time, or why the latest attempt
   could not read the buffer.
   */
  readonly snapshot: KernelBufferSnapshot;
  /**
   The findings the buffer's lines held.
   */
  readonly findings: readonly Finding[];
  /**
   One notice when the command could not be read and has not already been said with this reason.
   */
  readonly notice?: string;
}>;

/**
 Reads the kernel's ring buffer at one counter pass, when the unit named a command for it.
 
 The whole buffer is read and every finding goes through the recorder's stamp-and-text key, so a line the
 journal or an earlier pass already recorded stays one entry, a line the kernel really wrote twice with two
 stamps stays two entries, and a restart inside one boot reads the old lines without recording them again.
 
 @param words - the command the unit named, or the absence when it named none
 
 @param previous - the snapshot the last pass left
 
 @param at - ISO 8601 time of this pass, which a line with no stamp of its own is dated with
 
 @param bootTimeSeconds - the boot's start, which turns a line's stamp into a wall-clock time
 
 @param signal - aborts the command when the watch ends
 
 @param deadlineMs - how long the command may run before the pass ends it
 
 @returns the snapshot to keep, the findings, and any first notice of an unreadable buffer

 @example
 ```ts
 await kernelBufferPass({ words: ['dmesg'], previous: {}, at, bootTimeSeconds, signal, deadlineMs: 10_000, },);
 ```
 */
export async function kernelBufferPass({
  words,
  previous,
  at,
  bootTimeSeconds,
  signal,
  deadlineMs,
}: Readonly<{
  words?: readonly string[];
  previous?: KernelBufferSnapshot;
  at: string;
  bootTimeSeconds: number;
  signal: AbortSignal;
  deadlineMs: number;
}>): Promise<KernelBufferPassResult> {
  if (words === undefined) {
    return {
      snapshot: previous ?? {},
      findings: [],
    };
  }
  /**
   What this pass's buffer read gave.
   */
  const read = await readKernelBuffer({
    words,
    at,
    bootTimeSeconds,
    signal,
    deadlineMs,
  },);
  if (!read.answered) {
    // A command the watch's own stop ended says nothing about the buffer: what the last pass knew stands.
    if (signal.aborted) {
      return {
        snapshot: previous ?? {},
        findings: [],
      };
    }
    return {
      snapshot: {
        ...(previous?.lastReadAt === undefined ? {} : { lastReadAt: previous.lastReadAt, }),
        unreadable: read.why,
      },
      findings: [],
      ...(previous?.unreadable === read.why
        ? {}
        : { notice: `SOURCES-FAILED kernel-buffer: ${read.why}; the kernel buffer was not read at this pass`, }),
    };
  }
  return {
    snapshot: { lastReadAt: at, },
    findings: read.findings,
  };
}
