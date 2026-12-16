// Reads the PCIe advanced-error-reporting counters the kernel keeps per device.
//
// Each device under /sys/bus/pci/devices that is AER capable publishes three files, and the ABI documents
// them as `aer_dev_correctable`, `aer_dev_fatal` and `aer_dev_nonfatal`
// (`Documentation/ABI/testing/sysfs-bus-pci-devices-aer_stats`, fetched 2026-11-29): each line is a field
// name and a count, and the last line is that file's total. The corrected file's fields are the ones the
// link recovered from; the other two are transfer errors the link could not deliver, so they are kept apart
// from the corrected counts and reported with their own reason. The same ABI page says a device may show
// every counter at zero when its link partner is the one that saw the errors, which is why the walk reads
// every device rather than the one that looks suspicious.

import {
  AER_CORRECTED_FILE,
  AER_UNCORRECTABLE_FILES,
  DECIMAL_RADIX,
  PCI_DEVICES_ROOT,
} from '../constants.ts';
import { WHITESPACE, } from '../classify-patterns.ts';
import {
  entriesOf,
  readNumber,
  type TreeReader,
} from '../read-tree.ts';
import type { CounterReading, } from '../types.ts';

/**
 Reads one AER file's counters.
 
 @param tree - the host being read
 
 @param folder - the device's sysfs folder
 
 @param file - the file name, and the word its counters are named with
 
 @param device - the device's name, for the counter's name
 
 @returns one reading for the file's total and one for each field that is not zero

 @example
 ```ts
 await readAerFile({ tree, folder, file: { name: 'aer_dev_fatal', kind: 'fatal' }, device: '0000:01:00.0', },);
 ```
 */
async function readAerFile({
  tree,
  folder,
  file,
  device,
}: Readonly<{
  tree: TreeReader;
  folder: string;
  file: Readonly<{
    name: string;
    kind: string;
  }>;
  device: string;
}>): Promise<readonly CounterReading[]> {
  /**
   The file's text, or the absence when this device publishes none.
   */
  const text = await tree.read(`${folder}/${file.name}`,);
  if (!text.found) return [];
  /**
   The counters that parsed, one per field the file prints.
   */
  const readings: CounterReading[] = [];
  for (const line of text.value
    .split('\n',)) {
    /**
     The line's words, as the AER file prints them.
     */
    const words = line.trim()
      .split(WHITESPACE,);
    // A field name can hold a space (`Malformed TLP`, `Completion Timeout`, `Receiver Error`), so the count
    // is the last word and everything before it is the field's name.
    if (words.length < 2) continue;
    /**
     The line's count, the last word.
     */
    const count = words.at(-1,);
    /**
     The field's name, every word before the count.
     */
    const field = words.slice(
      0,
      -1,
    )
      .join(' ',);
    if ((field === '') || (count === undefined)) continue;
    /**
     The field's count, when the text holds a number.
     */
    const value = readNumber({
      text: count,
      base: DECIMAL_RADIX,
    },);
    if (!value.found) continue;
    // A field at zero says nothing this watcher can act on; the total is kept whether or not it is zero,
    // so the since-boot answer can show it and a rise is visible against it.
    if ((value.value === 0) && (!field.startsWith('TOTAL_ERR_',))) continue;
    readings.push({
      name: `${device}/${file.kind}/${field}`,
      value: value.value,
    },);
  }
  return readings;
}

/**
 Reads every device's AER counters, corrected and uncorrectable.
 
 @param tree - the host being read
 
 @param root - the PCI devices root, overridable so a test can point at a recorded host
 
 @returns one reading per device, file and field, and how many devices were walked

 @example
 ```ts
 await readAerCounters({ tree: liveTree(), },);
 ```
 */
export async function readAerCounters({
  tree,
  root = PCI_DEVICES_ROOT,
}: Readonly<{
  tree: TreeReader;
  root?: string;
}>): Promise<Readonly<{
  devices: number;
  counters: readonly CounterReading[];
  uncorrectable: readonly CounterReading[];
}>> {
  /**
   The corrected-error readings gathered so far.
   */
  const counters: CounterReading[] = [];
  /**
   The fatal and nonfatal readings gathered so far.
   */
  const uncorrectable: CounterReading[] = [];
  /**
   How many devices published a counter, in a property so the count grows without a root `let`.
   */
  const walked = { devices: 0, };
  /**
   The PCI device folders, one per device on the bus.
   Their entries are symbolic links, so a device is recognised by the files it publishes, never by the
   entry's own type: on this machine every one of the eighteen devices answered that question wrongly.
   */
  const entries = entriesOf(await tree.list(root,),);
  for (const entry of entries) {
    /**
     The device's sysfs folder.
     */
    const folder = `${root}/${entry.name}`;
    /**
     The corrected readings this device published.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one device at a time; a few dozen devices, and the walk's order stays stable. */
    const corrected = await readAerFile({
      tree,
      folder,
      file: AER_CORRECTED_FILE,
      device: entry.name,
    },);
    /**
     Whether this entry published any AER file at all.
     */
    let published = corrected.length > 0;
    counters.push(...corrected,);
    for (const file of AER_UNCORRECTABLE_FILES) {
      /**
       The uncorrectable readings this device published from one file.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- two files per device, a few dozen devices; a serial read keeps the walk's order stable. */
      const readings = await readAerFile({
        tree,
        folder,
        file,
        device: entry.name,
      },);
      if (readings.length > 0) published = true;
      uncorrectable.push(...readings,);
    }
    if (published) walked.devices += 1;
  }
  return {
    devices: walked.devices,
    counters,
    uncorrectable,
  };
}
