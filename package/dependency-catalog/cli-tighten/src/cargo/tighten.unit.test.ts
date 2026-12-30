/**
 Unit tests for the Cargo source of catalog-tighten.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { parseRustCatalog, } from '@monochromatic-dev/dependency-catalog-core-rust/ts';

import { directDependencyVersions, } from './lockfile.ts';
import {
  type CrateUsage,
  planCargoTighten,
  rewriteCatalogFloors,
} from './tighten.ts';

/**
 Catalog fixture with every entry kind.
 */
const CATALOG = [
  '# Floors.',
  '[catalog]',
  'anyhow = ">=1"',
  'serde = ">=1.0.229"',
  'renamed = { version = ">=0.2", package = "real-name" }',
  'unused = ">=3"',
  'helix-core = { git = "https://x", rev = "abc" }',
  '',
  '[catalogs.pinned]',
  'salsa = "=0.27.2"',
  '',
].join('\n',);

/**
 Lockfile fixture where `syn` appears twice and the root names its version.
 */
const LOCK = [
  'version = 4',
  '',
  '[[package]]',
  'name = "app"',
  'version = "0.1.0"',
  'dependencies = ["anyhow", "syn 2.0.110", "local"]',
  '',
  '[[package]]',
  'name = "anyhow"',
  'version = "1.0.104"',
  'source = "registry+https://github.com/rust-lang/crates.io-index"',
  '',
  '[[package]]',
  'name = "syn"',
  'version = "1.0.109"',
  'source = "registry+https://github.com/rust-lang/crates.io-index"',
  '',
  '[[package]]',
  'name = "syn"',
  'version = "2.0.110"',
  'source = "registry+https://github.com/rust-lang/crates.io-index"',
  '',
  '[[package]]',
  'name = "local"',
  'version = "0.1.0"',
  '',
].join('\n',);

await describe({
  name: 'cargo catalog tightening',
  children: [
    it({
      name: directDependencyVersions.name,
      fn: async () => {
        /**
         Direct versions of the fixture's root package.
         */
        const versions = directDependencyVersions({ source: LOCK, packageName: 'app', },);
        expect(versions.get('anyhow',),).toEqual(['1.0.104',],);
        expect(versions.get('syn',),).toEqual(['2.0.110',],);
        expect(versions.has('local',),).toBe(false,);
        expect(directDependencyVersions({ source: LOCK, packageName: 'missing', },).size,).toBe(0,);
      },
    },),

    it({
      name: 'raises floors to the highest locked release across consuming crates and skips the rest',
      fn: async () => {
        /**
         Two crates locking different anyhow releases, one locking a renamed package.
         */
        const crates: readonly CrateUsage[] = [
          { crateDir: 'a', uses: new Set(['anyhow', 'serde', 'renamed',],), lockVersions: new Map([['anyhow', ['1.0.102',],], ['serde', ['1.0.229',],], ['real-name', ['0.2.7',],],],), },
          { crateDir: 'b', uses: new Set(['anyhow',],), lockVersions: new Map([['anyhow', ['1.0.104',],], ['unused', ['3.9.0',],],],), },
          { crateDir: 'c', uses: new Set(['anyhow',],), lockVersions: new Map([['anyhow', ['2.0.0-rc.1',],],],), },
        ];
        /**
         Planned results by name.
         */
        const results = planCargoTighten({ document: parseRustCatalog({ source: CATALOG, sourcePath: 'rust-catalog.toml', },), crates, },);
        expect(results.map(function toStatus(result,): string {
          return `${result.status} ${result.name} ${result.newRequirement}`;
        },),).toEqual([
          'TIGHT anyhow >=1.0.104',
          'OK serde >=1.0.229',
          'TIGHT renamed >=0.2.7',
          'MISS unused ',
          'SKIP helix-core ',
          'SKIP salsa ',
        ],);
        /**
         Catalog after writing the tightened floors.
         */
        const rewritten = rewriteCatalogFloors({ source: CATALOG, results, },);
        expect(rewritten,).toBe(CATALOG.replace('anyhow = ">=1"', 'anyhow = ">=1.0.104"',).replace('version = ">=0.2"', 'version = ">=0.2.7"',),);
      },
    },),

    it({
      name: 'raises floors whose names are single-quoted, double-quoted, or escaped',
      fn: async () => {
        /**
         Catalog using every TOML key spelling for a crate name.
         */
        const source = [
          '[catalog]',
          "'anyhow' = '>=1.0.0'",
          '"serde" = ">=1.0.80"',
          String.raw`"helix\u002Dcore" = ">=0.1.0"`,
          '"renamed" = { version = ">=0.2.0", package = "real-name" }',
          '',
        ].join('\n',);
        /**
         One crate locking a higher release of every entry.
         */
        const crates: readonly CrateUsage[] = [{
          crateDir: 'a',
          uses: new Set(['anyhow', 'serde', 'helix-core', 'renamed',],),
          lockVersions: new Map([
            ['anyhow', ['1.0.104',],],
            ['serde', ['1.0.220',],],
            ['helix-core', ['0.2.0',],],
            ['real-name', ['0.2.7',],],
          ],),
        },];
        /**
         Planned results from the parsed catalog.
         */
        const results = planCargoTighten({
          document: parseRustCatalog({ source, sourcePath: 'rust-catalog.toml', },),
          crates,
        },);
        expect(results.map(function toStatus(result,): string {
          return `${result.status} ${result.name} ${result.newRequirement}`;
        },),).toEqual([
          'TIGHT anyhow >=1.0.104',
          'TIGHT serde >=1.0.220',
          'TIGHT helix-core >=0.2.0',
          'TIGHT renamed >=0.2.7',
        ],);
        expect(rewriteCatalogFloors({ source, results, },),).toBe(
          source
            .replace("'anyhow' = '>=1.0.0'", "'anyhow' = '>=1.0.104'",)
            .replace('"serde" = ">=1.0.80"', '"serde" = ">=1.0.220"',)
            .replace(String.raw`"helix\u002Dcore" = ">=0.1.0"`, String.raw`"helix\u002Dcore" = ">=0.2.0"`,)
            .replace('"renamed" = { version = ">=0.2.0", package = "real-name" }', '"renamed" = { version = ">=0.2.7", package = "real-name" }',),
        );
      },
    },),

    it({
      name: 'rewrites a floor whose quoted name contains an equals sign',
      fn: async () => {
        /**
         Quoted key with `=` inside it; splitting the line at the first `=` would misread the name.
         */
        const source = ['[catalog]', '"left=right" = ">=1"', '',].join('\n',);
        expect(rewriteCatalogFloors({
          source,
          results: [{ name: 'left=right', status: 'TIGHT', oldRequirement: '>=1', newRequirement: '>=1.0.104', detail: '', },],
        },),).toBe(source.replace('"left=right" = ">=1"', '"left=right" = ">=1.0.104"',),);
      },
    },),

    it({
      name: 'fails instead of reporting success when a planned entry is missing',
      fn: async () => {
        /**
         Catalog without the entry the plan says was tightened.
         */
        const source = ['[catalog]', 'anyhow = ">=1"', '',].join('\n',);
        /**
         Thrown failure; the missing write must not pass as success.
         */
        let caught: unknown;
        try {
          rewriteCatalogFloors({
            source,
            results: [{ name: 'serde', status: 'TIGHT', oldRequirement: '>=1', newRequirement: '>=1.0.220', detail: '', },],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('serde',);
      },
    },),

    it({
      name: 'fails when a planned entry exists only in a named catalog',
      fn: async () => {
        /**
         Tightened name present only under `[catalogs.legacy]`, never in `[catalog]`.
         */
        const source = ['[catalog]', 'anyhow = ">=1"', '', '[catalogs.legacy]', 'serde = ">=1"', '',].join('\n',);
        /**
         Thrown failure; skipping the named catalog leaves the planned write undone.
         */
        let caught: unknown;
        try {
          rewriteCatalogFloors({
            source,
            results: [{ name: 'serde', status: 'TIGHT', oldRequirement: '>=1', newRequirement: '>=1.0.220', detail: '', },],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('serde',);
      },
    },),

    it({
      name: 'rewrites a literal-quoted requirement, preserving the single quotes',
      fn: async () => {
        /**
         A hand-edited TOML literal string; the parsed requirement is identical to its double-quoted spelling.
         */
        const source = ['[catalog]', "anyhow = '>=1'", 'serde = ">=1.0.0"', '',].join('\n',);
        /**
         Tightened anyhow entry.
         */
        const rewritten = rewriteCatalogFloors({
          source,
          results: [{ name: 'anyhow', status: 'TIGHT', oldRequirement: '>=1', newRequirement: '>=1.0.104', detail: '', },],
        },);
        expect(rewritten,).toBe(source.replace("anyhow = '>=1'", "anyhow = '>=1.0.104'",),);
      },
    },),

    it({
      name: 'fails instead of silently skipping a requirement spelled with a TOML escape',
      fn: async () => {
        /**
         A TOML basic string escaping `=`; it parses to the same requirement the result names, so a write is owed.
         */
        const source = ['[catalog]', String.raw`anyhow = ">\u003d1"`, '',].join('\n',);
        /**
         Thrown failure; reporting success while the file stays unchanged is the defect.
         */
        let caught: unknown;
        try {
          rewriteCatalogFloors({
            source,
            results: [{ name: 'anyhow', status: 'TIGHT', oldRequirement: '>=1', newRequirement: '>=1.0.104', detail: '', },],
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('anyhow',);
      },
    },),

    it({
      name: 'never rewrites a same-named entry outside [catalog]',
      fn: async () => {
        /**
         Catalog where a named catalog repeats a tightened name.
         */
        const source = ['[catalog]', 'anyhow = ">=1"', '', '[catalogs.legacy]', 'anyhow = "1"', '',].join('\n',);
        /**
         One tightened result.
         */
        const rewritten = rewriteCatalogFloors({
          source,
          results: [{ name: 'anyhow', status: 'TIGHT', oldRequirement: '>=1', newRequirement: '>=1.0.104', detail: '', },],
        },);
        expect(rewritten,).toBe(source.replace('anyhow = ">=1"', 'anyhow = ">=1.0.104"',),);
      },
    },),
  ],
},);
