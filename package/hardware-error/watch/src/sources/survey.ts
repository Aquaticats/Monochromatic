// The start's inventory: every source of a CPU or memory sign this machine has, what reads it, who may
// read it, and what this machine offered when the watcher started.
//
// A source this kernel or this hardware does not have is named as absent, with the reason. That matters
// more than the ones present: "no machine check was seen" is only a claim a reader can trust when they also
// know which detectors were missing, so the watcher says them at every start and again in the since-boot
// answer.

import {
  AER_CORRECTED_FILE,
  DECIMAL_RADIX,
  FIRMWARE_ERROR_TABLES,
  MACHINE_CHECK_CPU_PREFIX,
} from '../constants.ts';
import {
  readNumber,
  type TreeEntry,
  type TreeReader,
} from '../read-tree.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from '../found.ts';
import {
  bufferNotGiven,
  optionalReport,
} from './optional-source-reports.ts';
import { btrfsSourceReport, } from './btrfs-report.ts';
import type {
  OptionalReads,
  Paths,
  SourceReport,
} from '../types.ts';

/**
 What one start found, beyond the reads the caller already made.
 */
type Probes = {
  /**
   Whether the EDAC memory-controller root holds a registered controller.
   */
  readonly edacController: boolean;
  /**
   The pstore root's entries, the absence, or the refusal.
   */
  readonly pstore: Found<readonly TreeEntry[]>;
  /**
   The ACPI tables root's entries, the absence, or the refusal.
   */
  readonly tables: Found<readonly TreeEntry[]>;
  /**
   The value of `dmesg_restrict`, when it could be read.
   */
  readonly dmesgRestrict: Found<number>;
  /**
   PCI device folders that publish AER counters.
   */
  readonly aerDevices: number;
  /**
   The Btrfs sysfs root's answer to being listed.
   */
  readonly btrfs: Found<readonly TreeEntry[]>;
};

/**
 Says what a start could read of the persistent store, in plain words.
 
 @param pstore - the folder's entries, the absence, or the refusal
 
 @returns the sentence the start's inventory holds

 @example
 ```ts
 pstoreDetail(NOT_FOUND,); // 'this machine keeps no persistent store, ...'
 ```
 */
function pstoreDetail(pstore: Found<readonly TreeEntry[]>,): string {
  if (pstore.found) return 'readable, so a crashed kernel\'s record is read at start';
  if (pstore.denied === true) {
    return 'the folder refused this account, so a crashed kernel\'s record is not read; it is readable as root, and a record kept there is what would date the reset';
  }
  return 'this machine keeps no persistent store, so a crashed kernel leaves nothing here';
}

/**
 Says what a start could read of the firmware error tables, in plain words.
 
 @param tables - the folder's entries, the absence, or the refusal
 
 @returns the sentence the start's inventory holds

 @example
 ```ts
 tablesDetail(NOT_FOUND,); // 'this machine publishes no ACPI tables folder, ...'
 ```
 */
function tablesDetail(tables: Found<readonly TreeEntry[]>,): string {
  if (tables.found) {
    /**
     Whether the list holds a table the firmware writes error records into.
     */
    const holdsErrorTable = tables.value
      .some(function isErrorTable({ name, },) {
        return FIRMWARE_ERROR_TABLES.includes(name,);
      },);
    return holdsErrorTable
      ? 'the tables are readable, and the list holds a firmware error table: BERT or ERST is what carries the previous boot\'s errors'
      : 'the tables are readable and the list holds none of BERT, ERST, HEST or EINJ, so this machine has no firmware error record for root to read either';
  }
  if (tables.denied === true) {
    return 'the folder refused this account, so the firmware error tables are not read; they are readable as root, and root\'s own read is what would show a BERT or ERST record';
  }
  return 'this machine publishes no ACPI tables folder, so there is no firmware error record to read';
}

/**
 Runs the cheap probes one start makes.
 
 @param tree - the host being read
 
 @param paths - the locations to probe
 
 @returns what each probe found

 @example
 ```ts
 await probeHost({ tree: liveTree(), paths, },);
 ```
 */
async function probeHost({
  tree,
  paths,
}: Readonly<{
  tree: TreeReader;
  paths: Paths;
}>): Promise<Probes> {
  /**
   The EDAC root's entries, or the absence when there is no such root.
   */
  const edac = await tree.list(paths.edacRoot,);
  /**
   The PCI devices root's entries, or the absence when there is no such root.
   */
  const pci = await tree.list(paths.pciRoot,);
  /**
   The PCI device folders that publish a corrected-error counter.
   Every entry under /sys/bus/pci/devices is a symbolic link, so none of them answers "I am a folder";
   asking each one for its own AER file is what tells a device from anything else in that folder.
   */
  const pciDevices = pci.found ? pci.value : [];
  /**
   Each device's answer to whether it publishes AER counters.
   */
  const aerPresence = await Promise.all(pciDevices.map(async function publishes(device,) {
    return await tree.exists(`${paths.pciRoot}/${device.name}/${AER_CORRECTED_FILE.name}`,);
  },));
  /**
   The pstore root's entries, or the absence when it cannot be read.
   */
  const pstore = await tree.list(paths.pstoreRoot,);
  /**
   The ACPI tables root's entries, or the absence when it cannot be listed.
   */
  const tables = await tree.list(paths.acpiTablesRoot,);
  /**
   The `dmesg_restrict` file's text, when it can be read.
   */
  const restrict = await tree.read(paths.dmesgRestrict,);
  /**
   The Btrfs sysfs root's entries, or the absence when it cannot be listed.
   */
  const btrfs = await tree.list(paths.btrfsRoot,);
  return {
    edacController: edac.found
      && edac.value
        .some(function isController(entry,) {
          return entry.isDirectory
            && entry.name
              .startsWith('mc',);
        },),
    pstore,
    tables,
    dmesgRestrict: restrict.found
      ? readNumber({
        text: restrict.value,
        base: DECIMAL_RADIX,
      },)
      : { found: false, },
    aerDevices: aerPresence.filter(function publishes(present,) {
      return present;
    },)
      .length,
    btrfs,
  };
}

/**
 Says which state a source whose only reader is a folder is in: read when it was listed, refused when the
 operating system denied the list, and not given when this machine has no such folder.
 
 @param listed - the folder's entries, or the absence
 
 @returns the state the inventory reports

 @example
 ```ts
 stateOfProbe(DENIED,); // 'not-permitted'
 ```
 */
function stateOfProbe(listed: Found<readonly TreeEntry[]>,): SourceReport['state'] {
  if (listed.found) return 'read';
  return listed.denied === true ? 'not-permitted' : 'not-given';
}

/**
 The order a start names the states of its sources in: what it read, what went wrong, what it was not given,
 what this machine does not have, and the two rare answers a refused read and an empty one take.
 */
export const SOURCE_STATE_ORDER: readonly SourceReport['state'][] = [
  'read',
  'failed',
  'not-given',
  'absent',
  'not-permitted',
  'not-configured',
] as const satisfies readonly SourceReport['state'][];

/**
 Inventories every source of a CPU or memory sign.
 
 @param tree - the host being read
 
 @param paths - the locations to read
 
 @param commandPath - looks a command up on the account's search path
 
 @param machineCheckCpus - CPUs whose machine-check folder the walk read, or the absence when the tree is
 
 @param bootTailLines - records the previous boot's tail read returned, or the absence when this caller read none
 
 @param optional - what a start's run of each optional command gave; a source whose entry is the absence had no command named for it
 
 @returns one report per source, in the order the README lists them

 @example
 ```ts
 await surveySources({ tree, paths, commandPath, machineCheckCpus, bootTailLines, optional: {}, },);
 ```
 */
export async function surveySources({
  tree,
  paths,
  commandPath,
  machineCheckCpus,
  bootTailLines,
  optional,
}: Readonly<{
  tree: TreeReader;
  paths: Paths;
  commandPath: (name: string) => Promise<Found<string>>;
  machineCheckCpus: Found<number>;
  bootTailLines: Found<number>;
  optional: OptionalReads;
}>): Promise<readonly SourceReport[]> {
  /**
   What the cheap probes found.
   */
  const probes = await probeHost({
    tree,
    paths,
  },);
  /**
   Whether the journal can be read at all, which decides four of the reports.
   */
  const hasJournalctl = (await commandPath('journalctl',)).found;
  /**
   Whether `smartctl` is on the account's path, which decides whether a drive's error log is a source this
   machine has at all when the unit names no command for it.
   */
  const hasSmartctl = (await commandPath('smartctl',)).found;
  /**
   Whether `zpool` is on the account's path, which decides whether the watcher can run pool status.
   */
  const hasZpool = (await commandPath(paths.zpoolStatus[0] ?? '',)).found;
  /**
   What the unit's command for a drive's own error log gave, when it named one.
   */
  const driveRead = optional['drive-error-log'];
  /**
   The drive-error-log report: the unit's command decides it, and `smartctl`'s presence decides the one
   answer its absence would take.
   */
  const driveReport: Readonly<{
    state: SourceReport['state'];
    detail: string;
  }> = (!driveRead.found) && (!hasSmartctl)
    ? {
      state: 'absent',
      detail: 'smartctl is not installed and the unit named no command for this source, so nothing on this machine reads a drive\'s own error log',
    }
    : optionalReport({
      read: driveRead,
      whenNotGiven: 'smartctl is installed but needs root to open the device; set HARDWARE_ERROR_WATCH_DRIVE_ERROR_LOG_COMMAND to a command that can read it',
      whenAnswered: 'the command the unit named answered, so its output is recorded verbatim as one finding for a person to read',
    },);
  /**
   The Btrfs source's state and sentence, read from the root listing the probes took.
   */
  const btrfsReport = btrfsSourceReport(probes.btrfs,);
  return [
    {
      id: 'journal-kernel',
      what: 'The kernel\'s own log lines, including every decoded machine check and every driver error record',
      reader: 'journalctl --system --output=json, followed live and read back over the start lookback',
      privilege: 'account',
      state: hasJournalctl ? 'read' : 'absent',
      detail: hasJournalctl
        ? 'read; the journal is capped at 50 MB on this host, and this boot\'s kernel lines begin about twenty seconds after userspace, so early boot and old events are missing from it'
        : 'journalctl is not on the account\'s path, so the kernel\'s lines cannot be read at all',
    },
    {
      id: 'journal-coredump',
      what: 'systemd-coredump\'s record of a process that died on a signal, which is how an abort inside a test container reaches this journal',
      reader: 'the same journal reader, reading systemd-coredump\'s `Process N (comm) of user U terminated abnormally with signal` lines',
      privilege: 'account',
      state: hasJournalctl ? 'read' : 'absent',
      detail: 'counted as an observed finding, never as hard evidence and never as a critical notification',
    },
    {
      id: 'interrupts',
      what: 'The MCE, MCP, THR and DFR rows of /proc/interrupts, summed over every CPU',
      reader: 'a read of /proc/interrupts every minute',
      privilege: 'account',
      state: (await tree.exists(paths.interrupts,)) ? 'read' : 'absent',
      detail: 'a counter does not depend on what the journal kept; MCP counts the kernel\'s polling timer, not errors',
    },
    {
      id: 'machine-check-sysfs',
      what: 'The MCA banks\' own error counters and the switches that decide whether corrected errors are reported at all',
      reader: 'a walk of /sys/devices/system/machinecheck/machinecheck<CPU>/, every block\'s error_count and every bank\'s mask',
      privilege: 'account',
      state: machineCheckCpus.found ? 'read' : 'absent',
      detail: machineCheckCpus.found
        ? `${String(machineCheckCpus.value,)} CPUs walked; on AMD a umc_*/dram_ecc counter is the closest thing to a memory-error counter without ECC`
        : 'this kernel publishes no machine-check sysfs tree',
    },
    {
      id: 'edac',
      what: 'The EDAC memory controllers\' corrected and uncorrected error counts',
      reader: 'a read of /sys/devices/system/edac/mc/mc*/ce_count and ue_count',
      privilege: 'account',
      state: probes.edacController ? 'read' : 'absent',
      detail: probes.edacController
        ? 'a memory controller is registered, so its counts are read'
        : 'no memory controller is registered under /sys/devices/system/edac, so the kernel exposes no corrected or uncorrected ECC count at all: a memory error on this machine can only be seen by its effects',
    },
    {
      id: 'pcie-aer',
      what: 'Each PCIe device\'s corrected and uncorrectable error counters, which a wrong clock or memory path can raise',
      reader: 'a read of aer_dev_correctable, aer_dev_fatal and aer_dev_nonfatal under every device in /sys/bus/pci/devices',
      privilege: 'account',
      state: probes.aerDevices > 0 ? 'read' : 'absent',
      detail: `${String(probes.aerDevices,)} devices publish AER counters; a rising TOTAL_ERR_COR is a link that recovered, and a rising TOTAL_ERR_FATAL or TOTAL_ERR_NONFATAL is a transfer the link could not deliver`,
    },
    {
      id: 'reset-heartbeat',
      what: 'Whether the machine went down without a clean shutdown, and when it was last alive',
      reader: 'this watcher\'s heartbeat file compared with /proc/sys/kernel/random/boot_id, /proc/stat btime and the previous boot\'s journal tail',
      privilege: 'account',
      state: (bootTailLines.found && (bootTailLines.value > 0)) ? 'read' : 'not-configured',
      detail: bootTailLines.found
        ? (bootTailLines.value > 0
          ? `${String(bootTailLines.value,)} lines of the previous boot were read; a boot that ends cleanly ends with systemd-shutdown and Journal stopped`
          : 'the journal holds no previous boot on this machine, so a reset can be dated only from the heartbeat')
        : 'this answer read no previous boot\'s journal, so it cannot say how that boot ended; the state a start wrote carries the verdict it reached',
    },
    {
      id: 'pstore',
      what: 'A crashed kernel\'s last words, kept by firmware (ramoops or ERST) across the reset',
      reader: 'a read of /sys/fs/pstore/',
      privilege: 'root',
      state: stateOfProbe(probes.pstore,),
      detail: pstoreDetail(probes.pstore,),
    },
    {
      id: 'kernel-buffer',
      what: 'The kernel\'s ring buffer, which holds lines the journal never stored or pushed out',
      reader: 'the command the unit names for it (`dmesg`, or `sudo --non-interactive dmesg`), read at every start and every counter pass under a deadline, because `dmesg` needs root to read the buffer while `dmesg_restrict` is 1',
      privilege: 'root',
      ...optionalReport({
        read: optional['kernel-buffer'],
        whenNotGiven: bufferNotGiven(probes.dmesgRestrict,),
        whenAnswered: 'the command the unit named answered, so every line it printed was classified as the kernel\'s own record and carries the kernel\'s own stamp, and it is read again at every counter pass',
      },),
    },
    {
      id: 'acpi-error-tables',
      what: 'The firmware error tables: BERT (the previous boot\'s errors) and ERST (a persistent error log)',
      reader: 'a read of /sys/firmware/acpi/tables/',
      privilege: 'root',
      state: stateOfProbe(probes.tables,),
      detail: tablesDetail(probes.tables,),
    },
    {
      id: 'drive-error-log',
      what: 'A drive\'s own error log and media-error count, which a wrong memory path can raise without the kernel logging anything',
      reader: 'smartctl --xall on the device, or an optional command the unit names',
      privilege: 'root',
      ...driveReport,
    },
    {
      id: 'zfs-pool-health',
      what: 'The pool\'s own health line, which names a pool that is degraded, faulted or unavailable',
      reader: 'the first line of `zpool status -x`, read at every counter pass',
      privilege: 'account',
      state: hasZpool ? 'read' : 'absent',
      detail: hasZpool
        ? 'read every minute; the first line says "all pools are healthy" only when no pool needs attention, and a first reading that is not clean or any later change is recorded as hard evidence'
        : 'zpool is not on the account\'s path, so the pool health line cannot be read at all',
    },
    {
      id: 'btrfs-error-stats',
      what: 'Every Btrfs filesystem\'s per-device error counters, which a wrong memory path or a failing device raises',
      reader: 'the non-zero lines of /sys/fs/btrfs/*/devinfo/*/error_stats, read at every counter pass',
      privilege: 'account',
      ...btrfsReport,
    },
    {
      id: 'zfs-pool-errors',
      what: 'The pool\'s own checksum and I/O error counters and its event log',
      reader: 'zpool status and zpool events through libzfs, or an optional command the unit names',
      privilege: 'root',
      ...optionalReport({
        read: optional['zfs-pool-errors'],
        whenNotGiven: 'the watcher reads the first line of zpool status -x at every counter pass and the pool\'s kernel log lines; its deeper per-vdev counters and event log are left to an optional command (HARDWARE_ERROR_WATCH_POOL_ERROR_COUNTERS_COMMAND)',
        whenAnswered: 'the command the unit named answered, so its output is recorded verbatim as one finding for a person to read',
      },),
    },
    {
      id: 'mcelog-device',
      what: '/dev/mcelog, the record stream mcelog and rasdaemon read',
      reader: 'mcelog, rasdaemon',
      privilege: 'root',
      state: 'absent',
      detail: 'this kernel is built without CONFIG_X86_MCELOG_LEGACY (the running kernel\'s .config has the symbol unset), so the character device does not exist and neither tool can work here',
    },
    {
      id: 'rasdaemon',
      what: 'A daemon that records machine checks, AER and memory errors into a database',
      reader: 'rasdaemon and ras-mc-ctl',
      privilege: 'root',
      state: (await commandPath('rasdaemon',)).found ? 'not-given' : 'absent',
      detail: 'rasdaemon and mcelog are not in this machine\'s package database, and neither is installed',
    },
  ];
}

/**
 Names the sources in one state, in the inventory's own order, for the start's lines and the since-boot answer.
 
 @param reports - the start's inventory
 
 @param state - the state whose sources are wanted
 
 @returns their ids

 @example
 ```ts
 sourcesWithState({ reports, state: 'not-given', },); // ['pstore', 'kernel-buffer']
 ```
 */
export function sourcesWithState({
  reports,
  state,
}: Readonly<{
  reports: readonly SourceReport[];
  state: SourceReport['state'];
}>): readonly string[] {
  return reports
    .filter(function isInState(report,) {
      return report.state === state;
    },)
    .map(function toId(report,) {
      return report.id;
    },);
}

/**
 Names the CPUs' machine-check folders, so a caller can tell an absent tree from an empty one.
 
 @param listed - one machine-check root's entries
 
 @returns the folder names, one per CPU

 @example
 ```ts
 machineCheckFolders(listed,); // ['machinecheck0', 'machinecheck1']
 ```
 */
export function machineCheckFolders(listed: Found<readonly TreeEntry[]>): readonly string[] {
  return (listed.found ? listed.value : [])
    .filter(function isCpuFolder(entry,) {
      return entry.isDirectory
        && entry.name
          .startsWith(MACHINE_CHECK_CPU_PREFIX,);
    },)
    .map(function toName(entry,) {
      return entry.name;
    },);
}
