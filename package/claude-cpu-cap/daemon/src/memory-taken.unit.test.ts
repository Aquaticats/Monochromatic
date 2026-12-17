import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  arcValue,
  gibText,
  kilobytesOf,
  readMemoryTaken,
} from '../dist/final/node/index.mjs';
import {
  makeHost,
  writeMeminfo,
} from './test-fixture.ts';

/**
 Total memory these controls' host reports, in kB: 64 GiB.
 */
const TOTAL_KB = 67_108_864;

/**
 kB in one MiB, so a MiB quantity can be written from a memory reading.
 */
const KIB_PER_MIB = 1_024;

await describe({
  name: 'memory-taken',
  children: [
    it({
      name: 'kilobytesOf reads the number of a named meminfo field and answers NOT_MEASURED without one',
      fn: async function fields(): Promise<void> {
        /**
         A file shaped like `meminfo`, whose fields are aligned with spacing.
         */
        const text = 'MemFree:        1048576 kB\nMemTotal:       67108864 kB\nMemAvailable:   50331648 kB\n';
        expect(kilobytesOf({ text, field: 'MemTotal:', },),).toBe(TOTAL_KB,);
        expect(kilobytesOf({ text, field: 'MemAvailable:', },),).toBe(50_331_648,);
        expect(kilobytesOf({ text, field: 'SwapTotal:', },),).toBeNaN();
        expect(kilobytesOf({ text: '', field: 'MemTotal:', },),).toBeNaN();
      },
    },),
    it({
      name: 'arcValue reads the third column of a named arcstats row and answers NOT_MEASURED without one',
      fn: async function arc(): Promise<void> {
        /**
         A file shaped like ZFS `arcstats`, whose columns are aligned with spacing.
         */
        const text = 'name                            type data\n'
          + 'hits                            4    900\n'
          + 'size                            4    10737418240\n'
          + 'c_min                           4    2070373888\n';
        expect(arcValue({ text, name: 'size', },),).toBe(10_737_418_240,);
        expect(arcValue({ text, name: 'c_min', },),).toBe(2_070_373_888,);
        // A row that is not there answers `NaN`, which `expect` cannot compare, so the test asks it by its own name.
        expect(arcValue({ text, name: 'c_max', },),).toBeNaN();
        expect(arcValue({ text: '', name: 'size', },),).toBeNaN();
      },
    },),
    it({
      name: 'the memory a pass reads is the room MemAvailable plus the ZFS ARC above its minimum, and the taken percent of it',
      fn: async function taken(): Promise<void> {
        await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
        const { root, paths, } = host;
        // A quarter of the host is available, and this fixture has no ZFS at all.
        await writeMeminfo({
          root,
          totalKb: TOTAL_KB,
          availableKb: TOTAL_KB / 4,
        },);
        const memory = await readMemoryTaken({ procRoot: paths.procRoot, },);
        expect(memory.takenPercent,).toBe(75,);
        expect(memory.arcAboveMinMib,).toBe(0,);
        expect(memory.totalMib,).toBe(TOTAL_KB / KIB_PER_MIB,);
        expect(memory.availableMib,).toBe(TOTAL_KB / KIB_PER_MIB / 4,);
        expect(memory.roomMib,).toBe(memory.availableMib,);
        expect(gibText(memory.totalMib,),).toBe('64.0',);
      },
    },),
    it({
      name: 'a meminfo without MemTotal or MemAvailable is an error, because the host cannot be judged at all',
      fn: async function unjudgeable(): Promise<void> {
        await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
        const { root, paths, } = host;
        await writeMeminfo({
          root,
          totalKb: 0,
          availableKb: TOTAL_KB / 4,
        },);
        await expect(readMemoryTaken({ procRoot: paths.procRoot, },),).rejects.toThrow('the host\'s memory cannot be judged',);
      },
    },),
  ],
},);
