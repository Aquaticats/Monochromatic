/**
 Holds every workflow and composite action of this repository to the version and archive checksum of cargo-nextest that
 `chromapm.lock.json` records: no workflow or action may name either by hand.

 The version and checksum move together when the daily update moves the locked tool, so a hand-written copy in YAML would
 drift from the lock. The step programs read both from the lock and the checksum file the release publishes beside the
 archive.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The root of this checkout.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Every workflow and composite action file of the repository, by path from its root.
 */
const YAML_FILES = [
  '.github/workflows/*.{yml,yaml}',
  '.github/actions/**/action.{yml,yaml}',
] as const;

/**
 Whether a character is an ASCII digit.

 @param character - One character, or nothing past the line's end

 @returns whether it is a digit

 @example
 ```ts
 isDigit('7'); // true
 ```
 */
function isDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether a character is an ASCII hexadecimal digit.

 @param character - One character, or nothing past the line's end

 @returns whether it is a hexadecimal digit

 @example
 ```ts
 isHexDigit('f'); // true
 ```
 */
function isHexDigit(character: string,): boolean {
  return isDigit(character,)
    || (((character >= 'a') && (character <= 'f')) || ((character >= 'A') && (character <= 'F')));
}

/**
 Whether a line writes a version out as at least three dot-separated number groups.

 @param line - One line of a workflow or action

 @returns whether it holds such a version

 @example
 ```ts
 hasWrittenVersion("NEXTEST_VERSION: '1.2.3'"); // true
 ```
 */
function hasWrittenVersion(line: string,): boolean {
  for (let index = 0; index < line.length; index += 1) {
    if (!isDigit(line.charAt(index,),)) continue;
    if ((index > 0) && (isDigit(line.charAt(index - 1,),) || (line.charAt(index - 1,) === '.'))) continue;
    let cursor = index;
    let groups = 0;
    let valid = true;
    while (cursor < line.length) {
      const start = cursor;
      while (isDigit(line.charAt(cursor,),)) cursor += 1;
      if (cursor === start) {
        valid = false;
        break;
      }
      groups += 1;
      if (line.charAt(cursor,) === '.') {
        cursor += 1;
        continue;
      }
      break;
    }
    if (valid && (groups >= 3) && (
      (cursor >= line.length) || ((!isDigit(line.charAt(cursor,),)) && (line.charAt(cursor,) !== '.'))
    )) return true;
    index = cursor;
  }
  return false;
}

/**
 Whether a line writes a SHA-256 digest out as exactly 64 hexadecimal characters.

 @param line - One line of a workflow or action

 @returns whether it holds such a digest

 @example
 ```ts
 hasWrittenDigest(`${'0'.repeat(64)}`); // true
 ```
 */
function hasWrittenDigest(line: string,): boolean {
  return `${line}\n`.split('',)
    .reduce(function scan(
      state: { readonly run: number; readonly found: boolean; },
      character: string,
    ): { readonly run: number; readonly found: boolean; } {
      if (isHexDigit(character,)) return { run: state.run + 1, found: state.found, };
      return { run: 0, found: state.found || (state.run === 64), };
    }, { run: 0, found: false, },)
    .found;
}

/**
 The lines of one workflow or action that name a cargo-nextest version or checksum by hand.

 @param path - Path from the repository root

 @param text - File text

 @returns One entry per offending line, naming its path and line number

 @example
 ```ts
 handNamedNextestOf({ path: '.github/actions/a/action.yml', text: "NEXTEST_VERSION: '1.2.3'\n", });
 ```
 */
function handNamedNextestOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): readonly string[] {
  return text.split('\n',)
    .flatMap(function offendingLine(line: string, index: number,): readonly string[] {
      if (!line.toLowerCase()
        .includes('nextest',)) return [];
      if (!(hasWrittenVersion(line,) || hasWrittenDigest(line,))) return [];
      return [`${path}:${String(index + 1,)}: ${line.trim()}`,];
    },);
}

/**
 Every workflow and action file's path, in sorted order.

 @returns the repository-relative paths

 @example
 ```ts
 const files = await yamlFiles();
 ```
 */
async function yamlFiles(): Promise<readonly string[]> {
  /**
   The matches of all the globs, each relative to the repository root.
   */
  const matched = await Promise.all(YAML_FILES.map(async function filesOf(pattern: string,) {
    return await Array.fromAsync(glob(
      pattern,
      { cwd: REPOSITORY_ROOT, },
    ),);
  },),);
  return matched.flat()
    .toSorted();
}

await describe({
  name: 'no workflow or action names a cargo-nextest version by hand',
  children: [
    it({
      name: 'reads the workflows and actions of this repository, so the rule cannot pass on nothing',
      fn: async function filesPresent() {
        /**
         Every workflow and action file.
         */
        const files = await yamlFiles();
        expect(files,).toContain('.github/workflows/music-player-release.yml',);
        expect(files,).toContain('.github/actions/music-player-desktop/action.yml',);
        expect(files.length,).toBeGreaterThan(1,);
      },
    },),
    it({
      name: 'names no cargo-nextest version or archive checksum by hand',
      fn: async function noHandWrittenVersion() {
        /**
         Every offending line of every workflow and action.
         */
        const offending = await Promise.all((await yamlFiles()).map(async function linesOf(path: string,) {
          return handNamedNextestOf({
            path,
            text: await readFile(join(REPOSITORY_ROOT, path,), 'utf8',),
          },);
        },),);
        expect(offending.flat(),).toStrictEqual([],);
      },
    },),
    it({
      name: 'reports a hand-written version and checksum, and accepts no version and no hand-written digest',
      fn: async function reportsHandWritten() {
        expect(handNamedNextestOf({
          path: 'w.yml',
          text: "NEXTEST_VERSION: '1.2.3'\nNEXTEST_SHA256: '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef'\n",
        },),).toStrictEqual([
          "w.yml:1: NEXTEST_VERSION: '1.2.3'",
          "w.yml:2: NEXTEST_SHA256: '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef'",
        ],);
        expect(handNamedNextestOf({
          path: 'w.yml',
          text: 'run: cargo nextest run --locked --no-fail-fast\n# nextest comes from the lock\n',
        },),).toStrictEqual([],);
      },
    },),
  ],
},);
