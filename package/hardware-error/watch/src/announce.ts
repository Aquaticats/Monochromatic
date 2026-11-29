// The lines a start writes before it watches anything.
//
// The first of them says how much of the boot the watcher did not see: the journal's start, the boot's own
// start, and every counter's value right now. The last of them names each root-only source the watcher was
// not given, because a reader who is told "nothing was seen" is owed the list of detectors that could not
// look. A start that cannot see corrected errors says so separately: a zero counter means nothing at all
// when the kernel has been told not to report corrected errors.

import {
  bootStartIso,
  type BootClock,
} from './clock.ts';
import type { ResetConclusion, } from './reset.ts';
import { withheldRootSources, } from './sources/index.ts';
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
   The root-only sources this start was not given.
   */
  const withheld = withheldRootSources(reports,);
  /**
   The sources the start could read.
   */
  const read = reports
    .filter(function isRead(report,) {
      return report.state === 'read';
    },)
    .map(function toId(report,) {
      return report.id;
    },);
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
    {
      level: 'info',
      text: `SOURCES-READ ${read.join(',')}`,
    },
    {
      level: 'info',
      text: `MEMORY-ECC ${eccLine}`,
    },
    {
      level: withheld.length === 0 ? 'info' : 'warn',
      text: `SOURCES-NOT-GIVEN ${withheld.length === 0 ? '(none: every source on this machine is readable by the account)' : withheld.join(',')}${withheld.length === 0 ? '' : ': these need root, and the watcher does not run as root; the README says what each would add and which optional command takes one'}`,
    },
    {
      level: reset.verdict === 'previous-boot-unclean' ? 'warn' : 'info',
      text: `RESET ${reset.verdict}: ${reset.detail}`,
    },
  ];
}
