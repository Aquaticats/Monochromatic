// The watcher: say what it can see, say what it cannot, then watch until told to stop.
//
// Two readers run beside each other. The journal follower sees what the kernel, the firmware and
// systemd-coredump write, one record at a time; the counter pass sees what the kernel counts, once a
// minute, whether or not the journal kept the line. A counter does not depend on what a log kept, which is
// why the two are not one reader: this boot's journal begins about twenty seconds after userspace and the
// journal is capped at 50 MB, so the lines before that, and the lines an old cap dropped, are only in the
// counters and in the previous boot's journal.

import { once, } from 'node:events';
import {
  setInterval,
  setTimeout as delay,
} from 'node:timers/promises';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  COUNTER_INTERVAL_MS,
  FOLLOWER_RESTART_MS,
  HEARTBEAT_INTERVAL_MS,
  MILLISECONDS_PER_SECOND,
  REMEMBERED_FINDINGS,
} from './constants.ts';
import { keptLine, } from './classify.ts';
import {
  followFlags,
  readJournal,
  type JournalReader,
} from './journal-reader.ts';
import {
  notificationFor,
  sendNotification,
  type Notification,
} from './notify.ts';
import {
  counterPass,
  findingKey,
  handleJournalRecord,
  type PassContext,
} from './pass.ts';
import { resolvePaths, } from './paths.ts';
import type { Heartbeat, } from './reset.ts';
import {
  liveTree,
  type TreeReader,
} from './read-tree.ts';
import { startRun, } from './start-run.ts';
import {
  appendJsonLine,
  readJsonLines,
  writeJsonAtomic,
} from './state-files.ts';
import type {
  Finding,
  JournalRecord,
  Paths,
  WatchState,
} from './types.ts';
import type { Found, } from './found.ts';

/**
 Everything one run of the watcher may have stood in for, so a test runs the same code path as the unit.
 */
export type WatchOptions = {
  /**
   The environment to read the paths and overrides from.
   */
  readonly env: Readonly<NodeJS.ProcessEnv>;
  /**
   The host to read; defaults to this machine.
   */
  readonly tree?: TreeReader;
  /**
   The logger; defaults to one tagged with the watcher's own name.
   */
  readonly l?: Logger;
  /**
   Ends the watch; without one, the watcher stops on SIGTERM.
   */
  readonly signal?: AbortSignal;
  /**
   The journal reader; defaults to running journalctl.
   */
  readonly journal?: JournalReader;
  /**
   Shows a notification; defaults to notify-send.
   */
  readonly notify?: (notification: Notification) => Promise<void>;
  /**
   How often the counters are read; defaults to the constant.
   */
  readonly counterIntervalMs?: number;
  /**
   How often the heartbeat is rewritten; defaults to the constant.
   */
  readonly heartbeatIntervalMs?: number;
};

/**
 Turns the wall clock and the boot's own start into seconds of uptime, which the heartbeat carries.
 
 @param nowMs - the wall clock in milliseconds
 
 @param bootTimeSeconds - the kernel's boot time in seconds since the epoch
 
 @returns seconds since the boot

 @example
 ```ts
 uptimeFrom({ nowMs: 1795947600000, bootTimeSeconds: 1795947535, },); // 65
 ```
 */
function uptimeFrom({
  nowMs,
  bootTimeSeconds,
}: Readonly<{
  nowMs: number;
  bootTimeSeconds: number;
}>): number {
  return (nowMs / MILLISECONDS_PER_SECOND) - bootTimeSeconds;
}

/**
 Waits for SIGTERM, says so, and ends the watch.
 
 @param l - the watcher's logger
 
 @param controller - the controller whose signal ends both readers
 
 @example
 ```ts
 void stopOnSigterm({ l, controller, },);
 ```
 */
async function stopOnSigterm({
  l,
  controller,
}: Readonly<{
  l: Logger;
  controller: AbortController;
}>): Promise<void> {
  // The CPU watcher stops on the same signal with the same call.
  await once(
    /* oxlint-disable-next-line typescript/no-unsafe-class-instance-assignment -- `process` is Node's own EventEmitter, which the rule cannot see is one. */
    process,
    'SIGTERM',
  );
  l.info('WATCHER-STOPPED received SIGTERM; nothing is watching until it restarts',);
  await l.flush();
  controller.abort();
}

/**
 Says, on the watcher's own log, that a state file was there and could not be read, so a run never treats a
 lost baseline as a clean one.
 
 @param error - the caught value
 
 @example
 ```ts
 reportUnreadable(new Error('Unexpected end of JSON input',),);
 ```
 */
function reportUnreadable(error: unknown,): void {
  console.warn(`hardware-error-watch: a state file could not be read: ${String(error,)}`,);
}

/**
 A recorder: it appends a finding, shows it once, and counts the lines that only look like signs.
 */
export type Recorder = {
  /**
   Appends the finding to the matches log and shows it, or drops it as a repeat.
   
   @returns whether this finding is news to this run: false when an earlier pass already recorded the same
   line, which is how the journal's copy and the buffer's copy of one kernel record stay one entry
   */
  readonly record: (
    finding: Finding,
    options?: Readonly<{ notify?: boolean }>
  ) => Promise<boolean>;
  /**
   Says, at the level a person reads, what happened.
   */
  readonly say: (finding: Finding) => void;
  /**
   Counts a line that only looks like a sign.
   */
  readonly countLookalike: (key: string) => void;
  /**
   The lookalikes counted so far, per kind.
   */
  readonly lookalikes: Record<string, number>;
};

/**
 Builds the recorder the watcher and its passes share.
 
 @param paths - where the log lives
 
 @param seen - keys of findings this run must not repeat
 
 @param notify - how a finding reaches the screen
 
 @param l - the watcher's logger
 
 @returns the recorder

 @example
 ```ts
 const recorder = recorderFor({ paths, seen: new Set(), notify, l, },);
 ```
 */
export function recorderFor({
  paths,
  seen,
  notify,
  l,
}: Readonly<{
  paths: Paths;
  seen: Set<string>;
  notify?: (notification: Notification) => Promise<void>;
  l: Logger;
}>): Recorder {
  /**
   The lookalikes counted so far, per kind.
   */
  const lookalikes: Record<string, number> = {};
  return {
    lookalikes,
    countLookalike(key: string,): void {
      lookalikes[key] = (lookalikes[key] ?? 0) + 1;
      l.debug(`LOOKALIKE ${key}`,);
    },
    say(finding: Finding,): void {
      /**
       The line as a person reads it: the tier, the kind, and the evidence.
       */
      const line = `${finding.verdict === 'attested' ? 'HARDWARE-EVIDENCE' : 'SYMPTOM'} ${finding.kind} ${finding.message}`;
      if (finding.verdict === 'attested') l.warn(line,);
      else l.info(line,);
    },
    async record(
      finding: Finding,
      options = {},
    ): Promise<boolean> {
      /**
       The key that makes one finding the same finding across a restart.
       */
      const key = findingKey(finding,);
      if (seen.has(key,)) return false;
      seen.add(key,);
      // A log that refuses the append must not end the watch: the finding is still news, so the caller says
      // it on the watcher's own journal, and that line is where it survives when the log cannot hold it.
      try {
        await appendJsonLine({
          path: paths.matchesLog,
          value: finding,
        },);
      } catch (error) {
        l.error(`RECORD-FAILED ${String(error,)}: this line was not recorded: ${finding.message}`,);
      }
      /**
       Whether this finding goes to the screen: the caller may say a lookback's symptom does not.
       */
      const shown = options.notify !== false;
      if (shown && (notify !== undefined)) await notify(notificationFor(finding,),);
      return true;
    },
  };
}

/**
 Runs the watcher until the signal aborts.
 
 @param options - what the run may stand in for
 
 @example
 ```ts
 await watch({ env: process.env, },);
 ```
 */
export async function watch(options: WatchOptions,): Promise<void> {
  /**
   The watcher's logger.
   */
  const l = options.l ?? tagged({ tag: 'hardware-error-watch', },);
  /**
   The host being read.
   */
  const tree = options.tree ?? liveTree();
  /**
   Every location this run reads or writes.
   */
  const paths = resolvePaths({
    env: options.env,
    ...(options.env
      .HOME
      === undefined ? {} : { home: options.env
        .HOME, }),
  },);
  /**
   The journal reader, which runs this machine's journalctl unless a test stands in for it.
   */
  const journal: JournalReader = options.journal ?? (async function machineJournal(
    args: Readonly<{
      flags: readonly string[];
      onRecord: (record: JournalRecord) => void;
      signal: AbortSignal;
    }>,
  ): Promise<Found<number>> {
    return await readJournal({
      ...args,
      program: paths.journalProgram,
    },);
  });
  /**
   The findings this run must not record twice, taken from the log the last runs left.
   */
  /**
   The findings the log holds, so a restart does not record one of them twice.
   */
  const recordings = await readJsonLines<Finding>({
    path: paths.matchesLog,
    onUnreadable: reportUnreadable,
    onTornLine: reportUnreadable,
  },);
  /**
   The findings this run must not record twice, keyed by time and text.
   */
  const seen = new Set(recordings
    .slice(-REMEMBERED_FINDINGS,)
    .map(function toKey(finding,) {
      return findingKey(finding,);
    },),);
  /**
   The recorder both readers share.
   */
  const recorder = recorderFor({
    paths,
    seen,
    ...(options.notify === undefined ? {} : { notify: options.notify, }),
    l,
  },);
  /**
   Everything both readers need to record and show a finding.
   */
  const context: PassContext = {
    tree,
    paths,
    record: recorder.record,
    say: recorder.say,
    lookalikes: recorder.lookalikes,
    countLookalike: recorder.countLookalike,
  };
  /**
   Ends the watch when the run's own signal fires.
   It is installed before the start's reads, because reading a long journal takes seconds and a service
   stop during them must end the run with a line in the log, not with the signal's default action.
   */
  const controller = new AbortController();
  /**
   The signal both readers watch, and the start's journal read too.
   */
  const signal = options.signal ?? controller.signal;
  if (options.signal === undefined) {
    void stopOnSigterm({
      l,
      controller,
    },);
  }
  /**
   The state this run carries.
   */
  const {
    state,
    previous,
  } = await startRun({
    context,
    tree,
    paths,
    journal,
    l,
    signal,
  },);
  await writeJsonAtomic({
    path: paths.stateFile,
    value: state,
  },);
  /**
   How often the counters are read.
   */
  const intervalMs = options.counterIntervalMs ?? COUNTER_INTERVAL_MS;
  /**
   Hands one record to the classifier, and says so in this run's log when that fails.
   The readers call it without waiting, so a failure here would otherwise end the process.
   
   @param record - one journal entry
   
   @example
   ```ts
   void handleOne(record,);
   ```
   */
  async function handleOne(record: JournalRecord,): Promise<void> {
    try {
      await handleJournalRecord({
        record,
        context,
      },);
    } catch (error) {
      // The recorder answers a refused append itself; a failure here is the classifier's, and it must not
      // end the follower either.
      l.error(`LINE-UNREADABLE ${String(error,)}: this line was not read: ${keptLine(record.message,)}`,);
    }
  }
  /**
   Follows the journal, restarting the reader when it ends.
   */
  async function followJournal(): Promise<void> {
    while (!signal.aborted) {
      try {
        /* oxlint-disable-next-line eslint/no-await-in-loop -- the follower runs one reader at a time; a second one would print every line twice. */
        await journal({
          flags: followFlags(),
          onRecord: function handle(record: JournalRecord,) {
            void handleOne(record,);
          },
          signal,
        },);
      } catch (error) {
        l.error(`JOURNAL-READER-ERROR ${String(error,)}`,);
      }
      try {
        /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause is the loop's own step, and the next read must start after it. */
        await delay(
          FOLLOWER_RESTART_MS,
          undefined,
          { signal, },
        );
      } catch (error) {
        // A pause cut short by the watch ending is how this loop is meant to stop; anything else is a
        // failure the run must not swallow.
        if (Error.isError(error,) && (error.name === 'AbortError')) return;
        throw error;
      }
    }
  }
  /**
   Writes the heartbeat, so the next start can date the last moment this machine was seen alive.
   It is written on its own cadence rather than with the counters, because the counter interval is a
   minute and the window the heartbeat leaves unexplained is half of the longer of the two.
   */
  async function writeHeartbeat(): Promise<void> {
    await writeJsonAtomic({
      path: paths.heartbeat,
      value: {
        bootId: state.bootId,
        at: new Date().toISOString(),
        uptimeSeconds: state.bootTimeSeconds === 0
          ? 0
          : uptimeFrom({
            nowMs: Date.now(),
            bootTimeSeconds: state.bootTimeSeconds,
          },),
      } satisfies Heartbeat,
    },);
  }
  /**
   Writes the heartbeat on its own cadence until the run ends.
   */
  async function beat(): Promise<void> {
    try {
      for await (const _tick of setInterval(
        options.heartbeatIntervalMs ?? HEARTBEAT_INTERVAL_MS,
        undefined,
        { signal, },
      )) {
        await writeHeartbeat();
      }
    } catch (error) {
      if (Error.isError(error,) && (error.name === 'AbortError')) return;
      throw error;
    }
  }
  /**
   Reads the counters on the run's cadence, and keeps the state current.
   */
  async function pollCounters(): Promise<void> {
    /**
     The counter snapshot the last pass took, in a property so the loop carries it without a root `let`.
     */
    const carried = { last: previous, };
    try {
      for await (const _tick of setInterval(
        intervalMs,
        undefined,
        { signal, },
      )) {
        carried.last = await counterPass({
          context,
          previous: carried.last,
          at: new Date().toISOString(),
        },);
        /**
         The state, with this pass's counters.
         */
        const next: WatchState = {
          ...state,
          lastCounters: carried.last,
          lookalikes: recorder.lookalikes,
        };
        await writeJsonAtomic({
          path: paths.stateFile,
          value: next,
        },);
        await writeHeartbeat();
      }
    } catch (error) {
      if (Error.isError(error,) && (error.name === 'AbortError')) return;
      throw error;
    }
  }
  await Promise.all([
    followJournal(),
    pollCounters(),
    beat(),
  ],);
}
