import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readAerCounters, } from './pci-aer-counters.ts';
import { recordedHost, } from '../test-host.ts';

/**
 One device's three AER files, shaped as this machine's kernel writes them: a field name, a space, a count,
 and the file's total last.
 */
const DEVICE_FILES: Readonly<Record<string, string>> = {
  '/sys/pci/0000:01:00.0/aer_dev_correctable': 'RxErr 0\nBadTLP 0\nTOTAL_ERR_COR 0\n',
  '/sys/pci/0000:01:00.0/aer_dev_fatal': 'Undefined 0\nMalformed TLP 3\nTOTAL_ERR_FATAL 3\n',
  '/sys/pci/0000:01:00.0/aer_dev_nonfatal': 'Undefined 0\nTOTAL_ERR_NONFATAL 0\n',
};

await describe({
  name: readAerCounters.name,
  children: [
    it({
      name: 'keeps every total, keeps a field only when it is not zero, and names each counter with its file',
      fn: async function reads() {
        const aer = await readAerCounters({
          tree: recordedHost(DEVICE_FILES,).tree,
          root: '/sys/pci',
        },);
        expect(aer.devices,).toBe(1,);
        expect(aer.counters,).toEqual([{ name: '0000:01:00.0/corrected/TOTAL_ERR_COR', value: 0, },],);
        expect(aer.uncorrectable,).toEqual([
          { name: '0000:01:00.0/fatal/Malformed TLP', value: 3, },
          { name: '0000:01:00.0/fatal/TOTAL_ERR_FATAL', value: 3, },
          { name: '0000:01:00.0/nonfatal/TOTAL_ERR_NONFATAL', value: 0, },
        ],);
      },
    },),
    it({
      name: 'reads a device whose entry is a symbolic link, which is how /sys/bus/pci/devices lists every device',
      fn: async function symlinked() {
        const aer = await readAerCounters({
          tree: {
            ...recordedHost(DEVICE_FILES,).tree,
            list: async function list() {
              return {
                found: true as const,
                value: [{ name: '0000:01:00.0', isDirectory: false, },],
              };
            },
          },
          root: '/sys/pci',
        },);
        expect(aer.devices,).toBe(1,);
        expect(aer.uncorrectable,).toHaveLength(3,);
      },
    },),
    it({
      name: 'answers nothing when no device publishes an AER file',
      fn: async function absent() {
        const aer = await readAerCounters({
          tree: recordedHost({},).tree,
          root: '/sys/pci',
        },);
        expect(aer.devices,).toBe(0,);
        expect(aer.counters,).toEqual([],);
        expect(aer.uncorrectable,).toEqual([],);
      },
    },),
  ],
},);
