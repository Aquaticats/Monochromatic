/**
 Time to parse a Rust dependency catalog and a `Cargo.lock` grows with their entries,
 not with their square.

 A caller supplies the catalog text and the lockfile text, whose entry counts it does not choose. Each timing parses
 one text at two sizes in turns on this thread's processor time and checks the ratio of the two, never an absolute
 time. Work in proportion to the entries measures near 2 and work in proportion to their square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  parseCargoLock,
  parseRustCatalog,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths for the catalog parse. The bound is one and a half times the
 highest ratio measured on unchanged code, rounded up to a half: five Google Cloud runs on 2026-12-25 on an
 n4-standard-2 (2 vCPUs, 8 GiB) measured 1.63 to 1.96.
 */
const CATALOG_MAX_GROWTH_PER_DOUBLING = 3;

/**
 Time ratio per doubling that separates the two growths for the lockfile parse. The bound is one and a half times the
 highest ratio measured on unchanged code, rounded up to a half: the same five Google Cloud runs measured 1.78 to 2.43.
 */
const LOCK_MAX_GROWTH_PER_DOUBLING = 4;

/**
 Catalog entries the smaller timed parse reads.
 */
const CATALOG_ENTRY_COUNT = 1_000;

/**
 Lockfile packages the smaller timed parse reads.
 */
const LOCK_PACKAGE_COUNT = 500;

//endregion Bound

/**
 Name of the catalog entry at a position.

 @param index - Position of the entry

 @returns Crate name
 */
function crateNameOf(index: number,): string {
  return `crate-${String(index,)}`;
}

/**
 Requirement of a default catalog entry.

 @returns Floor requirement text
 */
function floorRequirement(): string {
  return '>=1.0.0';
}

/**
 Builds a `rust-catalog.toml` carrying one default catalog entry per crate.

 @param entryCount - Entries to write

 @returns Catalog text
 */
function catalogToml({ entryCount, }: { readonly entryCount: number; },): string {
  /**
   Lines of the catalog file.
   */
  const lines = ['[catalog]',];
  for (let index = 0; index < entryCount; index += 1) {
    lines.push(
      `${crateNameOf(index,)} = "${floorRequirement()}"`,
    );
  }
  return `${lines.join('\n',)}\n`;
}

/**
 Builds a `Cargo.lock` carrying one `[[package]]` entry per package, each with two dependencies.

 @param packageCount - Packages to write

 @returns Lockfile text
 */
function cargoLockToml({ packageCount, }: { readonly packageCount: number; },): string {
  /**
   Blocks of the lockfile, one per package.
   */
  const blocks: string[] = [];
  for (let index = 0; index < packageCount; index += 1) {
    blocks.push([
      '[[package]]',
      `name = "${crateNameOf(index,)}"`,
      `version = "1.0.${String(index,)}"`,
      'source = "registry+https://github.com/rust-lang/crates.io-index"',
      `dependencies = ["${crateNameOf(index + 1,)}", "${crateNameOf(index + 2,)}"]`,
    ].join('\n',),);
  }
  return `${blocks.join('\n\n',)}\n`;
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: parseRustCatalog.name,
      children: [
        it({
          name: 'parses a large catalog in time that grows with its entries',
          fn: async () => {
            /**
             Catalog files already made, by size.
             */
            const made = new Map<number, {
              readonly source: string;
              readonly entryCount: number;
            }>();
            /**
             Timings of the two sizes.
             */
            const measurement = expectLinearTimeGrowth({
              grow: (entryCount,) => {
                /**
                 Catalog of this size, made on the first round that asks.
                 */
                const existing = made.get(entryCount,);
                if (existing !== undefined)
                  return existing;
                /**
                 Newly made catalog for this size.
                 */
                const created = {
                  source: catalogToml({ entryCount, },),
                  entryCount,
                };
                made.set(
                  entryCount,
                  created,
                );
                return created;
              },
              run: ({
                source,
                entryCount,
              },) => {
                /**
                 Parsed catalog document.
                 */
                const document = parseRustCatalog({
                  source,
                  sourcePath: 'rust-catalog.toml',
                },);
                expect(document.catalog.size,).toBe(entryCount,);
                /**
                 Position of the last entry in the catalog.
                 */
                const last = entryCount - 1;
                /**
                 Entry the catalog holds under the last crate name.
                 */
                const entry = document.catalog.get(crateNameOf(last,),);
                expect(entry,).toEqual({
                  kind: 'registry',
                  version: floorRequirement(),
                },);
              },
              size: CATALOG_ENTRY_COUNT,
              maxRatio: CATALOG_MAX_GROWTH_PER_DOUBLING,
            },);
            printMeasurement({
              shape: 'catalog entries',
              measurement,
            },);
          },
        },),
      ],
    },),
    describe({
      name: parseCargoLock.name,
      children: [
        it({
          name: 'parses a large lockfile in time that grows with its packages',
          fn: async () => {
            /**
             Lockfiles already made, by size.
             */
            const made = new Map<number, {
              readonly source: string;
              readonly packageCount: number;
            }>();
            /**
             Timings of the two sizes.
             */
            const measurement = expectLinearTimeGrowth({
              grow: (packageCount,) => {
                /**
                 Lockfile of this size, made on the first round that asks.
                 */
                const existing = made.get(packageCount,);
                if (existing !== undefined)
                  return existing;
                /**
                 Newly made lockfile for this size.
                 */
                const created = {
                  source: cargoLockToml({ packageCount, },),
                  packageCount,
                };
                made.set(
                  packageCount,
                  created,
                );
                return created;
              },
              run: ({
                source,
                packageCount,
              },) => {
                /**
                 Locked packages in file order.
                 */
                const packages = parseCargoLock(source,);
                expect(packages.length,).toBe(packageCount,);
                /**
                 Position of the last package in the lockfile.
                 */
                const last = packageCount - 1;
                expect(packages.at(-1,),).toEqual({
                  name: crateNameOf(last,),
                  version: `1.0.${String(last,)}`,
                  source: 'registry+https://github.com/rust-lang/crates.io-index',
                  dependencies: [crateNameOf(last + 1,), crateNameOf(last + 2,),],
                },);
              },
              size: LOCK_PACKAGE_COUNT,
              maxRatio: LOCK_MAX_GROWTH_PER_DOUBLING,
            },);
            printMeasurement({
              shape: 'lockfile packages',
              measurement,
            },);
          },
        },),
      ],
    },),
  ],
},);
