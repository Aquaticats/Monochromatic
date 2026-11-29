// The reads a start makes before it watches: the previous boot's tail, the machine-check CPU count, and
// the output of each optional command a unit may name for a source the account cannot read.
//
// Each one answers with what it read, never with a decision: `src/start-run.ts` says what a start does with
// the answers, and `src/classify.ts` says what any line means.

import {
  commandPath,
  runCommand,
} from './commands.ts';
import {
  classifyRecord,
  keptLine,
} from './classify.ts';
import { readBufferLine, } from './buffer-lines.ts';
import { bootInstantIso, } from './clock.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import {
  bootTailFlags,
  type JournalReader,
} from './journal-reader.ts';
import type { PassContext, } from './pass.ts';
import type { TreeReader, } from './read-tree.ts';
import { machineCheckFolders, } from './sources/index.ts';
import type {
  Finding,
  JournalRecord,
  Paths,
} from './types.ts';

/**
 Reads the tail of one boot's journal.
 
 @param journal - the journal reader
 
 @param boot - the boot's index in the journal, `-1` for the one before this
 
 @param lines - most records the tail read takes
 
 @returns the tail, oldest first; an empty list when that boot is no longer in the journal

 @example
 ```ts
 await readBootTail({ journal, boot: -1, lines: 40, },);
 ```
 */
export async function readBootTail({
  journal,
  boot,
  lines,
}: Readonly<{
  journal: JournalReader;
  boot: number;
  lines: number;
}>): Promise<readonly JournalRecord[]> {
  /**
   The tail records, as the reader hands them back.
   */
  const records: JournalRecord[] = [];
  try {
    await journal({
      flags: bootTailFlags({
        boot,
        lines,
      },),
      onRecord: function keep(record,) {
        records.push(record,);
      },
      signal: new AbortController().signal,
    },);
  } catch (error) {
    // A boot the journal no longer holds is answered by an empty tail, which the reset verdict reports as
    // "the journal does not reach that far" rather than as a clean shutdown.
    if (Error.isError(error,)) return [];
    throw error;
  }
  return records;
}

/**
 Finds the machine-check tree's CPU count, distinguishing "no tree" from "no CPUs".
 
 @param tree - the host being read
 
 @param root - the tree's root
 
 @returns the CPU count, or the absence when this kernel has no tree

 @example
 ```ts
 await machineCheckCpuCount({ tree, root, },); // { found: true, value: 32 }
 ```
 */
export async function machineCheckCpuCount({
  tree,
  root,
}: Readonly<{
  tree: TreeReader;
  root: string;
}>): Promise<Found<number>> {
  if (!(await tree.exists(root,))) return NOT_FOUND;
  /**
   The tree's CPU folders.
   */
  const cpus = machineCheckFolders(await tree.list(root,),);
  return cpus.length === 0 ? NOT_FOUND : found(cpus.length,);
}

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
 than by the moment this start ran the command, and so the journal's record of the same line is recognised as
 the same line.
 
 @param context - where findings are recorded
 
 @param words - the command and its arguments
 
 @param at - ISO 8601 time of the read, which a line with no stamp of its own is dated with
 
 @param bootTimeSeconds - the boot's start, which turns a line's stamp into a wall-clock time
 
 @returns the findings the buffer held

 @example
 ```ts
 await readKernelBuffer({ context, words: ['dmesg'], at, bootTimeSeconds, },);
 ```
 */
export async function readKernelBuffer({
  context,
  words,
  at,
  bootTimeSeconds,
}: Readonly<{
  context: PassContext;
  words: readonly string[];
  at: string;
  bootTimeSeconds: number;
}>): Promise<readonly Finding[]> {
  /**
   What the command printed.
   */
  const output = await runCommand({
    words,
    signal: new AbortController().signal,
  },);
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
  for (const finding of findings) {
    context.say(finding,);
    /* oxlint-disable-next-line eslint/no-await-in-loop -- findings are appended one line at a time so the log keeps the order the buffer printed them in. */
    await context.record(finding,);
  }
  return findings;
}

/**
 Reads one optional command whose output the watcher does not decode, and records what it printed.
 
 @param context - where findings are recorded
 
 @param words - the command and its arguments
 
 @param at - ISO 8601 time of the read
 
 @returns the finding, when the command printed anything

 @example
 ```ts
 await recordCommandOutput({ context, words: ['smartctl', '--xall', '/dev/nvme0'], at, },);
 ```
 */
export async function recordCommandOutput({
  context,
  words,
  at,
}: Readonly<{
  context: PassContext;
  words: readonly string[];
  at: string;
}>): Promise<Found<Finding>> {
  /**
   What the command printed.
   */
  const output = await runCommand({
    words,
    signal: new AbortController().signal,
  },);
  if (output.text
    .trim()
    === '') return NOT_FOUND;
  /**
   The finding that carries the command's own words.
   */
  const finding: Finding = {
    verdict: 'observed',
    kind: 'optional-command-output',
    at,
    message: keptLine(output.text,),
    reason: `The unit named this command for a source the watcher cannot read itself: ${words.join(' ',)}. Its output is recorded verbatim, and a person reads it.`,
    source: 'optional-command',
  };
  context.say(finding,);
  await context.record(finding,);
  return found(finding,);
}
