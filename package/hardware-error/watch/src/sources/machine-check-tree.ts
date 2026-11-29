// Reads the machine-check sysfs tree: the switches that decide whether corrected errors are reported at
// all, and the per-block error counters the CPU's own MCA banks keep.
//
// The layout is the one `Documentation/ABI/testing/sysfs-mce` (fetched 2026-11-29) describes for
// `/sys/devices/system/machinecheck/machinecheck<CPU>/`, plus the AMD threshold tree that
// `mce_threshold_create_device` in arch/x86/kernel/cpu/mce/amd.c builds under the same folder: one folder
// per MCA bank unit (`umc_0`, `l3_cache_3`, ...), one folder per threshold block under it (`dram_ecc`,
// `misc_umc`, ...), and inside that block `error_count`, `threshold_limit` and `interrupt_enable`, whose
// `error_count` is `show_error_count` reading the bank's counter MSR. On AMD that counter is the closest
// thing to a memory-error counter this machine has: `dram_ecc` counts what the memory controller corrected,
// and with non-ECC modules it is expected to stay zero.

import {
  MACHINE_CHECK_BANK_PREFIX,
  MACHINE_CHECK_CPU_PREFIX,
  MACHINE_CHECK_DEFAULT_INTERVAL_SECONDS,
  MACHINE_CHECK_ROOT,
  SYSFS_MCE_NUMBER_BASE,
} from '../constants.ts';
import {
  entriesOf,
  readNumber,
  type TreeEntry,
  type TreeReader,
} from '../read-tree.ts';
import type {
  CounterReading,
  MachineCheckState,
} from '../types.ts';

/**
 The file inside a threshold block that holds the bank's error count.
 */
const BLOCK_COUNTER = 'error_count';

/**
 What one walk of the machine-check tree found.
 */
export type MachineCheckWalk = {
  /**
   Whether the tree exists at all.
   */
  readonly present: boolean;
  /**
   CPUs whose folder was read.
   */
  readonly cpus: number;
  /**
   The switches that decide whether corrected errors are reported.
   */
  readonly state: MachineCheckState;
  /**
   One counter per bank block, named `cpu<cpu>/<unit>/<block>`.
   */
  readonly counters: readonly CounterReading[];
  /**
   Bank folders whose mask disables every subevent.
   */
  readonly disabledBanks: readonly string[];
};

/**
 Reads one switch's number.
 
 @param tree - the host being read
 
 @param folder - the CPU's machine-check folder
 
 @param name - the switch's file name
 
 @param fallback - the value the ABI gives the switch
 
 @returns the number the file holds, or the fallback when it is absent

 @example
 ```ts
 await readSwitch({ tree, folder, name: 'check_interval', fallback: 768, },);
 ```
 */
async function readSwitch({
  tree,
  folder,
  name,
  fallback,
}: Readonly<{
  tree: TreeReader;
  folder: string;
  name: string;
  fallback: number;
}>): Promise<number> {
  /**
   The switch's file, or the absence when this kernel does not publish it.
   */
  const file = await tree.read(`${folder}/${name}`,);
  if (!file.found) return fallback;
  /**
   The switch's value, when the file holds a number.
   */
  const value = readNumber({
    text: file.value,
    base: SYSFS_MCE_NUMBER_BASE,
  },);
  return value.found ? value.value : fallback;
}

/**
 Reads every block's error counter under one CPU's bank folders.
 
 @param tree - the host being read
 
 @param folder - the CPU's machine-check folder
 
 @param cpu - the CPU number, for the counter's name
 
 @returns one reading per block that holds an `error_count`

 @example
 ```ts
 await readBlockCounters({ tree, folder, cpu: '0', },);
 ```
 */
async function readBlockCounters({
  tree,
  folder,
  cpu,
}: Readonly<{
  tree: TreeReader;
  folder: string;
  cpu: string;
}>): Promise<readonly CounterReading[]> {
  /**
   The readings gathered so far, one per block.
   */
  const readings: CounterReading[] = [];
  /**
   The bank units this CPU's folder holds.
   */
  const units = entriesOf(await tree.list(folder,),);
  for (const unit of units) {
    if (!unit.isDirectory) continue;
    /**
     The unit's own folder.
     */
    const unitFolder = `${folder}/${unit.name}`;
    /**
     The threshold blocks inside this unit.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- each unit's block list is only known after that unit's own folder is read, so the reads are dependent. */
    const blocks = entriesOf(await tree.list(unitFolder,),);
    for (const block of blocks) {
      if (!block.isDirectory) continue;
      /**
       The block's counter file, or the absence when this block keeps no count.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- one read per block, in order, over a list of at most a few dozen blocks. */
      const file = await tree.read(`${unitFolder}/${block.name}/${BLOCK_COUNTER}`,);
      if (!file.found) continue;
      /**
       The counter's value, when the file holds a number.
       */
      const value = readNumber({
        text: file.value,
        base: SYSFS_MCE_NUMBER_BASE,
      },);
      if (!value.found) continue;
      readings.push({
        name: `cpu${cpu}/${unit.name}/${block.name}`,
        value: value.value,
      },);
    }
  }
  return readings;
}

/**
 Reads one CPU's bank masks and names the banks that report nothing.
 
 @param tree - the host being read
 
 @param folder - the CPU's machine-check folder
 
 @param cpuFolder - the CPU folder's own name, for the report
 
 @returns the banks whose mask is zero

 @example
 ```ts
 await readDisabledBanks({ tree, folder, cpuFolder: 'machinecheck0', },);
 ```
 */
async function readDisabledBanks({
  tree,
  folder,
  cpuFolder,
}: Readonly<{
  tree: TreeReader;
  folder: string;
  cpuFolder: string;
}>): Promise<readonly string[]> {
  /**
   The banks whose mask disables every subevent.
   */
  const disabled: string[] = [];
  /**
   The bank mask files, one per MCA bank this CPU has.
   */
  const banks = entriesOf(await tree.list(folder,),);
  for (const bank of banks) {
    if (!bank.name
      .startsWith(MACHINE_CHECK_BANK_PREFIX,)) continue;
    /**
     The bank's mask file, or the absence when it cannot be read.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one read per bank, in order, over at most 32 masks. */
    const file = await tree.read(`${folder}/${bank.name}`,);
    if (!file.found) continue;
    /**
     The mask, when the file holds a number.
     */
    const mask = readNumber({
      text: file.value,
      base: SYSFS_MCE_NUMBER_BASE,
    },);
    if ((!mask.found) || (mask.value !== 0)) continue;
    disabled.push(`${cpuFolder}/${bank.name}`,);
  }
  return disabled;
}

/**
 Walks the machine-check tree once.
 
 @param tree - the host being read
 
 @param root - the tree's root, overridable so a test can point at a recorded host
 
 @returns every CPU's switches and counters, or `present: false` when this kernel has no such tree

 @example
 ```ts
 await readMachineCheckTree({ tree: liveTree(), },);
 ```
 */
export async function readMachineCheckTree({
  tree,
  root = MACHINE_CHECK_ROOT,
}: Readonly<{
  tree: TreeReader;
  root?: string;
}>): Promise<MachineCheckWalk> {
  /**
   The tree's CPU folders, which is how the ABI describes the tree.
   */
  const cpuFolders: readonly TreeEntry[] = entriesOf(await tree.list(root,),)
    .filter(function isCpuFolder(entry,) {
      return entry.isDirectory
        && entry.name
          .startsWith(MACHINE_CHECK_CPU_PREFIX,);
    },);
  if (cpuFolders.length === 0) {
    return {
      present: false,
      cpus: 0,
      state: {
        cpus: 0,
        checkIntervalSeconds: 0,
        banksFullyDisabled: [],
        ignoreCorrected: false,
        dontLogCorrected: false,
        printAll: false,
      },
      counters: [],
      disabledBanks: [],
    };
  }
  /**
   Every CPU's block counters and disabled banks, gathered as the walk goes.
   */
  const gathered: {
    counters: CounterReading[];
    disabledBanks: string[];
  } = {
    counters: [],
    disabledBanks: [],
  };
  for (const cpu of cpuFolders) {
    /**
     One CPU's own folder.
     */
    const folder = `${root}/${cpu.name}`;
    /**
     This CPU's block counters, one per bank block that keeps a count.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one CPU at a time, so a machine with 32 CPUs does not open 32 walks at once. */
    const counters = await readBlockCounters({
      tree,
      folder,
      cpu: cpu.name
        .slice(MACHINE_CHECK_CPU_PREFIX.length,),
    },);
    gathered.counters
      .push(...counters,);
    /**
     This CPU's banks that report nothing.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one CPU at a time, so a machine with 32 CPUs does not open 32 walks at once. */
    const disabled = await readDisabledBanks({
      tree,
      folder,
      cpuFolder: cpu.name,
    },);
    gathered.disabledBanks
      .push(...disabled,);
  }
  /**
   The folder the shared switches are read from; the ABI says they appear under every CPU and are truly
   shared, so one CPU's copy is every CPU's answer.
   */
  const scalarFolder = `${root}/${cpuFolders[0]
    ?.name
    ?? MACHINE_CHECK_CPU_PREFIX}`;
  return {
    present: true,
    cpus: cpuFolders.length,
    state: {
      cpus: cpuFolders.length,
      checkIntervalSeconds: await readSwitch({
        tree,
        folder: scalarFolder,
        name: 'check_interval',
        fallback: MACHINE_CHECK_DEFAULT_INTERVAL_SECONDS,
      },),
      banksFullyDisabled: gathered.disabledBanks,
      ignoreCorrected: (await readSwitch({
        tree,
        folder: scalarFolder,
        name: 'ignore_ce',
        fallback: 0,
      },)) !== 0,
      dontLogCorrected: (await readSwitch({
        tree,
        folder: scalarFolder,
        name: 'dont_log_ce',
        fallback: 0,
      },)) !== 0,
      printAll: (await readSwitch({
        tree,
        folder: scalarFolder,
        name: 'print_all',
        fallback: 0,
      },)) !== 0,
    },
    counters: gathered.counters,
    disabledBanks: gathered.disabledBanks,
  };
}
