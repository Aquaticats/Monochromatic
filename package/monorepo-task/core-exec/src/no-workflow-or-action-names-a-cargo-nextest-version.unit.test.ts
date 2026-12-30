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
 A version written out as numbers separated by dots.

 The lookarounds keep a piece of a longer address, such as an action version comment's `v4.2.2`, from matching only its
 tail differently; a match is reported only on a line that also names nextest.
 */
const WRITTEN_VERSION = /(?<![\d.])\d+\.\d+\.\d+(?![\d.])/u;

/**
 A SHA-256 digest written out in hexadecimal.
 */
const WRITTEN_DIGEST = /\b[0-9a-f]{64}\b/iu;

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
      if (!/nextest/iu.test(line,)) return [];
      if (!(WRITTEN_VERSION.test(line,) || WRITTEN_DIGEST.test(line,))) return [];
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
