import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { classifyRecord, } from './classify.ts';
import {
  FAULT_SIGNALS,
  FIRST_SUBORDINATE_UID,
  KIND_FATAL_SIGNAL,
  SCREEN_COUNTED,
  URGENCY_CRITICAL,
  URGENCY_NORMAL,
} from './constants.ts';
import {
  CLOCKSOURCE_TIMEOUT_LINE,
  CONTAINER_ABORT_RECORD,
  CONTAINER_DUMPED_CORE_RECORD,
  CONTAINER_SEGFAULT_RECORD,
  CONTAINER_STRACE_ABORT_RECORD,
  DECODED_MACHINE_CHECK,
  OWNER_BROWSER_ABORT_RECORD,
  OWNER_BUS_ERROR_RECORD,
  OWNER_DUMPED_CORE_RECORD,
  OWNER_SEGFAULT_RECORD,
} from './fixtures/journal-lines.ts';
import {
  screenFor,
  screenOf,
  shownAt,
} from './screen.ts';
import type {
  Finding,
  JournalRecord,
} from './types.ts';

/**
 The finding one recorded line makes, through the classifier the watcher runs, so a control about the screen
 also says the verdict the watcher would have read.
 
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

/**
 A record of a process of one user ended on one signal, as a stand-in: it is built the way
 `/usr/lib/systemd/systemd-coredump` of systemd 262 writes one
 (`Process %i (%s) of user %u terminated abnormally with signal %i/%s, processing...`,
 `src/coredump/coredump-kernel-helper.c:49` at v262), so a case can hold the line's form still and vary the
 user number and the signal, which are the two facts the screen's rule reads. Its process number is made up.
 
 @param uid - the user number the record names
 
 @param number - the signal's number
 
 @param name - the signal's name
 
 @returns the journal entry

 @example
 ```ts
 recordOf({ uid: 1000, number: 11, name: 'SEGV', },).message; // 'Process 424242 (node) of user 1000 terminated abnormally with signal 11/SEGV, processing...'
 ```
 */
function recordOf({
  uid,
  number,
  name,
}: Readonly<{
  uid: number;
  number: number;
  name: string;
}>): JournalRecord {
  return {
    message: `Process 424242 (node) of user ${String(uid,)} terminated abnormally with signal ${String(number,)}/${name}, processing...`,
    transport: 'journal',
    at: '2026-11-29T23:00:00.000000Z',
  };
}

/**
 The lines the screen must not carry, with what each one is and the fact its reason has to name.
 */
const COUNTED: readonly (readonly [
  string,
  JournalRecord,
  string
])[] = [
  [
    'a test binary the Git wrapper\'s release gate aborts on purpose, under a container\'s account',
    CONTAINER_ABORT_RECORD,
    'container\'s account',
  ],
  [
    'the strace a repository test aborts on purpose, under a container\'s account',
    CONTAINER_STRACE_ABORT_RECORD,
    'container\'s account',
  ],
  [
    'the owner\'s own browser ending itself on SIGABRT',
    OWNER_BROWSER_ABORT_RECORD,
    'signal 6/ABRT',
  ],
  [
    'a process of a container\'s account faulting on memory',
    CONTAINER_SEGFAULT_RECORD,
    'container\'s account',
  ],
  [
    'a process of a container\'s account whose record names no signal',
    CONTAINER_DUMPED_CORE_RECORD,
    'container\'s account',
  ],
];

/**
 The lines the screen must carry, with what each one is.
 */
const SHOWN: readonly (readonly [
  string,
  JournalRecord
])[] = [
  [
    'an ordinary program of the owner\'s account faulting on memory',
    OWNER_SEGFAULT_RECORD,
  ],
  [
    'an ordinary program of the owner\'s account taking a bus error',
    OWNER_BUS_ERROR_RECORD,
  ],
  [
    'an ordinary program of the owner\'s account whose record names no signal',
    OWNER_DUMPED_CORE_RECORD,
  ],
];

await describe({
  name: '',
  children: [
    describe({
      name: screenFor.name,
      children: [
        //region What the screen does not carry

        ...COUNTED.map(function toCase(entry,) {
          const [name, record, reason,] = entry;
          return it({
            name: `keeps ${name} off the screen and counts it`,
            fn: async function counts() {
              /**
               What the screen decided for the line.
               */
              const decision = screenFor(findingFor(record,),);
              expect(decision.screen,).toBe(SCREEN_COUNTED,);
              // The reason is what the log holds beside the record, so it names the fact that decided.
              expect(decision.why,).toContain(reason,);
            },
          },);
        },),

        it({
          name: 'names the signal and the account in the reason it counts a line for, so the log says which fact kept the screen',
          fn: async function countsForBothFacts() {
            /**
             What the screen decided for the container's abort.
             */
            const decision = screenFor(findingFor(CONTAINER_ABORT_RECORD,),);
            expect(decision.why,).toContain('signal 6/ABRT',);
            expect(decision.why,).toContain('SIGSEGV (11)',);
            expect(decision.why,).toContain('user 100999',);
            expect(decision.why,).toContain(String(FIRST_SUBORDINATE_UID,),);
          },
        },),
        it({
          name: 'counts the owner\'s own abort on what the signal says alone, because the account is the owner\'s own',
          fn: async function countsBySignal() {
            /**
             What the screen decided for the browser's abort.
             */
            const decision = screenFor(findingFor(OWNER_BROWSER_ABORT_RECORD,),);
            expect(decision.screen,).toBe(SCREEN_COUNTED,);
            expect(decision.why,).toContain('signal 6/ABRT',);
            expect(decision.why,).not.toContain('subordinate user range',);
          },
        },),
        it({
          name: 'counts a container account\'s memory fault on what the account says alone, so the signal is never the whole rule',
          fn: async function countsByAccount() {
            /**
             What the screen decided for the container's fault.
             */
            const decision = screenFor(findingFor(CONTAINER_SEGFAULT_RECORD,),);
            expect(decision.screen,).toBe(SCREEN_COUNTED,);
            expect(decision.why,).toContain('user 100999',);
            expect(decision.why,).not.toContain('no hardware exception delivers',);
          },
        },),
        // The boundary is the named constant, so a change to it moves this control with it.
        it({
          name: `counts a record from user ${String(FIRST_SUBORDINATE_UID,)} and shows one from the user below it, which is where the subordinate range begins`,
          fn: async function boundary() {
            /**
             The signal a hardware exception delivers, and the account one user number below the range.
             */
            const below = recordOf({
              uid: FIRST_SUBORDINATE_UID - 1,
              number: 11,
              name: 'SEGV',
            },);
            /**
             The same signal from the first user number of the subordinate range.
             */
            const atRange = recordOf({
              uid: FIRST_SUBORDINATE_UID,
              number: 11,
              name: 'SEGV',
            },);
            expect(screenFor(findingFor(below,),).screen,).toBe(URGENCY_NORMAL,);
            expect(screenFor(findingFor(atRange,),).screen,).toBe(SCREEN_COUNTED,);
          },
        },),

        //endregion What the screen does not carry

        //region What the screen carries

        ...SHOWN.map(function toCase(entry,) {
          const [name, record,] = entry;
          return it({
            name: `shows ${name} at normal urgency`,
            fn: async function shows() {
              /**
               What the screen decided for the line.
               */
              const decision = screenFor(findingFor(record,),);
              expect(decision.screen,).toBe(URGENCY_NORMAL,);
              expect(decision.why,).toContain('below this machine\'s subordinate range');
            },
          },);
        },),

        // Every signal the kernel delivers for a hardware exception is shown from the owner's own account, so
        // the set is read from the constant rather than trusted to a hand-written list.
        ...FAULT_SIGNALS.map(function toCase(signal,) {
          return it({
            name: `shows ${signal.name} (${String(signal.number,)}) from an account of this machine's own`,
            fn: async function showsFault() {
              /**
               A record of the owner's own account ended on this signal.
               */
              const record = recordOf({
                uid: FIRST_SUBORDINATE_UID - 1,
                number: signal.number,
                name: signal.name.slice(3,),
              },);
              /**
               What the screen decided for it.
               */
              const decision = screenFor(findingFor(record,),);
              expect(decision.screen,).toBe(URGENCY_NORMAL,);
            },
          },);
        },),
        it({
          name: 'shows hard evidence at critical urgency, whatever else is in the line',
          fn: async function showsEvidence() {
            expect(screenFor(findingFor(DECODED_MACHINE_CHECK,),).screen,).toBe(URGENCY_CRITICAL,);
          },
        },),
        it({
          name: 'shows a fatal-signal record whose line it cannot read, rather than risk hiding a signal a hardware exception raised',
          fn: async function unreadable() {
            /**
             What the screen decided for a record of the kind whose wording it does not read.
             */
            const decision = screenFor({
              verdict: 'observed',
              kind: KIND_FATAL_SIGNAL,
              at: '2026-11-29T23:00:05.000000Z',
              message: 'Process 424246 (node) ended',
              reason: 'systemd-coredump recorded a process ending on a fatal signal',
              source: 'journal',
            },);
            expect(decision.screen,).toBe(URGENCY_NORMAL,);
            expect(decision.why,).toContain('not both in the form this watcher reads',);
          },
        },),
        it({
          name: 'shows a record whose user number is too long to read as a count, because a number it cannot read is no reason to hide a sign',
          fn: async function unreadableNumber() {
            /**
             A record naming a user number past the whole numbers a count holds exactly.
             */
            const record = recordOf({
              uid: Number.MAX_SAFE_INTEGER + 10,
              number: 6,
              name: 'ABRT',
            },);
            /**
             What the screen decided for it.
             */
            const decision = screenFor(findingFor(record,),);
            expect(decision.screen,).toBe(URGENCY_NORMAL,);
          },
        },),
        it({
          name: 'shows a symptom that is not a process\'s fatal signal at normal urgency, which is the rule before this one',
          fn: async function showsSymptom() {
            /**
             What the screen decided for the one stall this machine printed.
             */
            const decision = screenFor(findingFor(CLOCKSOURCE_TIMEOUT_LINE,),);
            expect(decision.screen,).toBe(URGENCY_NORMAL,);
            expect(decision.why,).toContain('a normal notification fades',);
          },
        },),

        //endregion What the screen carries
      ],
    },),
    describe({
      name: screenOf.name,
      children: [
        it({
          name: 'reads a record written before the watcher kept the screen as the urgency its verdict takes',
          fn: async function olderRecords() {
            /**
             The record of a machine check, which a watcher before this round showed at critical urgency.
             */
            const evidence = findingFor(DECODED_MACHINE_CHECK,);
            /**
             The record of a container test's abort, which a watcher before this round showed at normal urgency.
             */
            const abort = findingFor(CONTAINER_ABORT_RECORD,);
            expect(screenOf(evidence,),).toBe(URGENCY_CRITICAL,);
            expect(screenOf(abort,),).toBe(URGENCY_NORMAL,);
          },
        },),
        it({
          name: 'reads a record the watcher counted as counted, not as the urgency its verdict takes',
          fn: async function countedRecords() {
            expect(screenOf({ ...findingFor(CONTAINER_ABORT_RECORD,), screen: SCREEN_COUNTED, },),).toBe(SCREEN_COUNTED,);
          },
        },),
      ],
    },),
    describe({
      name: shownAt.name,
      children: [
        it({
          name: 'answers the urgency a shown record takes, and nothing for one that was counted',
          fn: async function urgencies() {
            expect(shownAt(URGENCY_CRITICAL,),).toEqual({ found: true, value: URGENCY_CRITICAL, },);
            expect(shownAt(URGENCY_NORMAL,),).toEqual({ found: true, value: URGENCY_NORMAL, },);
            expect(shownAt(SCREEN_COUNTED,).found,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
