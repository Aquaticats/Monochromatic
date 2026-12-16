/**
 Cheap probes and plain-word details for the start's source inventory.

 @module
 */

import {
  AER_CORRECTED_FILE,
  DECIMAL_RADIX,
  FIRMWARE_ERROR_TABLES,
} from '../constants.ts';
import {
  readNumber,
  type TreeEntry,
  type TreeReader,
} from '../read-tree.ts';
import type { Found, } from '../found.ts';
import type {
  Paths,
  SourceReport,
} from '../types.ts';

/**
 What one start found, beyond the reads the caller already made.
 */
export type Probes = {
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
export function pstoreDetail(pstore: Found<readonly TreeEntry[]>,): string {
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
export function tablesDetail(tables: Found<readonly TreeEntry[]>,): string {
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
export async function probeHost({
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
export function stateOfProbe(listed: Found<readonly TreeEntry[]>,): SourceReport['state'] {
  if (listed.found) return 'read';
  return listed.denied === true ? 'not-permitted' : 'not-given';
}
