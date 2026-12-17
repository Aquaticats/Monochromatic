/**
 Guards the font subset options and the subsetted fonts the site ships.
 
 Firefox's OTS sanitizer logs two error-level console messages for a subset
 whose STAT table references name IDs the subsetter pruned, then discards
 STAT anyway (`doc/troubleshooting/hb-subset-stat-dangling-nameids.md`).
 These asserts decode the shipped woff2 files and the output of one real
 subset call, then check that no STAT reference dangles.
 
 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  init as initSubset,
  subset,
} from 'hb-subset-wasm';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import wawoff2 from 'wawoff2';

import { fontSubsetOptions, } from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Package root, resolved from this test file's own folder so the run does not
 depend on the process working directory.
 */
const PACKAGE_ROOT = join(
  import.meta.dirname,
  '..',
  '..',
);

/**
 Folder holding the subsetted fonts the site ships.
 */
const PUBLIC_FONTS_DIR = join(
  PACKAGE_ROOT,
  'public',
);

/**
 Upstream Inter font the package subsets into its body font.
 */
const SOURCE_INTER_FONT = join(
  PACKAGE_ROOT,
  'fonts-source',
  'inter.woff2',
);

/**
 Short text passed to one real subset call; only needs a few glyphs for the
 name-table and STAT check to be meaningful.
 */
const SAMPLE_TEXT = 'Aa';

//endregion Fixtures

//region Woff2 and SFNT table helpers

/**
 Decodes each SFNT table directory entry into the table's bytes.
 
 @param sfnt - raw TrueType/OpenType bytes
 
 @returns table tag to table bytes
 */
function readTables(sfnt: Buffer,): Map<string, Buffer> {
  const tableCount = sfnt.readUInt16BE(4,);
  const tables = new Map<string, Buffer>();
  for (let index = 0; index < tableCount; index += 1) {
    const entryOffset = 12 + (index * 16);
    const tag = sfnt.toString(
      'latin1',
      entryOffset,
      entryOffset + 4,
    );
    const offset = sfnt.readUInt32BE(entryOffset + 8,);
    const length = sfnt.readUInt32BE(entryOffset + 12,);
    tables.set(
      tag,
      sfnt.subarray(
        offset,
        offset + length,
      ),
    );
  }
  return tables;
}

/**
 Collects every name ID the `name` table retains.
 
 @param nameTable - decoded `name` table bytes, when present
 
 @returns set of retained name IDs
 */
function readNameIds(tables: ReadonlyMap<string, Buffer>,): Set<number> {
  const ids = new Set<number>();
  const nameTable = tables.get('name',);
  if (nameTable === undefined)
    return ids;
  const recordCount = nameTable.readUInt16BE(2,);
  for (let index = 0; index < recordCount; index += 1) {
    ids.add(nameTable.readUInt16BE(6 + (index * 12) + 6,),);
  }
  return ids;
}

/**
 Collects every name ID the `STAT` table references: its elided fallback
 name, axis names, and axis-value names.
 
 @param statTable - decoded `STAT` table bytes
 
 @returns referenced name IDs in table order
 */
function readStatNameIds(statTable: Buffer,): readonly number[] {
  const designAxisSize = statTable.readUInt16BE(4,);
  const designAxisCount = statTable.readUInt16BE(6,);
  const designAxesOffset = statTable.readUInt32BE(8,);
  const axisValueCount = statTable.readUInt16BE(12,);
  const axisValueOffsetsStart = statTable.readUInt32BE(14,);
  const elidedFallbackNameId = statTable.readUInt16BE(18,);

  const ids: number[] = [elidedFallbackNameId,];
  for (let index = 0; index < designAxisCount; index += 1) {
    ids.push(
      statTable.readUInt16BE(designAxesOffset + (index * designAxisSize) + 4,),
    );
  }
  for (let index = 0; index < axisValueCount; index += 1) {
    const relativeOffset = statTable.readUInt16BE(axisValueOffsetsStart + (index * 2),);
    const valueOffset = axisValueOffsetsStart + relativeOffset;
    // Formats 1 through 4 all keep valueNameID at byte offset 6.
    ids.push(statTable.readUInt16BE(valueOffset + 6,),);
  }
  return ids;
}

/**
 Lists the STAT name IDs an SFNT font references but its `name` table no
 longer holds.
 
 @param sfnt - raw TrueType/OpenType bytes, as `subset()` returns them
 
 @returns sorted dangling name IDs, empty when STAT is absent or complete
 */
function danglingStatNameIdsInSfnt(sfnt: Buffer,): readonly number[] {
  const tables = readTables(sfnt,);
  const statTable = tables.get('STAT',);
  if (statTable === undefined)
    return [];
  const kept = readNameIds(tables,);
  const all = new Set(readStatNameIds(statTable,),);
  return [
    ...all,
  ]
    .filter(function notKept(id,) {
      return !kept.has(id,);
    },)
    .toSorted(function numeric(a, b,) {
      return a - b;
    },);
}

/**
 Decodes one woff2 file and lists the STAT name IDs it references but its
 `name` table no longer holds.
 
 @param woff2 - woff2 file bytes
 
 @returns sorted dangling name IDs, empty when STAT is absent or complete
 */
async function danglingStatNameIds(woff2: Buffer,): Promise<readonly number[]> {
  const sfnt = Buffer.from(
    await wawoff2.decompress(woff2,),
  );
  return danglingStatNameIdsInSfnt(sfnt,);
}

//endregion Woff2 and SFNT table helpers

// Initialize the subsetter once for the real subset call below.
await initSubset(
  await readFile(
    fileURLToPath(import.meta.resolve('hb-subset-wasm/hb-subset.wasm',),),
  ),
);

/**
 Every woff2 file under the shipped public folder, discovered from disk.
 */
const PUBLIC_FONT_FILES = (await readdir(PUBLIC_FONTS_DIR,))
  .filter(function isWoff2(name,) {
    return name.endsWith('.woff2',);
  },)
  .toSorted();

await describe({
  name: '',
  children: [
    describe({
      name: fontSubsetOptions.name,
      children: [
        it({
          name: 'produces a subset with no dangling STAT name IDs',
          fn: async () => {
            const source = Buffer.from(
              await wawoff2.decompress(await readFile(SOURCE_INTER_FONT,),),
            );
            const subsetBytes = await subset(
              source,
              fontSubsetOptions({ text: SAMPLE_TEXT, },),
            );
            const dangling = danglingStatNameIdsInSfnt(Buffer.from(subsetBytes,),);
            expect(dangling,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'published fonts',
      children: [
        it({
          name: 'includes at least one woff2 file',
          fn: async () => {
            expect(PUBLIC_FONT_FILES.length,).toBeGreaterThan(0,);
          },
        },),
        ...PUBLIC_FONT_FILES.map(function publishedFontTest(fileName,) {
          return it({
            name: `${fileName} has no dangling STAT name IDs`,
            fn: async () => {
              const bytes = await readFile(join(PUBLIC_FONTS_DIR, fileName,),);
              const dangling = await danglingStatNameIds(bytes,);
              expect(dangling,).toEqual([],);
            },
          },);
        },),
      ],
    },),
  ],
},);
