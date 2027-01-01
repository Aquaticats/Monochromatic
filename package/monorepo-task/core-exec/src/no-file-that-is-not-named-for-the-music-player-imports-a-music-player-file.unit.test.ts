/**
 Guards the split of `core-exec` by job: a file of this folder whose name does not begin with
 `music-player-` or `testing-music-player-` must not import, by a relative source path, a file whose name
 begins so. When such a file moved with the music player's part, this folder would need that part and that
 part would need this folder. Built `dist` seams are not source files of this folder and are out of scope;
 a source import is one whose relative path resolves inside this folder.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Prefix of a file belonging to the music player's part.
 */
const MUSIC_PLAYER_PREFIX = 'music-player-';

/**
 Prefix of a testing seam belonging to the music player's part.
 */
const TESTING_MUSIC_PLAYER_PREFIX = 'testing-music-player-';

/**
 Whether a file name begins with one of the music player's prefixes.

 @param name - File name

 @returns Whether it does

 @example
 ```ts
 isNamedForTheMusicPlayer('music-player-release.ts'); // true
 ```
 */
function isNamedForTheMusicPlayer(name: string,): boolean {
  return name.startsWith(MUSIC_PLAYER_PREFIX,) || name.startsWith(TESTING_MUSIC_PLAYER_PREFIX,);
}

/**
 Every import, re-export and dynamic import specifier of one file text.

 @param text - Whole file text

 @returns The specifiers, in the order they stand

 @example
 ```ts
 importSpecifiersOf("import { x } from './y.ts';"); // ['./y.ts']
 ```
 */
function importSpecifiersOf(text: string,): readonly string[] {
  /**
   Specifiers matched by one import form at a time.
   */
  const specifiers: string[] = [];
  /* oxlint-disable no-restricted-syntax/no-regex -- why regex: module specifiers in one whole file text, two fixed keyword leads before a quoted path; input-bound: one source file; backtracking-safety: each quantifier follows a fixed literal lead and a quote class cannot overlap it. */
  for (const match of text.matchAll(/\bfrom\s*['"](?<fromSpecifier>[^'"]+)['"]|\bimport\s*(?:\(\s*)?['"](?<importSpecifier>[^'"]+)['"]/gu,))
    specifiers.push(match.groups?.fromSpecifier ?? match.groups?.importSpecifier ?? '',);
  /* oxlint-enable no-restricted-syntax/no-regex */
  return specifiers;
}

/**
 The imports of music-player files that files not named for the music player make.

 @param folder - Folder holding the files, as an absolute path

 @param texts - File name to whole text, for the files directly in the folder

 @returns One entry per offending import, `importer -> specifier`

 @example
 ```ts
 importOffencesOf({ folder: '/src', texts: new Map(), }); // []
 ```
 */
function importOffencesOf(
  {
    folder,
    texts,
  }: {
    readonly folder: string;
    readonly texts: ReadonlyMap<string, string>;
  },
): readonly string[] {
  /**
   Offending imports found so far.
   */
  const offences: string[] = [];
  for (const [name, text,] of [...texts.entries()].toSorted(function byName(
    left: readonly [string, string],
    right: readonly [string, string],
  ): number {
    return left[0].localeCompare(right[0],);
  },)) {
    if (isNamedForTheMusicPlayer(name,))
      continue;
    for (const specifier of importSpecifiersOf(text,)) {
      if ((!specifier.startsWith('./')) && (!specifier.startsWith('../')))
        continue;
      /**
       Where the specifier resolves, against the importer's folder.
       */
      const target = resolve(
        folder,
        specifier,
      );
      /**
       Where the target stands from the folder, so a built seam outside it is out of scope.
       */
      const fromFolder = relative(
        folder,
        target,
      );
      if (fromFolder.startsWith('..',))
        continue;
      if (isNamedForTheMusicPlayer(basename(target,),))
        offences.push(`${name} -> ${specifier}`);
    }
  }
  return offences;
}

/**
 Every TypeScript source file of this folder, by name.

 @returns File name to whole text

 @example
 ```ts
 const texts = await sourceTextsOf();
 ```
 */
async function sourceTextsOf(): Promise<ReadonlyMap<string, string>> {
  /**
   This folder.
   */
  const folder = import.meta.dirname;
  /**
   Source files directly in this folder.
   */
  const found: string[] = [];
  for await (const name of glob('*.ts', { cwd: folder, },))
    found.push(name,);
  const names = found.toSorted();
  /**
   Every file's text, read beside the others.
   */
  const entries = await Promise.all(names.map(async function textOf(name: string,): Promise<readonly [
    string,
    string
  ]> {
    return [
      basename(name,),
      await readFile(
        join(
          folder,
          name,
        ),
        'utf8',
      ),
    ];
  },),);
  return new Map(entries,);
}

await describe({
  name: '',
  children: [
    it({
      name: 'finds no such import in this folder',
      fn: async () => {
        /**
         This folder, which the test file stands in.
         */
        const folder = import.meta.dirname;
        expect(importOffencesOf({
          folder,
          texts: await sourceTextsOf(),
        },),).toEqual([]);
      },
    },),
    it({
      name: 'names an import of a music-player file from a file not named for it, and no other',
      fn: async () => {
        /**
         A folder holding the cases, with the built seams of its tests outside it.
         */
        const folder = join(
          dirname(import.meta.dirname,),
          'src',
        );
        /**
         Specifiers of the cases, built apart so this file's own text holds no import a scan could read.
         */
        const offender = `./${MUSIC_PLAYER_PREFIX}thing.ts`;
        const seam = `./${TESTING_MUSIC_PLAYER_PREFIX}seam.ts`;
        const plain = './plain-thing.ts';
        const built = '../dist/final/node/testing-music-player-release.mjs';
        /**
         One import of the offender, as text.
         */
        const offenderImport = `import { x } from '${offender}';\n`;
        expect(importOffencesOf({
          folder,
          texts: new Map([
            [
              'a-tool.ts',
              `${offenderImport}import { y } from '${plain}';\nexport { z } from '${seam}';\nconst builtSeam = await import('${built}');\n`,
            ],
            [
              'music-player-tool.ts',
              offenderImport,
            ],
            [
              'testing-music-player-tool.ts',
              offenderImport,
            ],
          ],),
        },),).toEqual([
          `a-tool.ts -> ${offender}`,
          `a-tool.ts -> ${seam}`,
        ],);
      },
    },),
  ],
},);
