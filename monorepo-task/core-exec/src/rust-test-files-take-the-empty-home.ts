#!/usr/bin/env node

/**
 Checks that every Rust test binary of a package that names the crate `monochromatic-empty-home` takes it in, so its
 tests start with an empty home.

 A test binary is made from the library, from each program and from each file directly below `tests/`. One that forgets
 the line runs its tests in the home of the person who started them, and nothing else says so.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/rust-test-files-take-the-empty-home.ts
 ```
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

/**
 How the line of a manifest starts that names the crate as a dependency.
 */
const DEPENDENCY_START = 'monochromatic-empty-home = ';

/**
 The line that takes the crate in.
 */
const THE_LINE = 'use monochromatic_empty_home as _;';

/**
 The files Cargo makes a test binary from, relative to the package.
 */
const TEST_BINARY_SOURCES: readonly string[] = [
  'src/lib.rs',
  'src/main.rs',
  'src/bin/*.rs',
  'tests/*.rs',
];

/**
 The lines of one file, without the space around them.

 @param path - absolute path

 @returns each line

 @example
 ```ts
 await linesOf('/repository/package/a/cli/src/lib.rs');
 ```
 */
async function linesOf(path: string,): Promise<readonly string[]> {
  return (await readFile(
    path,
    'utf8',
  )).split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },);
}

/**
 Names each file that makes a test binary without an empty home.

 @param repositoryRoot - checkout whose packages are read

 @returns one sentence for each file, sorted

 @example
 ```ts
 await rustTestFilesWithoutTheEmptyHomeIn(process.cwd());
 ```
 */
export async function rustTestFilesWithoutTheEmptyHomeIn(repositoryRoot: string,): Promise<readonly string[]> {
  /**
   Manifests of all packages, relative to the checkout.
   */
  const manifests = await Array.fromAsync(glob(
    'package/*/*/Cargo.toml',
    { cwd: repositoryRoot, },
  ),);
  /**
   The files of each package that lack the line.
   */
  const findings = await Promise.all(manifests.map(async function findingsOf(manifest: string,): Promise<readonly string[]> {
    /**
     Whether the package names the crate.
     */
    const takesPart = (await linesOf(join(
      repositoryRoot,
      manifest,
    ),)).some(function namesTheCrate(line: string,): boolean {
      return line.startsWith(DEPENDENCY_START,);
    },);
    if (!takesPart) return [];
    /**
     The files Cargo makes this package's test binaries from.
     */
    const sources = await Array.fromAsync(glob(
      TEST_BINARY_SOURCES.map(function inThePackage(pattern: string,): string {
        return join(
          dirname(manifest,),
          pattern,
        );
      },),
      { cwd: repositoryRoot, },
    ),);
    /**
     One sentence for each file without the line, and nothing for the others.
     */
    const sentences = await Promise.all(sources.map(async function sentenceOf(source: string,): Promise<string> {
      /**
       The file's lines.
       */
      const lines = await linesOf(join(
        repositoryRoot,
        source,
      ),);
      return lines.includes(THE_LINE,)
        ? ''
        : `${source} lacks \`${THE_LINE}\`, so its tests run in the real home; add the line, behind \`#[cfg(test)]\` below src/.`;
    },),);
    return sentences.filter(function isFinding(sentence: string,): boolean {
      return sentence !== '';
    },);
  },),);
  return findings.flat()
    .toSorted();
}

if (import.meta.main) {
  /**
   Findings of the repository this process works in.
   */
  const findings = await rustTestFilesWithoutTheEmptyHomeIn(process.cwd(),);
  for (const finding of findings) console.log(finding,);
  if (findings.length > 0) process.exitCode = 1;
}
