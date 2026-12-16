// What a start does before it watches: read the boot clocks, every counter, the previous boot's tail and
// each source, write the state and log the lines that say what this run can and cannot see.
//
// The optional commands a unit may name are taken here too, and only here. A command the unit did not name
// is not run, and the start's log says so by naming the source as not given, so "nothing was seen" never
// hides a detector nobody handed the watcher.

import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import { startLines, } from './announce.ts';
import {
  readBootClock,
  bootStartIso,
} from './clock.ts';
import { commandPath, } from './commands.ts';
import {
  MAX_LINES_PER_READ,
  MILLISECONDS_PER_HOUR,
  PREVIOUS_BOOT_TAIL_UNJUDGED_KIND,
  SHUTDOWN_TAIL_LINES,
  START_LOOKBACK_HOURS,
} from './constants.ts';
import { readCounters, } from './counters.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import {
  sinceFlags,
  type JournalReader,
} from './journal-reader.ts';
import {
  counterPass,
  handleJournalRecord,
  type PassContext,
} from './pass.ts';
import {
  endedCleanly,
  judgeReset,
  type Heartbeat,
} from './reset.ts';
import type { TreeReader, } from './read-tree.ts';
import {
  ensureParentFolder,
  readJson,
  writeJsonAtomic,
} from './state-files.ts';
import {
  machineCheckCpuCount,
  readBootTail,
  readOptionalCommands,
  recordOptionalReads,
} from './start-reads.ts';
import { surveySources, } from './sources/index.ts';
import {
  keptLine,
} from './classify.ts';
import type {
  CounterSnapshot,
  Finding,
  JournalRecord,
  OptionalRead,
  Paths,
  WatchState,
} from './types.ts';

/**
 Reads the previous boot's tail, once more when the first read holds no shutdown marker.

 A journal may return a short tail of a boot that ended in order, and return its shutdown lines only on a
 later read (issue 6967). Reading once more before judging turns that case into a clean ending; a tail that
 still holds no marker is answered as an ending this start could not judge, never as a reset.

 @param journal - the journal reader

 @returns the previous boot's last records, or an empty list when the journal does not reach that far

 @example
 ```ts
 await readPreviousBootTail({ journal, },);
 ```
 */
async function readPreviousBootTail({
  journal,
}: Readonly<{
  journal: JournalReader;
}>): Promise<readonly JournalRecord[]> {
  /**
   The tail the first read returned.
   */
  const first = await readBootTail({
    journal,
    boot: -1,
    lines: SHUTDOWN_TAIL_LINES,
  },);
  if (endedCleanly(first,)) return first;
  /**
   The tail the second read returned, when it returned any record at all.
   */
  const later = await readBootTail({
    journal,
    boot: -1,
    lines: SHUTDOWN_TAIL_LINES,
  },);
  return later.length > 0 ? later : first;
}

/**
 Says why the start's read of the kernel buffer did not answer, when it did not.
 
 @param read - what the start's optional read of the kernel buffer gave
 
 @returns the reason when the command did not answer, and the absence otherwise

 @example
 ```ts
 kernelBufferFailureOf(optional['kernel-buffer'],);
 ```
 */
function kernelBufferFailureOf(read: Found<OptionalRead>,): Found<string> {
  if (!read.found) return NOT_FOUND;
  if (read.value
    .answered) return NOT_FOUND;
  return found(read.value
    .why,);
}

/**
 Starts the watcher and returns the state the run carries.
 
 @param context - where findings are recorded
 
 @param tree - the host being read
 
 @param paths - every location
 
 @param journal - the journal reader
 
 @param l - the logger
 
 @param signal - the signal that ends this run
 
 @returns the state this run writes, and the counters the first poll compares with

 @example
 ```ts
 await startRun({ context, tree, paths, journal, l, signal, },);
 ```
 */
export async function startRun({
  context,
  tree,
  paths,
  journal,
  l,
  signal,
}: Readonly<{
  context: PassContext;
  tree: TreeReader;
  paths: Paths;
  journal: JournalReader;
  l: Logger;
  signal: AbortSignal;
}>): Promise<Readonly<{
  state: WatchState;
  previous: CounterSnapshot;
}>> {
  /**
   This boot's clock.
   */
  const clock = await readBootClock({
    tree,
    files: {
      bootId: paths.bootId,
      stat: paths.stat,
      uptime: paths.uptime,
    },
  },);
  /**
   Every counter at start.
   */
  const counters = await readCounters({
    tree,
    paths,
  },);
  /**
   The heartbeat the last run left, when there is one.
   */
  const heartbeat = await readJson<Heartbeat>({
    path: paths.heartbeat,
    onUnreadable: function reportUnreadable(error,) {
      l.warn(`HEARTBEAT-UNREADABLE ${String(error,)}: the reset verdict below rests on the journal alone`,);
    },
  },);
  /**
   The previous boot's last records, read once more when the first read holds no shutdown marker.
   */
  const bootTail = await readPreviousBootTail({
    journal,
  },);
  /**
   What this start can say about the boot before it.
   */
  const reset = judgeReset({
    ...(heartbeat.found ? { heartbeat: heartbeat.value, } : {}),
    boot: clock,
    bootTail,
  },);
  /**
   The machine-check CPUs, or the absence when this kernel publishes no tree.
   */
  const cpus = await machineCheckCpuCount({
    tree,
    root: paths.machineCheckRoot,
  },);
  /**
   The moment this start took the optional commands' output, which a line with no stamp of its own is dated
   by.
   */
  const optionalAt = new Date().toISOString();
  /**
   What each optional command the unit named gave, read before the start line is written so the line can say
   whether the source answered, failed, or was never given.
   */
  const optional = await readOptionalCommands({
    paths,
    at: optionalAt,
    bootTimeSeconds: clock.bootTimeSeconds,
  },);
  /**
   Every source, as this start found it.
   */
  const reports = await surveySources({
    tree,
    paths,
    commandPath: commandPathOf,
    machineCheckCpus: cpus,
    bootTailLines: found(bootTail.length,),
    optional,
  },);
  /**
   The moment this start's journal lookback begins at.
   */
  const journalFrom = new Date(Date.now() - (START_LOOKBACK_HOURS * MILLISECONDS_PER_HOUR),).toISOString();
  // The lookback reads findings before the state is written, so the folder they are appended to has to
  // exist first: on a machine where the watcher has never run, nothing else creates it.
  await ensureParentFolder(paths.matchesLog,);
  for (const line of startLines({
    clock,
    counters,
    reports,
    reset,
    journalFrom,
  },)) {
    if (line.level === 'warn') l.warn(line.text,);
    else l.info(line.text,);
  }
  // The follower reads from the moment it starts, so everything the journal already holds for this window
  // is read here instead: a machine check that happened before the watcher started is exactly the kind of
  // finding this exists for, and the start line above says how far back the window reaches.
  try {
    await journal({
      flags: sinceFlags({
        since: journalFrom,
        lines: MAX_LINES_PER_READ,
      },),
      onRecord: function handle(record,) {
        void handleLookbackRecord({
          record,
          context,
          l,
        },);
      },
      signal,
    },);
  } catch (error) {
    l.warn(`JOURNAL-START-READ-FAILED ${String(error,)}: findings written before this start are not recorded from the journal; the counters and the live follower still run`,);
  }
  /**
   The state the previous run left, when there is one.
   */
  const saved = await readJson<WatchState>({
    path: paths.stateFile,
    onUnreadable: function reportUnreadable(error,) {
      l.warn(`STATE-UNREADABLE ${String(error,)}: this start keeps no baseline from an earlier pass`,);
    },
  },);
  /**
   The state that belongs to this boot, when the file describes this boot.
   */
  const sameBoot = saved.found && (saved.value
    .bootId
    === clock.bootId) ? saved.value : undefined;
  /**
   The moment the watcher started, which the state carries.
   */
  const startedAt = new Date().toISOString();
  /**
   The state this run writes.
   */
  const state: WatchState = {
    bootId: clock.bootId,
    bootTimeSeconds: clock.bootTimeSeconds,
    startedAt,
    bootCounters: sameBoot === undefined ? counters : sameBoot.bootCounters,
    lookalikes: context.lookalikes,
    sources: reports,
    resetVerdict: reset.verdict,
    resetDetail: reset.detail,
  };
  await writeJsonAtomic({
    path: paths.heartbeat,
    value: {
      bootId: clock.bootId,
      at: startedAt,
      uptimeSeconds: clock.uptimeSeconds,
    } satisfies Heartbeat,
  },);
  // The optional commands have already run, so that the start line could say what each gave; their findings
  // are recorded here, after the start's own lines, in the order the sources were read.
  await recordOptionalReads({
    context,
    reads: optional,
  },);
  if (reset.verdict === 'previous-boot-undetermined') {
    /**
     The symptom of an ending this start could not judge: recorded and counted, never attested as a reset,
     because a shortened journal tail is not evidence that the machine went down without a clean shutdown.
     */
    const finding: Finding = {
      verdict: 'observed',
      kind: PREVIOUS_BOOT_TAIL_UNJUDGED_KIND,
      at: bootStartIso(clock.bootTimeSeconds,),
      message: reset.lastWords === '' ? '(the previous boot left no last line)' : reset.lastWords,
      reason: reset.detail,
      source: 'reset',
    };
    /**
     Whether the reset is news to this run, which it is until a restart has recorded it.
     */
    const news = await context.record(finding,);
    if (news) context.say(finding,);
  }
  /**
   The counters the first poll compares with: the last pass's reading in this boot, or the start's.
   */
  const basePrevious = (sameBoot === undefined) || (sameBoot.lastCounters === undefined)
    ? counters
    : sameBoot.lastCounters;
  /**
   Why the start's buffer command did not answer, when it did not.
   */
  const kernelBufferFailure = kernelBufferFailureOf(optional['kernel-buffer'],);
  /**
   The last successful buffer read's time the earlier state carried, when it had one.
   */
  const previousLastReadAt = basePrevious.kernelBuffer
    ?.lastReadAt;
  /**
   The counters the first poll compares with, carrying the start's buffer failure so the first pass does not
   say the same failure a second time in the same start.
   */
  const previous = !kernelBufferFailure.found
    ? basePrevious
    : {
      ...basePrevious,
      kernelBuffer: {
        ...(previousLastReadAt === undefined ? {} : { lastReadAt: previousLastReadAt, }),
        unreadable: kernelBufferFailure.value,
      },
    };
  /**
   The first counter pass, so a rise between the start and the first minute is not lost.
   */
  const latest = await counterPass({
    context,
    previous,
    at: new Date().toISOString(),
    signal,
  },);
  return {
    state: {
      ...state,
      lastCounters: latest,
    },
    previous: latest,
  };
}

/**
 Hands one record from the start's lookback to the classifier, and logs what fails.
 
 @param record - one journal entry
 
 @param context - where findings are recorded
 
 @param l - the logger
 
 @example
 ```ts
 void handleLookbackRecord({ record, context, l, },);
 ```
 */
async function handleLookbackRecord({
  record,
  context,
  l,
}: Readonly<{
  record: JournalRecord;
  context: PassContext;
  l: Logger;
}>): Promise<void> {
  try {
    await handleJournalRecord({
      record,
      context,
      lookback: true,
    },);
  } catch (error) {
    // The recorder answers a refused append itself; a failure here is the classifier's, and it must not end
    // the start's lookback either.
    l.error(`LINE-UNREADABLE ${String(error,)}: this line was not read: ${keptLine(record.message,)}`,);
  }
}

/**
 The account's command lookup, as the survey takes it.
 
 @param name - the command's file name
 
 @returns where the command is, or the absence when the account has none

 @example
 ```ts
 await commandPathOf('journalctl',);
 ```
 */
async function commandPathOf(name: string,): Promise<Found<string>> {
  return await commandPath({ name, },);
}
