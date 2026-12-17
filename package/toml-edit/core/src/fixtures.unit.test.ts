/**
 Cornerstone fixture coverage for TOML parser data from `toml-eslint-parser`.
 
 Valid fixtures round-trip byte-for-byte in splice mode with the current parser
 stack. Invalid fixtures throw `TomlEditError` on parse.
 
 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  parseTomlEdit,
  TomlEditError,
  tomlStringify,
} from '@monochromatic-dev/toml-edit-core';

/** Root directory for shared TOML edit fixture data. */
const fixturesRootDir = fileURLToPath(
  new URL('../../../test-fixture/toml-edit/src/', import.meta.url,),
);

/** Directory containing TOML inputs expected to parse and round-trip with the current parser stack. */
const validFixturesDir = join(fixturesRootDir, 'valid',);

/** Directory containing TOML inputs expected to fail parsing with the current parser stack. */
const invalidFixturesDir = join(fixturesRootDir, 'invalid',);

/** Expected count of parser-accepted TOML fixture inputs. */
const EXPECTED_VALID_FIXTURE_COUNT = 91;

/** Expected count of parser-rejected TOML fixture inputs. */
const EXPECTED_INVALID_FIXTURE_COUNT = 110;

/** Manifest of the fixture package whose directory the tests list by path. */
const fixturesPackageJsonUrl = new URL(
  '../../../test-fixture/toml-edit/package.json',
  import.meta.url,
);

/** Name of the fixture pinning the minimum and maximum date keys. */
const DATE_RANGE_FIXTURE_NAME = 'date-time04-range-input.toml';

/** Boundary assignments that make the date-range fixture reach both ends of its range. */
const DATE_RANGE_EXTREMES = [
  'first-date = 0000-01-01',
  'first-local = 0000-01-01T00:00:00',
  'first-offset = 0000-01-01T00:00:00Z',
  'last-date = 9999-12-31',
  'last-local = 9999-12-31T23:59:59',
  'last-offset = 9999-12-31T23:59:59Z',
] as const;

/** Invalid fixtures covering escapes outside the Unicode scalar value range. */
const NON_SCALAR_ESCAPE_FIXTURES = [
  'invalid86-escape-u-surrogate-high-input.toml',
  'invalid87-escape-u-surrogate-low-input.toml',
  'invalid88-escape-u-above-max-scalar-input.toml',
] as const;

/** Valid fixture file names in stable lexical order. */
const validFixtureFiles = (await readdir(validFixturesDir,))
  .filter(function isInput(name,) {
    return name.endsWith('-input.toml',);
  },)
  .toSorted();

/** Invalid fixture file names in stable lexical order. */
const invalidFixtureFiles = (await readdir(invalidFixturesDir,))
  .filter(function isInput(name,) {
    return name.endsWith('-input.toml',);
  },)
  .toSorted();

expect(validFixtureFiles.length,).toBe(EXPECTED_VALID_FIXTURE_COUNT,);
expect(invalidFixtureFiles.length,).toBe(EXPECTED_INVALID_FIXTURE_COUNT,);

await describe({
  name: 'fixtures',
  children: [
    describe({
      name: 'fixture contract',
      children: [
        it({
          name: 'spells date-time with a hyphen in every fixture name',
          fn: async () => {
            const unhyphenated = [...validFixtureFiles, ...invalidFixtureFiles]
              .filter(function hasUnhyphenatedDateTime(name,) {
                return name.includes('datetime',);
              },);
            expect(unhyphenated,).toEqual([],);
          },
        },),
        it({
          name: 'keeps the first and last date keys at the representable extremes',
          fn: async () => {
            const source = await readFile(
              join(validFixturesDir, DATE_RANGE_FIXTURE_NAME,),
              'utf8',
            );
            for (const line of DATE_RANGE_EXTREMES)
              expect(source,).toContain(line,);
          },
        },),
        it({
          name: 'covers non-scalar and maximum scalar Unicode escapes',
          fn: async () => {
            const source = await readFile(
              join(validFixturesDir, 'unicode01-input.toml',),
              'utf8',
            );
            expect(source,).toContain(String.raw`\U0010FFFF`,);
            for (const fixture of NON_SCALAR_ESCAPE_FIXTURES)
              expect(invalidFixtureFiles,).toContain(fixture,);
          },
        },),
        it({
          name: 'keeps no redundant array-of-table conflict fixture',
          fn: async () => {
            expect(invalidFixtureFiles,)
              .not.toContain('array-of-table-sample06-invalid-alt-input.toml',);
          },
        },),
        it({
          name: 'keeps the missing-value fixture out of the newline-value fixture',
          fn: async () => {
            const missingValue = await readFile(
              join(invalidFixturesDir, 'invalid13-missing-value-input.toml',),
              'utf8',
            );
            const newlineValue = await readFile(
              join(invalidFixturesDir, 'invalid14-key-newline-value-input.toml',),
              'utf8',
            );
            expect(newlineValue.startsWith(missingValue,),).toBe(false,);
          },
        },),
        it({
          name: 'declares no exports map beside its relative-path fixture contract',
          fn: async () => {
            const manifest: unknown = JSON.parse(
              await readFile(fixturesPackageJsonUrl, 'utf8',),
            );
            expect(manifest,).toBeTypeOf('object',);
            if (((typeof manifest) === 'object') && (manifest !== null))
              expect(manifest,).not.toHaveProperty('exports',);
          },
        },),
      ],
    },),
    describe({
      name: 'valid round-trip',
      children: validFixtureFiles.map(function makeValidCase(filename,) {
        return it({
          name: filename,
          fn: async () => {
            const source = await readFile(join(validFixturesDir, filename,), 'utf8',);
            const edit = parseTomlEdit({ source, },);
            const text = tomlStringify({ edit, },);
            expect(text,).toBe(source,);
          },
        },);
      },),
    },),
    describe({
      name: 'invalid parse failures',
      children: invalidFixtureFiles.map(function makeInvalidCase(filename,) {
        return it({
          name: filename,
          fn: async () => {
            const source = await readFile(join(invalidFixturesDir, filename,), 'utf8',);
            expect(function parseInvalidFixture() {
              parseTomlEdit({ source, },);
            },)
              .toThrow(TomlEditError,);
          },
        },);
      },),
    },),
  ],
},);
