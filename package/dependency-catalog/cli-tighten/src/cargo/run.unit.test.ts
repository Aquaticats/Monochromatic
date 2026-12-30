/**
 Unit tests for the Cargo catalog tightener's output and write behavior.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { tightenRustCatalog } from './run.ts';

/**
 Crate manifest whose generated workspace dependencies use the catalog entry.
 */
const CRATE_MANIFEST = [
  '[package]',
  'name = "made-up-crate"',
  'version = "0.1.0"',
  '',
  '[workspace.dependencies]',
  'anyhow = ">=1"',
  '',
].join('\n',);

/**
 Lockfile whose root crate directly uses the locked registry release.
 */
const CRATE_LOCK = [
  'version = 4',
  '',
  '[[package]]',
  'name = "made-up-crate"',
  'version = "0.1.0"',
  'dependencies = ["anyhow"]',
  '',
  '[[package]]',
  'name = "anyhow"',
  'version = "1.0.104"',
  'source = "registry+https://github.com/rust-lang/crates.io-index"',
  '',
].join('\n',);

/**
 Catalog whose floor can be tightened by the locked release.
 */
const CATALOG = [
  '[catalog]',
  'anyhow = ">=1"',
  '',
].join('\n',);

/**
 Manifest of a crate using a bare, a single-quoted, and a double-quoted catalog name.
 */
const QUOTED_MANIFEST = [
  '[package]',
  'name = "made-up-crate"',
  'version = "0.1.0"',
  '',
  '[workspace.dependencies]',
  'anyhow = ">=1"',
  'serde = ">=1.0.0"',
  'syn = ">=2.0.0"',
  '',
].join('\n',);

/**
 Lockfile whose root crate directly uses the three catalog dependencies.
 */
const QUOTED_LOCK = [
  'version = 4',
  '',
  '[[package]]',
  'name = "made-up-crate"',
  'version = "0.1.0"',
  'dependencies = ["anyhow", "serde", "syn"]',
  '',
  '[[package]]',
  'name = "anyhow"',
  'version = "1.0.104"',
  'source = "registry+https://github.com/rust-lang/crates.io-index"',
  '',
  '[[package]]',
  'name = "serde"',
  'version = "1.0.220"',
  'source = "registry+https://github.com/rust-lang/crates.io-index"',
  '',
  '[[package]]',
  'name = "syn"',
  'version = "2.0.110"',
  'source = "registry+https://github.com/rust-lang/crates.io-index"',
  '',
].join('\n',);

/**
 Catalog with a bare, a single-quoted, and a double-quoted name.
 */
const QUOTED_CATALOG = [
  '[catalog]',
  'anyhow = ">=1"',
  "'serde' = '>=1.0.0'",
  '"syn" = ">=2.0.0"',
  '',
].join('\n',);

await describe({
  name: tightenRustCatalog.name,
  children: [
    it({
      name: 'names the Pants sync target after writing tightened floors',
      fn: async ctx => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'cargo-tighten-run-',
        ),);
        /**
         Crate folder under the fixture repository.
         */
        const crateFolder = join(
          directory.path,
          'package',
          'cli',
          'made-up',
        );
        await mkdir(
          crateFolder,
          { recursive: true, },
        );
        await writeFile(
          join(
            crateFolder,
            'Cargo.toml',
          ),
          CRATE_MANIFEST,
        );
        await writeFile(
          join(
            crateFolder,
            'Cargo.lock',
          ),
          CRATE_LOCK,
        );
        await writeFile(
          join(
            directory.path,
            'rust-catalog.toml',
          ),
          CATALOG,
        );
        /**
         Spy on the progress lines the tightener prints.
         */
        const info = ctx.sinon.spy(console, 'info',);
        /**
         Tightened results the run returned.
         */
        const results = await tightenRustCatalog({
          root: directory.path,
          dryRun: false,
        },);
        expect(results.map(function statusOf(result,): string {
          return `${result.status} ${result.name} ${result.newRequirement}`;
        },),).toEqual(['TIGHT anyhow >=1.0.104',],);
        /**
         Whole text printed across the run's progress lines.
         */
        const printed = info.getCalls()
          .map(function textOf(call,): string {
            return call.args.map(String,)
              .join(' ',);
          },)
          .join('\n',);
        expect(printed,).toContain('pants --no-pantsd export-codegen //:sync.files',);
      },
    },),

    it({
      name: 'writes tightened floors for bare, single-quoted, and double-quoted names',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'cargo-tighten-quoted-',
        ),);
        /**
         Crate folder under the fixture repository.
         */
        const crateFolder = join(
          directory.path,
          'package',
          'cli',
          'made-up',
        );
        await mkdir(
          crateFolder,
          { recursive: true, },
        );
        await writeFile(
          join(
            crateFolder,
            'Cargo.toml',
          ),
          QUOTED_MANIFEST,
        );
        await writeFile(
          join(
            crateFolder,
            'Cargo.lock',
          ),
          QUOTED_LOCK,
        );
        /**
         Catalog path read back after the run.
         */
        const catalogPath = join(
          directory.path,
          'rust-catalog.toml',
        );
        await writeFile(
          catalogPath,
          QUOTED_CATALOG,
        );
        /**
         Tightened results the run returned.
         */
        const results = await tightenRustCatalog({
          root: directory.path,
          dryRun: false,
        },);
        expect(results.map(function statusOf(result,): string {
          return `${result.status} ${result.name} ${result.newRequirement}`;
        },),).toEqual([
          'TIGHT anyhow >=1.0.104',
          'TIGHT serde >=1.0.220',
          'TIGHT syn >=2.0.110',
        ],);
        expect(await readFile(catalogPath, 'utf8',),).toBe(
          QUOTED_CATALOG
            .replace('anyhow = ">=1"', 'anyhow = ">=1.0.104"',)
            .replace("'serde' = '>=1.0.0'", "'serde' = '>=1.0.220'",)
            .replace('"syn" = ">=2.0.0"', '"syn" = ">=2.0.110"',),
        );
      },
    },),
  ],
});
