// The reads a start makes before it watches: the previous boot's tail, the machine-check CPU count, and
// the output of each optional command a unit may name for a source the account cannot read.
//
// Each one answers with what it read, never with a decision: `src/start-run.ts` says what a start does with
// the answers, and `src/classify.ts` says what any line means.

import {
  commandPath,
  runCommand,
  type CommandResult,
} from './commands.ts';
import {
  classifyRecord,
  keptLine,
} from './classify.ts';
import { readBufferLine, } from './buffer-lines.ts';
import { bootInstantIso, } from './clock.ts';
import { MAX_SHOWN_LINE_CHARS, } from './constants.ts';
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
  OptionalRead,
  OptionalReads,
  OptionalSourceId,
  Paths,
} from './types.ts';

/**
 The order the optional sources are read, reported and recorded in: the kernel's own buffer first, because a
 start's first seconds are what the journal misses.
 */
export const OPTIONAL_SOURCE_ORDER: readonly OptionalSourceId[] = [
  'kernel-buffer',
  'drive-error-log',
  'zfs-pool-errors',
];

/**
 Says why one command did not answer, with the first line of what it printed.
 
 @param output - the command's result, which says it did not answer
 
 @returns the reason, with the command's own words when it printed any

 @example
 ```ts
 whyNoAnswer({ ok: false, why: 'it exited 1', text: 'read kernel buffer failed: Operation not permitted\n' },);
 ```
 */
function whyNoAnswer(output: Extract<CommandResult, { ok: false }>,): string {
  /**
   What the command printed.
   */
  const raw = output.text;
  /**
   That output, without the blank line commands end with.
   */
  const text = raw.trim();
  /**
   That output, one line at a time.
   */
  const printed = text.split('\n',);
  /**
   The first line it printed, which is the line that says what went wrong.
   */
  const [first] = printed;
  /**
   That line, cut to what a log line holds.
   */
  const said = (first ?? '').slice(
    0,
    MAX_SHOWN_LINE_CHARS,
  );
  return said === '' ? output.why : `${output.why}: ${said}`;
}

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
 
 @param words - the command and its arguments
 
 @param at - ISO 8601 time of the read, which a line with no stamp of its own is dated with
 
 @param bootTimeSeconds - the boot's start, which turns a line's stamp into a wall-clock time
 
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
}: Readonly<{
  words: readonly string[];
  at: string;
  bootTimeSeconds: number;
}>): Promise<OptionalRead> {
  /**
   What the command printed.
   */
  const output = await runCommand({
    words,
    signal: new AbortController().signal,
  },);
  if (!output.ok) {
    return {
      answered: false,
      why: whyNoAnswer(output,),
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
 Reads one optional command whose output the watcher does not decode, so a person can read what it printed.
 
 @param words - the command and its arguments
 
 @param at - ISO 8601 time of the read
 
 @returns the command's output as one finding, or why the command did not answer

 @example
 ```ts
 await readCommandOutput({ words: ['smartctl', '--xall', '/dev/nvme0'], at, },);
 ```
 */
export async function readCommandOutput({
  words,
  at,
}: Readonly<{
  words: readonly string[];
  at: string;
}>): Promise<OptionalRead> {
  /**
   What the command printed.
   */
  const output = await runCommand({
    words,
    signal: new AbortController().signal,
  },);
  if (!output.ok) {
    return {
      answered: false,
      why: whyNoAnswer(output,),
    };
  }
  if (output.text
    .trim()
    === '') {
    return {
      answered: true,
      findings: [],
    };
  }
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
  return {
    answered: true,
    findings: [finding,],
  };
}

/**
 Runs every optional command the unit named, in one fixed order, and answers what each gave.
 
 A command the unit did not name is not run and gets no entry, which is what makes its source "not given"
 rather than "failed" or "read".
 
 @param paths - every location, holding the commands the unit named
 
 @param at - ISO 8601 time of the reads
 
 @param bootTimeSeconds - the boot's start, which turns a buffer line's stamp into a wall-clock time
 
 @returns one entry per command that was named

 @example
 ```ts
 await readOptionalCommands({ paths, at, bootTimeSeconds, },);
 ```
 */
export async function readOptionalCommands({
  paths,
  at,
  bootTimeSeconds,
}: Readonly<{
  paths: Paths;
  at: string;
  bootTimeSeconds: number;
}>): Promise<OptionalReads> {
  /**
   What each named command gave: a source whose command the unit did not name keeps the absence.
   */
  const reads: Record<OptionalSourceId, Found<OptionalRead>> = {
    'kernel-buffer': NOT_FOUND,
    'drive-error-log': NOT_FOUND,
    'zfs-pool-errors': NOT_FOUND,
  };
  for (const id of OPTIONAL_SOURCE_ORDER) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one command at a time, so two commands cannot interleave their reads of one device. */
    await readOneOptional({
      id,
      paths,
      at,
      bootTimeSeconds,
      into: reads,
    },);
  }
  return reads;
}

/**
 Runs one optional source's command, when the unit named it, and keeps what it gave.
 
 @param id - the source the command feeds
 
 @param paths - every location, holding the commands the unit named
 
 @param at - ISO 8601 time of the read
 
 @param bootTimeSeconds - the boot's start
 
 @param into - the record the answers are kept in
 
 @example
 ```ts
 await readOneOptional({ id: 'kernel-buffer', paths, at, bootTimeSeconds, into: reads, },);
 ```
 */
async function readOneOptional({
  id,
  paths,
  at,
  bootTimeSeconds,
  into,
}: Readonly<{
  id: OptionalSourceId;
  paths: Paths;
  at: string;
  bootTimeSeconds: number;
  into: Record<OptionalSourceId, Found<OptionalRead>>;
}>): Promise<void> {
  /**
   The command the unit named for this source, when it named one.
   */
  const words = wordsFor({
    id,
    paths,
  },);
  if (!words.found) return;
  /**
   What the command gave: the buffer's lines are classified, and another command's output is kept verbatim.
   */
  const read = id === 'kernel-buffer'
    ? await readKernelBuffer({
      words: words.value,
      at,
      bootTimeSeconds,
    },)
    : await readCommandOutput({
      words: words.value,
      at,
    },);
  into[id] = found(read,);
}

/**
 The command the unit named for one optional source.
 
 @param id - the source
 
 @param paths - every location, holding the commands the unit named
 
 @returns the command's words, or the absence when the unit named none

 @example
 ```ts
 wordsFor({ id: 'kernel-buffer', paths, },);
 ```
 */
function wordsFor({
  id,
  paths,
}: Readonly<{
  id: OptionalSourceId;
  paths: Paths;
}>): Found<readonly string[]> {
  /**
   The commands the unit named, which is where each source's own is read from.
   */
  const named = paths.optional;
  /**
   The words of this source's command.
   */
  const words = id === 'kernel-buffer'
    ? named.kernelBuffer
    : id === 'drive-error-log'
      ? named.driveErrorLog
      : named.poolErrorCounters;
  return words === undefined ? NOT_FOUND : found(words,);
}

/**
 Says and records every finding an optional command's output held, in the order the sources were read.
 
 @param context - where findings are recorded
 
 @param reads - what each named command gave
 
 @example
 ```ts
 await recordOptionalReads({ context, reads, },);
 ```
 */
export async function recordOptionalReads({
  context,
  reads,
}: Readonly<{
  context: PassContext;
  reads: OptionalReads;
}>): Promise<void> {
  for (const id of OPTIONAL_SOURCE_ORDER) {
    /**
     What this source's command gave, when the unit named one.
     */
    const source = reads[id];
    if (!source.found) continue;
    /**
     What the command printed, or why it did not answer.
     */
    const read = source.value;
    if (!read.answered) continue;
    for (const finding of read.findings) {
      /* oxlint-disable eslint/no-await-in-loop -- one append per finding keeps the log in the order the sources printed them. */
      /**
       Whether this finding is news, which the journal's copy of one the buffer already held is not.
       */
      const news = await context.record(finding,);
      /* oxlint-enable eslint/no-await-in-loop */
      if (news) context.say(finding,);
    }
  }
}
