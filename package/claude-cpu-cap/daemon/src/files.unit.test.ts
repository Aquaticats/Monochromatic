import {
  mkdtempDisposable,
  type DisposableTempDir,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { ABSENT, } from './constants.ts';
import {
  firstFieldOf,
  isAllDigits,
  isMissingFile,
  pathExists,
  readMicroWatts,
  readMilliCelsius,
  readRpm,
  readTextOrEmpty,
  textAfterLinePrefix,
} from './files.ts';

/**
 Creates a directory holding one sensor file, removed when the caller's scope
 ends.

 @param name - file name
 @param text - file contents

 @returns the directory, which owns its own removal
 */
async function sensorDir({ name, text, }: Readonly<{ name: string; text: string; }>,): Promise<DisposableTempDir> {
  /**
   Fresh directory so cases cannot share files.
   */
  const directory = await mkdtempDisposable(join(scratchRoot(), 'cpu-cap-files-',),);
  await writeFile(join(directory.path, name,), text,);
  return directory;
}

await describe({
  name: 'files',
  children: [
    describe({
      name: isMissingFile.name,
      children: [
        it({
          name: 'is true only for an error with code ENOENT',
          fn: async function onlyEnoent() {
            expect(
              isMissingFile(Object.assign(new Error('x',), { code: 'ENOENT', },),),
            ).toBe(true,);
            expect(
              isMissingFile(Object.assign(new Error('x',), { code: 'EACCES', },),),
            ).toBe(false,);
            expect(
              isMissingFile(new Error('x',),),
            ).toBe(false,);
            expect(isMissingFile('ENOENT',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: readTextOrEmpty.name,
      children: [
        it({
          name: 'reads an existing file and answers an empty string for a missing one',
          fn: async function readsOrEmpty() {
            /**
             Directory with one file.
             */
            await using directory = await sensorDir({ name: 'a', text: 'hello', },);
            const dir = directory.path;
            expect(
              await readTextOrEmpty(join(dir, 'a',),),
            ).toBe('hello',);
            expect(
              await readTextOrEmpty(join(dir, 'b',),),
            ).toBe(ABSENT,);
          },
        },),
        it({
          name: 'rethrows failures other than a missing file',
          fn: async function rethrows() {
            /**
             A directory path, which cannot be read as a file.
             */
            await using directory = await sensorDir({ name: 'a', text: 'x', },);
            const dir = directory.path;
            await expect(readTextOrEmpty(dir,),).rejects.toThrow('EISDIR',);
          },
        },),
      ],
    },),
    describe({
      name: pathExists.name,
      children: [
        it({
          name: 'is true for an existing file or directory and false for a missing one',
          fn: async function existsOrNot() {
            /**
             Directory with one file.
             */
            await using directory = await sensorDir({ name: 'a', text: 'x', },);
            const dir = directory.path;
            /**
             Path of the existing file.
             */
            const existing = join(dir, 'a',);
            /**
             Path of a file that was never written.
             */
            const missing = join(dir, 'b',);
            expect(await pathExists(dir,),).toBe(true,);
            expect(await pathExists(existing,),).toBe(true,);
            expect(await pathExists(missing,),).toBe(false,);
          },
        },),
        it({
          name: 'rethrows failures other than a missing path',
          fn: async function rethrowsOther() {
            /**
             A path that continues past a regular file, which fails with ENOTDIR instead of ENOENT.
             */
            await using directory = await sensorDir({ name: 'a', text: 'x', },);
            const dir = directory.path;
            /**
             Path that continues past the file.
             */
            const belowFile = join(dir, 'a', 'b',);
            await expect(pathExists(belowFile,),).rejects.toThrow('ENOTDIR',);
          },
        },),
      ],
    },),
    describe({
      name: 'unit conversion',
      children: [
        it({
          name: 'readMilliCelsius converts millidegrees to one-decimal degrees and is empty without a sensor',
          fn: async function milliCelsius() {
            /**
             Directory with a temperature input.
             */
            await using directory = await sensorDir({ name: 'temp1_input', text: '61500\n', },);
            const dir = directory.path;
            expect(await readMilliCelsius({ dir, name: 'temp1_input', },),).toBe('61.5',);
            expect(await readMilliCelsius({ dir, name: 'temp9_input', },),).toBe(ABSENT,);
            expect(await readMilliCelsius({ dir: ABSENT, name: 'temp1_input', },),).toBe(ABSENT,);
          },
        },),
        it({
          name: 'readRpm formats whole revolutions per minute, keeps a stopped fan at 0 and is empty without a sensor',
          fn: async function revolutions() {
            /**
             Directory with a fan input.
             */
            await using directory = await sensorDir({ name: 'fan1_input', text: '1509\n', },);
            const dir = directory.path;
            /**
             Directory with a fan input of a header with no fan plugged in.
             */
            await using stoppedDirectory = await sensorDir({ name: 'fan2_input', text: '0\n', },);
            const stopped = stoppedDirectory.path;
            expect(await readRpm({ dir, name: 'fan1_input', },),).toBe('1509',);
            expect(await readRpm({ dir: stopped, name: 'fan2_input', },),).toBe('0',);
            expect(await readRpm({ dir, name: 'fan9_input', },),).toBe(ABSENT,);
            expect(await readRpm({ dir: ABSENT, name: 'fan1_input', },),).toBe(ABSENT,);
          },
        },),
        it({
          name: 'readMicroWatts converts microwatts to one-decimal watts and is empty without a sensor',
          fn: async function microWatts() {
            /**
             Directory with a power input.
             */
            await using directory = await sensorDir({ name: 'power1_average', text: '12340000\n', },);
            const dir = directory.path;
            expect(await readMicroWatts({ dir, name: 'power1_average', },),).toBe('12.3',);
            expect(await readMicroWatts({ dir, name: 'power9_average', },),).toBe(ABSENT,);
            expect(await readMicroWatts({ dir: ABSENT, name: 'power1_average', },),).toBe(ABSENT,);
          },
        },),
        it({
          name: 'reads garbage or blank sensor content as an empty field instead of NaN or zero',
          fn: async function garbageContent() {
            /**
             Directory whose three sensor files hold text that is not a finite number.
             */
            await using garbage = await sensorDir({ name: 'temp1_input', text: 'not-a-number\n', },);
            const dir = garbage.path;
            await writeFile(join(dir, 'fan1_input',), 'not-a-number\n',);
            await writeFile(join(dir, 'power1_average',), 'not-a-number\n',);
            expect(await readMilliCelsius({ dir, name: 'temp1_input', },),).toBe(ABSENT,);
            expect(await readRpm({ dir, name: 'fan1_input', },),).toBe(ABSENT,);
            expect(await readMicroWatts({ dir, name: 'power1_average', },),).toBe(ABSENT,);
            await using blank = await sensorDir({ name: 'temp1_input', text: '\n', },);
            const blankDir = blank.path;
            await writeFile(join(blankDir, 'fan1_input',), '\n',);
            await writeFile(join(blankDir, 'power1_average',), 'Infinity\n',);
            expect(await readMilliCelsius({ dir: blankDir, name: 'temp1_input', },),).toBe(ABSENT,);
            expect(await readRpm({ dir: blankDir, name: 'fan1_input', },),).toBe(ABSENT,);
            expect(await readMicroWatts({ dir: blankDir, name: 'power1_average', },),).toBe(ABSENT,);
          },
        },),
        it({
          name: 'textAfterLinePrefix reads the first line that starts with a field name, and firstFieldOf reads its number',
          fn: async function kernelFields() {
            /**
             A file shaped like `meminfo`, whose fields are aligned with spacing.
             */
            const text = 'MemFree:        1048576 kB\nMemTotal:       67108864 kB\nMemAvailable:   50331648 kB\n';
            expect(textAfterLinePrefix({ text, prefix: 'MemTotal:', },),).toBe('67108864 kB',);
            expect(textAfterLinePrefix({ text, prefix: 'SwapTotal:', },),).toBe(ABSENT,);
            expect(
              firstFieldOf(textAfterLinePrefix({ text, prefix: 'MemAvailable:', },),),
            ).toBe('50331648',);
            expect(firstFieldOf('',),).toBe(ABSENT,);
          },
        },),
        it({
          name: 'isAllDigits is true only for a nonempty run of ASCII digits, never for a sign, a letter or a full-width digit',
          fn: async function digits() {
            expect(isAllDigits('4242',),).toBe(true,);
            expect(isAllDigits('',),).toBe(false,);
            expect(isAllDigits('4a',),).toBe(false,);
            // A full-width digit is a digit to `Number.isInteger` after coercion, and not one to a proc entry's name.
            expect(isAllDigits('４',),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
