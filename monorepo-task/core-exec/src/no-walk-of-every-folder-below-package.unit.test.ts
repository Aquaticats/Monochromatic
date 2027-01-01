/**
 No program or test of ours finds files by walking every folder below `package/`.

 Such a walk lists every folder there: each source folder, each build output it
 is not told to leave out, and every installed dependency when it is told
 nothing. `listFilesWithGit` of the test harness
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
 What stands before the parenthesis of a call that walks the folders its pattern
 names.
 */
const GLOB_CALLS: readonly string[] = [
  'glob',
  'globSync',
  'new Glob',
  'new Bun.Glob',
];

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
 A program's text before a pattern, back to the mark that takes the pattern: the
 white space before it left out, and the patterns listed before it, and the
 opening bracket of that list.

 @param before - Text up to the pattern's quote

 @returns The text up to that mark, or the empty text where the patterns before are no list of texts

 @example
 ```ts
 textBeforeTheList("glob(['a', ",); // 'glob('
 ```
 */
function textBeforeTheList(before: string,): string {
  /**
   The text with the earlier patterns of a list taken off its end.
   */
  const earlier = (function withoutEarlierPatterns(): string {
    let rest = before.trimEnd();
    while (rest.endsWith(',',)) {
      rest = rest.slice(0, -1,).trimEnd();
      /**
       Quote the pattern before ends with.
       */
      const quote = rest.slice(-1,);
      if (!QUOTES.has(quote,))
        return '';
      rest = rest.slice(
        0,
        rest.lastIndexOf(
          quote,
          rest.length - 2,
        ),
      )
        .trimEnd();
    }
    return rest;
  })();
  return earlier.endsWith('[',)
    ? earlier.slice(0, -1,).trimEnd()
    : earlier;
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
   Text before the pattern, ending where its call opens.
   */
  const opened = textBeforeTheList(text.slice(
    0,
    at - 1,
  ),);
  if (!opened.endsWith('(',))
    return false;
  /**
   Text before the parenthesis.
   */
  const called = opened.slice(0, -1,).trimEnd();
  return GLOB_CALLS.some(function isCalled(call,): boolean {
    return called.endsWith(call,) && (!isNameCharacter(called.charAt(called.length - call.length - 1,),));
  },);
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
  for (let at = text.indexOf(EVERY_FOLDER,); at !== (-1); at = text.indexOf(
    EVERY_FOLDER,
    at + 1,
  )) {
    if (isGivenToAGlob({
      text,
      at,
    },))
      return true;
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
