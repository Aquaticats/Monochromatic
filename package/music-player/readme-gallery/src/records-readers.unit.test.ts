/**
 Tests for the AVIF record's reader: a missing record reads as one with no images, a written one reads back whole, and a
 file that is not the record is refused.

 @module
 */

import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readAvifRecordOrNone, } from './records-readers.ts';

/**
 One entry as the AVIF command writes it.
 */
const ENTRY = {
  chosen: { bytes: 5, score: 100, settings: { kind: 'lossless', }, },
  measurements: [{ bytes: 5, score: 100, settings: { kind: 'lossless', }, },],
  name: 'desktop-library-two-pane-light',
};

await describe({
  name: readAvifRecordOrNone.name,
  children: [
    it({
      name: 'reads a missing record as one with no images',
      fn: async () => {
        await using scratch = await mkdtempDisposable(join(scratchRoot(), 'avif-record-',),);
        const record = await readAvifRecordOrNone(join(scratch.path, 'avif-measurements.json',),);
        expect(record.images.length,).toBe(0,);
      },
    },),
    it({
      name: 'reads a written record back whole',
      fn: async () => {
        await using scratch = await mkdtempDisposable(join(scratchRoot(), 'avif-record-',),);
        const path = join(scratch.path, 'avif-measurements.json',);
        await writeFile(path, JSON.stringify({ images: [ENTRY,], },),);
        const record = await readAvifRecordOrNone(path,);
        expect(record.images[0]?.name,).toBe(ENTRY.name,);
        expect(record.images[0]?.chosen.bytes,).toBe(ENTRY.chosen.bytes,);
      },
    },),
    it({
      name: 'refuses an entry without its kept measurement, naming the file',
      fn: async () => {
        await using scratch = await mkdtempDisposable(join(scratchRoot(), 'avif-record-',),);
        const path = join(scratch.path, 'avif-measurements.json',);
        await writeFile(path, JSON.stringify({ images: [{ measurements: [], name: ENTRY.name, },], },),);
        let caught: unknown;
        try {
          await readAvifRecordOrNone(path,);
        }
        catch (error) {
          caught = error;
        }
        expect((caught as Error).message,).toContain(path,);
      },
    },),
  ],
},);
