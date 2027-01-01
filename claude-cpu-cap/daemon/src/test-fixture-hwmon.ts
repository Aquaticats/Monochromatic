/**
 The hwmon tree a fixture host carries: eight driver entries resembling the 7950X machine this package was built on, so a pass
 reads sensors instead of the host's own.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  EXPECTED_CORES,
} from '../dist/final/node/index.mjs';

/**
 Digits in a per-core energy label (`Ecore000`).
 */
const CORE_LABEL_DIGITS = 3;

/**
 One file name with its contents, as `Object.entries()` yields it.
 */
type FileEntry = readonly [
  string,
  string
];

/**
 Writes the files of one hwmon entry.

 @param dir - entry directory
 
 @param files - file names with their contents
 */
async function writeEntry({
  dir,
  files,
}: Readonly<{
  dir: string;
  files: Readonly<Record<string, string>>
}>,): Promise<void> {
  await mkdir(
    dir,
    { recursive: true, },
  );
  await Promise.all(Object.entries(files,)
    .map(async function writeOne([name, text,]: FileEntry,) {
      await writeFile(
        join(
          dir,
          name,
        ),
        text,
      );
    },),);
}

/**
 Writes the fixture's whole hwmon tree under one root.

 @param root - root of the fixture host

 @example
 ```ts
 await writeSensors({ root, },);
 ```
 */
export async function writeSensors({ root, }: Readonly<{ root: string }>,): Promise<void> {
  /**
   Per-core energy counter files, one label and one input each.
   */
  const coreFiles: Record<string, string> = Object.fromEntries(
    Array.from(
      { length: EXPECTED_CORES, },
      function coreEntries(
        _unused,
        core,
      ): readonly (readonly [
        string,
        string
      ])[] {
        return [
          [
            `energy${core + 2}_label`,
            `Ecore${String(core,)
              .padStart(
              CORE_LABEL_DIGITS,
              '0',
            )}`,
          ],
          [
            `energy${core + 2}_input`,
            '1000000',
          ],
        ];
      },
    )
      .flat(),
  );
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon0',
    ),
    files: {
      name: 'k10temp\n',
      temp1_input: '61500\n',
      temp3_input: '58000\n',
      temp4_input: '57000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon1',
    ),
    files: {
      name: 'zenergy\n',
      energy1_label: 'Esocket0\n',
      energy1_input: '1000000\n',
      ...coreFiles,
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon2',
    ),
    files: {
      name: 'gigabyte_wmi\n',
      temp1_input: '30000\n',
      temp2_input: '31000\n',
      temp3_input: '32000\n',
      temp4_input: '33000\n',
      temp5_input: '34000\n',
      temp6_input: '35000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon3',
    ),
    files: {
      name: 'acpitz\n',
      temp1_input: '16800\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon4',
    ),
    files: {
      name: 'nvme\n',
      temp1_input: '40000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon5',
    ),
    files: {
      name: 'amdgpu\n',
      fan1_input: '900\n',
      temp1_input: '45000\n',
      power1_average: '12000000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon7',
    ),
    files: {
      name: 'nct6687\n',
      fan1_input: '1500\n',
      fan2_input: '0\n',
      fan3_input: '1540\n',
      fan4_input: '0\n',
      fan5_input: '2050\n',
      fan6_input: '0\n',
      fan7_input: '2020\n',
      fan8_input: '2590\n',
      temp1_input: '78000\n',
      temp2_input: '35000\n',
      temp3_input: '40500\n',
      temp4_input: '35500\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon6',
    ),
    files: {
      name: 'amdgpu\n',
      temp1_input: '50000\n',
      power1_input: '3000000\n',
    },
  },);
}
