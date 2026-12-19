/**
 Unit tests for the Cargo catalog tightener's output and write behavior.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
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
  ],
});
