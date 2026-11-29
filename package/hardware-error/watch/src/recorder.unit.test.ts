import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import { classifyRecord, } from './classify.ts';
import {
  KIND_FATAL_SIGNAL,
  SCREEN_COUNTED,
  URGENCY_NORMAL,
} from './constants.ts';
import {
  CLOCKSOURCE_TIMEOUT_BUFFER_LINE,
  CLOCKSOURCE_TIMEOUT_LINE,
  CONTAINER_ABORT_RECORD,
  CONTAINER_STRACE_ABORT_RECORD,
  OWNER_SEGFAULT_RECORD,
} from './fixtures/journal-lines.ts';
import { readBufferLine, } from './buffer-lines.ts';
import type { Notification, } from './notify.ts';
import { findingKeys, } from './pass.ts';
import { resolvePaths, } from './paths.ts';
import { recorderFor, } from './recorder.ts';
import type {
  Finding,
  JournalRecord,
} from './types.ts';

/**
 The stall line's text and the kernel's own stamp of it, read off the ring buffer's copy of the line.
 */
const BUFFER_LINE = readBufferLine(CLOCKSOURCE_TIMEOUT_BUFFER_LINE,);

/**
 The finding the journal's record of the one stall line makes, which two sources of kernel lines and two
 runs of one watcher can hand to the recorder.
 */
const STALL: Finding = {
  verdict: 'observed',
  kind: 'stall',
  at: CLOCKSOURCE_TIMEOUT_LINE.at,
  message: CLOCKSOURCE_TIMEOUT_LINE.message,
  reason: 'a remote CPU did not answer the clocksource watchdog',
  source: 'journal',
  ...(BUFFER_LINE.found ? { kernelStampUsec: BUFFER_LINE.value.sinceBootUsec, } : {}),
};

/**
 A logger that keeps every line a recorder logged.
 
 @param lines - the list the lines are appended to
 
 @returns the logger

 @example
 ```ts
 const said: string[] = [];
 const recorder = recorderFor({ paths, seen, l: loggerInto(said), },);
 ```
 */
function loggerInto(lines: string[],): Logger {
  /**
   Keeps one line, at whichever level the recorder logged it.
   
   @param message - the line
   
   @example
   ```ts
   keep('RECORD-FAILED ...',);
   ```
   */
  function keep(message: string,): void {
    lines.push(message,);
  }

  return {
    debug: keep,
    error: keep,
    fatal: keep,
    info: keep,
    trace: keep,
    warn: keep,
    flush: function flush(): Promise<void> {
      return Promise.resolve();
    },
  };
}

/**
 One object per line of a JSON-lines log.
 
 @param path - the log to read
 
 @returns the objects, in the order the log holds them

 @example
 ```ts
 expect(await linesIn(log,),).toHaveLength(1,);
 ```
 */
async function linesIn(path: string,): Promise<readonly unknown[]> {
  /**
   The log's whole text.
   */
  const text = await readFile(path, 'utf8',);
  if (text === '') return [];
  return text.trim()
    .split('\n',)
    .map(function parse(line,) {
      return JSON.parse(line,) as unknown;
    },);
}

/**
 The finding one recorded line makes, through the classifier the watcher runs, so a control about the screen
 reads the verdict the watcher would have read.
 
 @param record - the journal entry
 
 @returns the finding the watcher would record for it

 @example
 ```ts
 findingFor(CONTAINER_ABORT_RECORD,).kind; // 'fatal-signal'
 ```
 */
function findingFor(record: JournalRecord,): Finding {
  /**
   What the classifier makes of the line.
   */
  const classification = classifyRecord(record,);
  if (!classification.found) throw new Error(`the classifier reads no sign in: ${record.message}`,);
  return {
    ...classification.value,
    at: record.at,
    message: record.message,
    source: 'journal',
  };
}

await describe({
  name: recorderFor.name,
  children: [
    it({
      name: 'tries the append again on a later delivery of a finding the log refused, and says and shows that finding once',
      fn: async function retried() {
        /**
         This test's own disposable state folder.
         */
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'recorder-retry-',),);
        /**
         The state folder the recorder writes into.
         */
        const stateDir = join(folder.path, 'state',);
        await mkdir(stateDir, { recursive: true, },);
        /**
         The paths the recorder reads.
         */
        const paths = resolvePaths({
          env: { HARDWARE_ERROR_WATCH_STATE_DIR: stateDir, },
          home: folder.path,
        },);
        // The log is there and refuses the append, as a full disk or a read-only mount leaves it.
        await writeFile(paths.matchesLog, '', 'utf8',);
        await chmod(paths.matchesLog, 0o400,);
        /**
         What the recorder logged.
         */
        const said: string[] = [];
        /**
         The notifications the recorder sent.
         */
        const shown: Notification[] = [];
        const recorder = recorderFor({
          paths,
          seen: new Set(),
          notify: async function keep(notification: Notification,) {
            shown.push(notification,);
          },
          l: loggerInto(said,),
        },);
        expect(await recorder.record(STALL,),).toBe(true,);
        expect(said.filter((line,) => line.startsWith('RECORD-FAILED',),),).toHaveLength(1,);
        // The folder becomes writable again, and the same line reaches the recorder as the buffer's copy of it
        // would.
        await chmod(paths.matchesLog, 0o600,);
        expect(await recorder.record(STALL,),).toBe(false,);
        expect(await linesIn(paths.matchesLog,),).toHaveLength(1,);
        expect(shown,).toHaveLength(1,);
      },
    },),
    it({
      name: 'does not append a line the log already holds under its time and text, which is how every record written before the kernel stamp was read is held',
      fn: async function legacy() {
        /**
         This test's own disposable state folder.
         */
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'recorder-legacy-',),);
        /**
         The state folder the recorder writes into.
         */
        const stateDir = join(folder.path, 'state',);
        await mkdir(stateDir, { recursive: true, },);
        /**
         The paths the recorder reads.
         */
        const paths = resolvePaths({
          env: { HARDWARE_ERROR_WATCH_STATE_DIR: stateDir, },
          home: folder.path,
        },);
        /**
         The line as a watcher that did not read the kernel's stamp recorded it: no stamp, and its time and
         text alone.
         */
        const older: Finding = {
          verdict: STALL.verdict,
          kind: STALL.kind,
          at: STALL.at,
          message: STALL.message,
          reason: STALL.reason,
          source: 'journal',
        };
        await writeFile(
          paths.matchesLog,
          `${JSON.stringify(older,)}\n`,
          'utf8',
        );
        /**
         What the recorder logged, which this test reads for a refusal it must not make.
         */
        const said: string[] = [];
        const recorder = recorderFor({
          paths,
          seen: new Set(findingKeys(older,),),
          notify: async function keep(): Promise<void> {},
          l: loggerInto(said,),
        },);
        expect(await recorder.record(STALL,),).toBe(false,);
        expect(await linesIn(paths.matchesLog,),).toHaveLength(1,);
        expect(said,).toEqual([],);
      },
    },),
    it({
      name: 'counts a container test\'s abort in the log, says it as a counted symptom, and shows nothing',
      fn: async function counted() {
        /**
         This test's own disposable state folder.
         */
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'recorder-counted-',),);
        /**
         The state folder the recorder writes into.
         */
        const stateDir = join(folder.path, 'state',);
        await mkdir(stateDir, { recursive: true, },);
        /**
         The paths the recorder reads.
         */
        const paths = resolvePaths({
          env: { HARDWARE_ERROR_WATCH_STATE_DIR: stateDir, },
          home: folder.path,
        },);
        /**
         What the recorder logged.
         */
        const said: string[] = [];
        /**
         The notifications the recorder sent, which this control expects to stay empty.
         */
        const shown: Notification[] = [];
        const recorder = recorderFor({
          paths,
          seen: new Set(),
          notify: async function keep(notification: Notification,) {
            shown.push(notification,);
          },
          l: loggerInto(said,),
        },);
        /**
         The finding the two container aborts make.
         */
        const finding = findingFor(CONTAINER_ABORT_RECORD,);
        expect(await recorder.record(finding,),).toBe(true,);
        recorder.say(finding,);
        expect(shown,).toEqual([],);
        /**
         The one line the recorder appended.
         */
        const [recorded,] = await linesIn(paths.matchesLog,);
        expect(recorded,).toMatchObject({
          verdict: 'observed',
          kind: KIND_FATAL_SIGNAL,
          screen: SCREEN_COUNTED,
        },);
        expect((recorded as Finding).screenWhy,).toContain('signal 6/ABRT',);
        expect(said.filter((line,) => line.startsWith('SYMPTOM-COUNTED',),),).toHaveLength(1,);
      },
    },),
    it({
      name: 'shows a fault of the owner\'s own program, and writes the urgency it was shown at beside it',
      fn: async function shownOne() {
        /**
         This test's own disposable state folder.
         */
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'recorder-shown-',),);
        /**
         The state folder the recorder writes into.
         */
        const stateDir = join(folder.path, 'state',);
        await mkdir(stateDir, { recursive: true, },);
        /**
         The paths the recorder reads.
         */
        const paths = resolvePaths({
          env: { HARDWARE_ERROR_WATCH_STATE_DIR: stateDir, },
          home: folder.path,
        },);
        /**
         What the recorder logged.
         */
        const said: string[] = [];
        /**
         The notifications the recorder sent.
         */
        const shown: Notification[] = [];
        const recorder = recorderFor({
          paths,
          seen: new Set(),
          notify: async function keep(notification: Notification,) {
            shown.push(notification,);
          },
          l: loggerInto(said,),
        },);
        /**
         The finding the owner's own program faulting on memory makes.
         */
        const finding = findingFor(OWNER_SEGFAULT_RECORD,);
        expect(await recorder.record(finding,),).toBe(true,);
        recorder.say(finding,);
        expect(shown,).toHaveLength(1,);
        expect(shown[0]?.urgency,).toBe(URGENCY_NORMAL,);
        /**
         The one line the recorder appended.
         */
        const [recorded,] = await linesIn(paths.matchesLog,);
        expect(recorded,).toMatchObject({
          kind: KIND_FATAL_SIGNAL,
          screen: URGENCY_NORMAL,
        },);
        expect((recorded as Finding).screenWhy,).toBeUndefined();
        expect(said.filter((line,) => line.startsWith('SYMPTOM-COUNTED',),),).toHaveLength(0,);
      },
    },),
  ],
},);
