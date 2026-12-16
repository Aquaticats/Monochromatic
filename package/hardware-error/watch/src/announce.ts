// The lines a start writes before it watches anything.
//
// The first of them says how much of the boot the watcher did not see: the journal's start, the boot's own
// start, and every counter's value right now. The rest name the sources, one line per state: what was read,
// what a command the unit named failed to read and why, what nothing was given for, and what this kernel or
// machine does not have. A reader who is told "nothing was seen" is owed the list of detectors that could
// not look, and which of the three reasons kept each one out. A start that cannot see corrected errors says
// so separately: a zero counter means nothing at all when the kernel has been told not to report corrected
// errors.

import {
  bootStartIso,
  type BootClock,
} from './clock.ts';
import type { ResetConclusion, } from './reset.ts';
import {
  SOURCE_STATE_ORDER,
  sourcesWithState,
} from './sources/index.ts';
import type {
  CounterSnapshot,
  SourceReport,
} from './types.ts';

/**
 One line the start logs.
 */
export type AnnounceLine = {
  /**
   Level the line is logged at: `info` for the routine start, `warn` for what a reader must not miss.
   */
  readonly level: 'info' | 'warn';
  /**
   The line itself.
   */
  readonly text: string;
};

/**
 The states a start logs at warn, because the owner can change what keeps those sources out: a command that
 failed, nothing given for one, or a read this account was refused.
 */
const WARNING_STATES: ReadonlySet<SourceReport['state']> = new Set([
  'failed',
  'not-given',
  'not-permitted',
]);

/**
 The label each state of a source is named under, keyed by the state so a state added to the report cannot be
 left unnamed.
 */
const SOURCE_STATE_LABELS = {
  read: 'SOURCES-READ',
  failed: 'SOURCES-FAILED',
  'not-given': 'SOURCES-NOT-GIVEN',
  absent: 'SOURCES-ABSENT',
  'not-permitted': 'SOURCES-NOT-PERMITTED',
  'not-configured': 'SOURCES-NOT-CONFIGURED',
} as const satisfies Readonly<Record<SourceReport['state'], string>>;

/**
 What a reader is told to do about each state, after the source names.
 */
const SOURCE_STATE_NOTES = {
  read: '',
  'not-given': ': nothing was given to this start for these, so they could not look; the since-boot answer tells each one\'s reason, and the README says what each would take',
  failed: ': the command the unit named for each one did not answer, so it read nothing this time',
  absent: ': this kernel or this machine does not have them, so no reading of any kind would find a sign there',
  'not-permitted': ': this start was refused the read',
  'not-configured': ': there is nothing of theirs to read yet',
} as const satisfies Readonly<Record<SourceReport['state'], string>>;

/**
 Names each source whose command failed with what the command said, so a reader is told why it read nothing.
 
 @param reports - the start's inventory of sources
 
 @returns one `id: reason` per failed source, joined

 @example
 ```ts
 failedNames(reports,);
 ```
 */
function failedNames(reports: readonly SourceReport[],): string {
  /**
   The failed sources' names and reasons.
   */
  const named: string[] = [];
  for (const report of reports) {
    if (report.state !== 'failed') continue;
    named.push(`${report.id}: ${report.detail}`,);
  }
  return named.join('; ');
}

/**
 Builds one line per state that holds a source, naming what it read, what failed and why, what it was not
 given, and what this machine does not have.
 
 @param reports - the start's inventory of sources
 
 @returns the lines, in the order the states are named

 @example
 ```ts
 sourceLines(reports,);
 ```
 */
function sourceLines(reports: readonly SourceReport[],): readonly AnnounceLine[] {
  /**
   The lines gathered so far.
   */
  const lines: AnnounceLine[] = [];
  for (const state of SOURCE_STATE_ORDER) {
    /**
     The ids of the sources in this state, in the inventory's own order.
     */
    const ids = sourcesWithState({
      reports,
      state,
    },);
    if (ids.length === 0) continue;
    /**
     The names on this line: a source whose command failed is named with what the command said.
     */
    const named = state === 'failed'
      ? failedNames(reports,)
      : ids.join(',');
    /**
     The label this state's line carries.
     */
    const label = SOURCE_STATE_LABELS[state];
    /**
     What a reader is told to do about this state.
     */
    const note = SOURCE_STATE_NOTES[state];
    /**
     The level this state's line is logged at: a state the owner can change something about is a warning, and
     one the machine's own hardware or kernel decides is not.
     */
    const level = WARNING_STATES.has(state,) ? 'warn' : 'info';
    lines.push({
      level,
      text: `${label} ${named}${note}`,
    },);
  }
  return lines;
}

/**
 Builds every line a start logs.
 
 @param clock - this boot's clock
 
 @param counters - every counter at start
 
 @param reports - the start's inventory of sources
 
 @param reset - what the start could say about the boot before it
 
 @param journalFrom - ISO 8601 time the start's journal lookback begins at
 
 @returns the lines, in the order they are logged

 @example
 ```ts
 startLines({ clock, counters, reports, reset, journalFrom, },);
 ```
 */
export function startLines({
  clock,
  counters,
  reports,
  reset,
  journalFrom,
}: Readonly<{
  clock: BootClock;
  counters: CounterSnapshot;
  reports: readonly SourceReport[];
  reset: ResetConclusion;
  journalFrom: string;
}>): readonly AnnounceLine[] {
  /**
   The start's memory-controller report, which says whether the machine has an ECC count at all.
   */
  const edac = reports.find(function isEdac(report,) {
    return report.id === 'edac';
  },);
  /**
   What a reader is owed about memory errors: a controller's own count, or the effects it is left with.
   */
  const eccLine = edac === undefined
    ? 'this start has no memory-controller report, so it cannot say whether an ECC count exists'
    : edac.state === 'read'
      ? 'a memory controller is registered, so its corrected and uncorrected counts are read; a memory error also shows as a machine check, a process fault, or a filesystem checksum failure'
      : edac.detail;
  /**
   Whether the kernel is being kept from reporting corrected errors, which makes a zero counter meaningless.
   */
  const missingCorrected = counters.machineCheck
    .ignoreCorrected
    || counters.machineCheck
      .dontLogCorrected
    || (counters.machineCheck
      .checkIntervalSeconds
      === 0);
  return [
    {
      level: 'info',
      text: `WATCHER-STARTED boot ${clock.bootId} began ${bootStartIso(clock.bootTimeSeconds,) || 'at an unknown time'} (${String(Math.round(clock.uptimeSeconds,),)} s of uptime already), journal read back to ${journalFrom}`,
    },
    {
      level: 'info',
      text: `COUNTERS-AT-START MCE=${String(counters.interrupts
        .MCE,)} MCP=${String(counters.interrupts
          .MCP,)} THR=${String(counters.interrupts
            .THR,)} DFR=${String(counters.interrupts
              .DFR,)} machine-check-block-counters=${String(Object.keys(counters.blockCounters,)
                .length,)} pcie-aer-counters=${String(Object.keys(counters.aerCounters,)
                  .length,)} pcie-aer-uncorrectable-counters=${String(Object.keys(counters.aerUncorrectableCounters,)
                    .length,)}${counters.interruptRowsAbsent
                      .length
                      === 0 ? '' : ` rows-this-kernel-does-not-print=${counters.interruptRowsAbsent
                        .join(',')}`}`,
    },
    missingCorrected
      ? {
        level: 'warn',
        text: `CORRECTED-ERRORS-NOT-REPORTED check_interval=${String(counters.machineCheck
          .checkIntervalSeconds,)} ignore_ce=${counters.machineCheck
            .ignoreCorrected ? '1' : '0'} dont_log_ce=${counters.machineCheck
              .dontLogCorrected ? '1' : '0'}: the kernel is not reporting corrected errors, so a zero counter does not mean none happened`,
      }
      : {
        level: 'info',
        text: `MACHINE-CHECK-SWITCHES check_interval=${String(counters.machineCheck
          .checkIntervalSeconds,)} ignore_ce=0 dont_log_ce=0 print_all=${counters.machineCheck
            .printAll ? '1' : '0'} cpus=${String(counters.machineCheck
              .cpus,)} banks-fully-disabled=${String(counters.machineCheck
                .banksFullyDisabled
                .length,)}`,
      },
    ...sourceLines(reports,),
    {
      level: 'info',
      text: `MEMORY-ECC ${eccLine}`,
    },
    {
      level: reset.verdict === 'previous-boot-undetermined' ? 'warn' : 'info',
      text: `RESET ${reset.verdict}: ${reset.detail}`,
    },
  ];
}
