// One counter pass: read every counter that does not depend on what a log kept, compare it with the
// baseline it is measured against, and turn each rise into a finding.
//
// Three counters matter and each is read differently:
//   - the machine-check rows of /proc/interrupts, where MCE, THR and DFR rising means the CPU raised an
//     error vector (MCP rising means only that the polling timer ran, so it is reported but never alerted);
//   - every MCA bank block's error_count under /sys/devices/system/machinecheck, where a rise is the
//     memory controller, a cache or a core correcting an error it saw;
//   - every PCIe device's corrected-error total, where a rise is a link that recovered from a bad transfer.
// A counter never goes down on a correct machine; a counter that goes backwards means the machine restarted
// or the kernel cleared it, and the pass says so instead of pretending nothing happened.

import {
  readAerCounters,
  readMachineCheckRows,
  readMachineCheckTree,
} from './sources/index.ts';
import type { TreeReader, } from './read-tree.ts';
import { pairsOf, } from './found.ts';
import type {
  CounterReading,
  CounterSnapshot,
  Finding,
  InterruptCounts,
  Paths,
} from './types.ts';

/**
 The interrupt rows a rise in which is evidence, with the words a reader needs.
 MCP is left out on purpose: the kernel raises that vector on its own polling timer, so its rise says the
 poller ran and nothing more. The since-boot answer prints MCP beside the others, labelled, so a person can
 still see that the poller works.
 */
const INTERRUPT_REASONS: Readonly<Record<Exclude<keyof InterruptCounts, 'MCP'>, string>> = {
  MCE: 'The MCE row counts machine check exceptions: the CPU raised the exception vector, which is the strongest sign this machine can show.',
  THR: "The THR row counts threshold APIC interrupts: a bank's corrected-error count reached its limit, so corrected errors were seen and the kernel was told.",
  DFR: 'The DFR row counts deferred error APIC interrupts, which AMD raises for an error a core reports later.',
};

/**
 Reads every counter once.
 
 @param tree - the host being read
 
 @param paths - the locations to read
 
 @returns the counters and the machine-check switches

 @example
 ```ts
 await readCounters({ tree: liveTree(), paths, },);
 ```
 */
export async function readCounters({
  tree,
  paths,
}: Readonly<{
  tree: TreeReader;
  paths: Paths;
}>): Promise<CounterSnapshot> {
  /**
   The interrupt table's text, when it can be read.
   */
  const interrupts = await tree.read(paths.interrupts,);
  /**
   The machine-check rows, summed over every CPU.
   */
  const rows = readMachineCheckRows(interrupts.found ? interrupts.value : '',);
  /**
   Every MCA bank block's counter.
   */
  const walk = await readMachineCheckTree({
    tree,
    root: paths.machineCheckRoot,
  },);
  /**
   Every PCIe device's AER counters, corrected and uncorrectable.
   */
  const aer = await readAerCounters({
    tree,
    root: paths.pciRoot,
  },);
  return {
    interrupts: rows.counts,
    interruptRowsAbsent: rows.absent,
    blockCounters: toRecord(walk.counters,),
    aerCounters: toRecord(aer.counters,),
    aerUncorrectableCounters: toRecord(aer.uncorrectable,),
    machineCheck: walk.state,
  };
}

/**
 Turns a list of readings into an object keyed by name.
 
 @param readings - the readings
 
 @returns one entry per name, the last reading winning

 @example
 ```ts
 toRecord([{ name: 'a', value: 1 }]); // { a: 1 }
 ```
 */
function toRecord(readings: readonly CounterReading[],): Readonly<Record<string, number>> {
  /**
   One entry per counter name, as the object is built up.
   */
  const record: Record<string, number> = {};
  for (const reading of readings) record[reading.name] = reading.value;
  return record;
}

/**
 Builds the finding one counter rise deserves.
 
 @param kind - stable name of the kind of counter
 
 @param name - the counter, as its file names it
 
 @param from - the baseline
 
 @param to - the reading now
 
 @param at - ISO 8601 time of the pass
 
 @param reason - what a rise means
 
 @returns the finding

 @example
 ```ts
 counterFinding({ kind: 'interrupt-counter', name: 'THR', from: 0, to: 3, at, reason, },);
 ```
 */
function counterFinding({
  kind,
  name,
  from,
  to,
  at,
  reason,
}: Readonly<{
  kind: string;
  name: string;
  from: number;
  to: number;
  at: string;
  reason: string;
}>): Finding {
  return {
    verdict: 'attested',
    kind,
    at,
    message: `${name}: ${String(from,)} -> ${String(to,)}`,
    reason,
    source: 'counter',
  };
}

/**
 Compares two counter readings and returns one finding per counter that rose.
 
 @param before - the baseline it is measured against
 
 @param after - the reading now
 
 @param at - ISO 8601 time of the pass
 
 @returns the findings, in the order interrupts, bank blocks, PCIe devices

 @example
 ```ts
 counterFindings({ before: boot, after: now, at, },);
 ```
 */
export function counterFindings({
  before,
  after,
  at,
}: Readonly<{
  before: CounterSnapshot;
  after: CounterSnapshot;
  at: string;
}>): readonly Finding[] {
  /**
   The findings gathered so far.
   */
  const findings: Finding[] = [];
  /**
   The interrupt rows whose rise is evidence, in the order the constant lists them.
   */
  const rows: readonly (keyof typeof INTERRUPT_REASONS)[] = [
    'MCE',
    'THR',
    'DFR',
  ];
  for (const row of rows) {
    if (after.interrupts[row] <= before.interrupts[row]) continue;
    findings.push(counterFinding({
      kind: 'interrupt-counter',
      name: row,
      from: before.interrupts[row],
      to: after.interrupts[row],
      at,
      reason: INTERRUPT_REASONS[row],
    },),);
  }
  for (const name of Object.keys(after.blockCounters,)) {
    /**
     The block's count now.
     */
    const to = after.blockCounters[name] ?? 0;
    /**
     The block's count at the baseline, which a machine-check tree that changed size may not hold.
     */
    const from = before.blockCounters[name] ?? 0;
    if (to <= from) continue;
    findings.push(counterFinding({
      kind: 'machine-check-counter',
      name,
      from,
      to,
      at,
      reason: `${name} is one MCA bank block's own error counter (sysfs-mce, and the AMD threshold tree); a rise means the block corrected an error it saw. On this machine a umc_*/dram_ecc counter is the memory controller's.`,
    },),);
  }
  for (const name of Object.keys(after.aerCounters,)) {
    /**
     The PCIe corrected-error counter's value now.
     */
    const to = after.aerCounters[name] ?? 0;
    /**
     The PCIe corrected-error counter's value at the baseline.
     */
    const from = before.aerCounters[name] ?? 0;
    if (to <= from) continue;
    findings.push(counterFinding({
      kind: 'pcie-aer-counter',
      name,
      from,
      to,
      at,
      reason: 'A PCIe corrected-error counter rose: the link recovered from a bad transfer, which a wrong clock or a bad memory path can cause.',
    },),);
  }
  for (const name of Object.keys(after.aerUncorrectableCounters,)) {
    /**
     The PCIe uncorrectable counter's value now.
     */
    const to = after.aerUncorrectableCounters[name] ?? 0;
    /**
     The PCIe uncorrectable counter's value at the baseline.
     */
    const from = before.aerUncorrectableCounters[name] ?? 0;
    if (to <= from) continue;
    findings.push(counterFinding({
      kind: 'pcie-aer-uncorrectable-counter',
      name,
      from,
      to,
      at,
      reason: 'A PCIe device counted an uncorrectable error: a transfer the link could not deliver, so a device, a slot or the link between them failed at least once.',
    },),);
  }
  return findings;
}

/**
 Names the counters that went backwards since the baseline, which means the counter restarted.
 
 @param before - the baseline
 
 @param after - the reading now
 
 @returns the names, with both numbers

 @example
 ```ts
 countersThatFell({ before, after, },); // [['MCE', 4, 0]]
 ```
 */
export function countersThatFell({
  before,
  after,
}: Readonly<{
  before: CounterSnapshot;
  after: CounterSnapshot;
}>): readonly (readonly [
  string,
  number,
  number
])[] {
  /**
   The counters that fell, with the readings either side.
   */
  const fallen: (readonly [
    string,
    number,
    number
  ])[] = [];
  /**
   The two groups of named counters, compared the same way.
   */
  const groups = [
    [
      before.blockCounters,
      after.blockCounters,
    ],
    [
      before.aerCounters,
      after.aerCounters,
      before.aerUncorrectableCounters,
      after.aerUncorrectableCounters,
    ],
  ] as const;
  for (const group of groups) {
    /**
     The readings before and after, one group at a time.
     */
    const [was, now,] = group;
    for (const name of Object.keys(was,)) {
      /**
       The counter's value at the baseline.
       */
      const from = was[name] ?? 0;
      /**
       The counter's value now.
       */
      const to = now[name] ?? 0;
      if (to >= from) continue;
      fallen.push([
        name,
        from,
        to,
      ],);
    }
  }
  return fallen;
}
