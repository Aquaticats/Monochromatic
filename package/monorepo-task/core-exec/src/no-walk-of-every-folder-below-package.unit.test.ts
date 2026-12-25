/**
 No program or test of ours finds files by walking every folder below `package/`.

 Such a walk lists every folder of every installed dependency and build tree
 before it can leave any of them out. `listFilesWithGit` of the test harness
 asks Git's index instead, and a walk of one level for each part of a path,
 such as the manifests two folders below `package/`, lists only those levels.

 This sees one form of such a walk: a call of `glob`, `globSync` or `new Glob`
 whose pattern is written where it is called and begins with `package` and two
 stars. It does not see a pattern held in a variable, a walk from the repository
 root whose pattern begins with two stars, folders read one by one, or Rust.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Absolute path of the repository's top folder.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The pattern no walk may be given, put together so this file does not hold it.
 */
const EVERY_FOLDER = ['package', '**',].join('/',);

/**
 Files that hold programs or tests. Documents and the scripts kept beside them
 as records are not run, so `doc/` is left out.
 */
const PROGRAMS: readonly string[] = [
  '*.ts',
  '*.mts',
  '*.js',
  '*.mjs',
  'BUILD',
  '*/BUILD',
  ':(exclude)doc/**',
];

/**
 Characters a pattern is written between.
 */
const QUOTES: ReadonlySet<string> = new Set([
  "'",
  '"',
  '`',
],);

/**
 Functions that walk the folders their pattern names.
 */
const GLOB_FUNCTIONS: ReadonlySet<string> = new Set([
  'glob',
  'globSync',
],);

/**
 What stands before `Glob` where one is made.
 */
const WHERE_A_GLOB_IS_MADE: readonly string[] = [
  'new ',
  'new Bun.',
];

/**
 Index of the last character before another that is not white space.

 @param text - Text looked in

 @param end - Index searched back from, itself left out

 @returns That index, or -1 when only white space is before

 @example
 ```ts
 lastMarkBefore({ text: 'a  b', end: 3, },); // 0
 ```
 */
function lastMarkBefore({
  text,
  end,
}: {
  readonly text: string;
  readonly end: number;
},): number {
  /**
   Index being looked at.
   */
  let index = end - 1;
  while ((index >= 0) && (text.charAt(index,).trim() === ''))
    index -= 1;
  return index;
}

/**
 Whether a character can be part of the name of a function.

 @param character - One character, or the empty text

 @returns Whether it is a letter, a digit, `_` or `$`

 @example
 ```ts
 isNameCharacter('b',); // true
 ```
 */
function isNameCharacter(character: string,): boolean {
  return (character.toLowerCase() !== character.toUpperCase())
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '$');
}

/**
 Whether the pattern written at an index is one a glob is given: its first
 argument, or a member of a list that is.

 @param text - Program's text

 @param at - Index where the pattern begins, just after its quote

 @returns Whether a call of `glob`, `globSync` or `new Glob` is given it

 @example
 ```ts
 isGivenToAGlob({ text: "glob('x')", at: 6, },); // true
 ```
 */
function isGivenToAGlob({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): boolean {
  if (!QUOTES.has(text.charAt(at - 1,),))
    return false;
  /**
   Index of the mark before the pattern's quote, moved back over the patterns
   before it in a list.
   */
  let mark = lastMarkBefore({
    text,
    end: at - 1,
  },);
  while (text.charAt(mark,) === ',') {
    /**
     Index of the closing quote of the pattern before.
     */
    const closing = lastMarkBefore({
      text,
      end: mark,
    },);
    if (!QUOTES.has(text.charAt(closing,),))
      return false;
    mark = lastMarkBefore({
      text,
      end: text.lastIndexOf(
        text.charAt(closing,),
        closing - 1,
      ),
    },);
  }
  if (text.charAt(mark,) === '[') {
    mark = lastMarkBefore({
      text,
      end: mark,
    },);
  }
  if (text.charAt(mark,) !== '(')
    return false;
  /**
   Index after the last character of the called name.
   */
  const end = lastMarkBefore({
    text,
    end: mark,
  },) + 1;
  /**
   Index of the first character of the called name.
   */
  let start = end;
  while ((start > 0) && isNameCharacter(text.charAt(start - 1,),))
    start -= 1;
  /**
   Called name.
   */
  const name = text.slice(
    start,
    end,
  );
  return GLOB_FUNCTIONS.has(name,) || ((name === 'Glob') && WHERE_A_GLOB_IS_MADE.some(function precedes(making,) {
    return text.slice(
      0,
      start,
    )
      .endsWith(making,);
  },));
}

/**
 Whether a program walks every folder below `package/`.

 @param text - Program's text

 @returns Whether a glob is given a pattern that begins there

 @example
 ```ts
 walksEveryFolder("glob('x')",); // false
 ```
 */
function walksEveryFolder(text: string,): boolean {
  /**
   Index of the next place the text holds the beginning of such a pattern.
   */
  let at = text.indexOf(EVERY_FOLDER,);
  while (at !== (-1)) {
    if (isGivenToAGlob({
      text,
      at,
    },))
      return true;
    at = text.indexOf(
      EVERY_FOLDER,
      at + 1,
    );
  }
  return false;
}

/**
 Most characters of one of Git's listings.
 */
const LONGEST_LISTING = 1 << 28;

/**
 Programs that may hold the pattern: those whose staged text does, which Git
 finds in its own objects without opening the files. A program counts once Git
 holds its text.

 @returns Paths relative to the repository root, of files the working folder holds

 @throws Error when Git ends other than with what it found or found nothing

 @example
 ```ts
 programsToRead();
 ```
 */
function programsToRead(): readonly string[] {
  /**
   How the search ended.
   */
  const search = spawnSync(
    'git',
    [
      '-C',
      REPOSITORY_ROOT,
      'grep',
      '--cached',
      '-z',
      '-l',
      '--fixed-strings',
      EVERY_FOLDER,
      '--',
      ...PROGRAMS,
    ],
    {
      encoding: 'utf8',
      maxBuffer: LONGEST_LISTING,
    },
  );
  // Git ends with status 1 when no staged file holds the text.
  if ((search.status !== 0) && (search.status !== 1))
    throw new Error(`git grep failed: ${search.stderr}`,);
  return search.stdout
    .split('\0',)
    .filter(function isPresent(path,): boolean {
      return (path !== '') && existsSync(join(
        REPOSITORY_ROOT,
        path,
      ),);
    },);
}

await describe({
  name: 'walks of every folder below package/',
  children: [
    it({
      name: 'sees a pattern written on the call, on the next line or in a list, and no other',
      fn: async () => {
        for (const walk of [
          `glob('${EVERY_FOLDER}/BUILD', { cwd, },)`,
          `globSync(\n  "${EVERY_FOLDER}/*.ts",\n)`,
          `glob(['BUILD', '${EVERY_FOLDER}/BUILD',],)`,
          `new Glob(\`${EVERY_FOLDER}/package.json\`)`,
          `new Bun.Glob('${EVERY_FOLDER}/package.json',)`,
          `await fs.glob("${EVERY_FOLDER}/*.ts",)`,
        ]) {
          expect(walksEveryFolder(walk,),).toBe(true,);
        }
        for (const other of [
          `glob('package/*/*/BUILD', { cwd, },)`,
          `listFilesWithGit({ pathspecs: [':(glob)${EVERY_FOLDER}/BUILD',], },)`,
          `const reads = ['${EVERY_FOLDER}/*.kt',];`,
          `isGlob('${EVERY_FOLDER}/*.kt',)`,
        ]) {
          expect(walksEveryFolder(other,),).toBe(false,);
        }
      },
    },),

    it({
      name: 'finds none in any program or test of the repository',
      fn: async () => {
        /**
         Programs that walk every folder below `package/`.
         */
        const walking = (await Promise.all(programsToRead()
          .map(async function walkingProgram(path,): Promise<readonly string[]> {
            /**
             Text of the program as the working folder holds it.
             */
            const text = await readFile(
              join(
                REPOSITORY_ROOT,
                path,
              ),
              'utf8',
            );
            return walksEveryFolder(text,) ? [path,] : [];
          },),)).flat();
        expect(walking,).toEqual([],);
      },
    },),
  ],
},);
