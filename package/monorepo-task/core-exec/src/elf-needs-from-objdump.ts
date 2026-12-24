/**
 Reading what an executable needs from `objdump`'s reports: the shared libraries of its dynamic section and the glibc
 symbol versions of its dynamic symbol table.

 Pure functions without `node:` or workspace imports beyond the word splitting of the shell, each one linear pass.

 @module
 */

import { wordsOf, } from './music-player-release-action-support.ts';

/**
 What starts a glibc symbol version.
 */
const GLIBC_PREFIX = 'GLIBC_';

/**
 The characters a version number starts with.
 */
const DIGITS = '0123456789';

/**
 The characters a version number goes on with.
 */
const VERSION_CHARACTERS = `${DIGITS}.`;

/**
 The shared libraries an `objdump --private-headers` report lists as `NEEDED`, in byte order.

 @param report - The whole report

 @returns The library names

 @example
 ```ts
 const needed = neededLibraries('  NEEDED               libc.so.6\n',); // ['libc.so.6']
 ```
 */
export function neededLibraries(report: string,): readonly string[] {
  return report.split('\n',)
    .map(function fields(line: string,): readonly string[] {
      return wordsOf(line,);
    },)
    .filter(function isNeeded(words: readonly string[],): boolean {
      return words[0] === 'NEEDED';
    },)
    .map(function name(words: readonly string[],): string {
      return words[1] ?? '';
    },)
    .toSorted();
}

/**
 Every glibc version an `objdump --dynamic-syms` report names, without its prefix, once each.

 @param report - The whole report

 @returns The versions in the order they first appear, `GLIBC_PRIVATE` and other names without a digit left out

 @example
 ```ts
 const versions = glibcVersions('... (GLIBC_2.34) dlopen\n',); // ['2.34']
 ```
 */
export function glibcVersions(report: string,): readonly string[] {
  /**
   The versions found so far.
   */
  const found = new Set<string>();
  for (
    let at = report.indexOf(GLIBC_PREFIX,);
    at !== (-1);
    at = report.indexOf(
      GLIBC_PREFIX,
      at + GLIBC_PREFIX.length,
    )
  ) {
    /**
     Where the version number starts.
     */
    const start = at + GLIBC_PREFIX.length;
    /**
     Where it ends, which is the start when no digit follows the prefix.
     */
    let end = start;
    if ((start < report.length) && DIGITS.includes(report.charAt(start,),)) {
      while ((end < report.length) && VERSION_CHARACTERS.includes(report.charAt(end,),))
        end += 1;
      found.add(report.slice(
        start,
        end,
      ),);
    }
  }
  return [...found,];
}
