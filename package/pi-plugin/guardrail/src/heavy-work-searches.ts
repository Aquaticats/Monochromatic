/**
 Tells whether a search walks a whole repository.

 @module
 */

import {
  isAbsolute,
  join,
} from 'node:path';

import { folderOfWord, } from './heavy-work-paths.ts';
import type { HeavyWorkFiles, } from './heavy-work-types.ts';

//region Constants

/**
 Search options whose value is the next word, so that word is no path.
 */
const OPTIONS_WITH_VALUE: ReadonlySet<string> = new Set([
  '--glob',
  '--iglob',
  '--max-depth',
  '--type',
  '--type-not',
  '-A',
  '-B',
  '-C',
  '-d',
  '-E',
  '-g',
  '-m',
  '-t',
  '-T',
]);

/**
 Options that give the pattern as their value, so no positional word is the pattern.
 */
const PATTERN_OPTIONS: ReadonlySet<string> = new Set([
  '--regexp',
  '-e',
  '-f',
]);

/**
 Options that limit how deep a search goes.
 */
const DEPTH_OPTIONS: ReadonlySet<string> = new Set([
  '--max-depth',
  '-d',
  '-maxdepth',
]);

/**
 Deepest search that lists a folder itself and walks no folder below it.
 */
const SHALLOW_DEPTH = 1;

//endregion Constants

//region Search

/**
 Tells whether the search is told to stay in the folder it names.

 @param args - words after the program

 @returns whether a depth option keeps it from walking below

 @example
 ```ts
 isShallow(['.', '-maxdepth', '1']); // true
 ```
 */
function isShallow(args: readonly string[],): boolean {
  return args.some(function limitsDepth(
    word,
    at,
  ) {
    /**
     Option and, for `--max-depth=1`, the value written with it.
     */
    const [option = '', attached,] = word.split('=',);
    return DEPTH_OPTIONS.has(option,) && (Number(attached ?? args[at + 1],) <= SHALLOW_DEPTH);
  },);
}

/**
 Tells whether `grep` is told to walk folders.

 @param args - words after `grep`

 @returns whether an option asks for a recursive search

 @example
 ```ts
 isRecursiveGrep(['-rn', 'x']); // true
 ```
 */
function isRecursiveGrep(args: readonly string[],): boolean {
  return args.some(function asksToRecurse(word,) {
    if (word.startsWith('--',))
      return (word === '--recursive') || (word === '--dereference-recursive');
    return word.startsWith('-',) && (word.includes('r',) || word.includes('R',));
  },);
}

/**
 Splits a search's words into the paths it names.

 @param program - search program, `git grep` included

 @param args - words after it

 @returns paths as spelled, none when the search names no path

 @example
 ```ts
 searchedPaths({ program: 'rg', args: ['needle', 'a', 'b'] }); // ['a', 'b']
 ```
 */
function searchedPaths({
  program,
  args,
}: {
  readonly program: string;
  readonly args: readonly string[];
},): readonly string[] {
  /**
   Positional words: the pattern, unless an option gave it, and the paths.
   */
  const positional: string[] = [];
  /**
   Whether the first positional word is the pattern: `find` has none, an option may give it,
   and `rg --files` lists names only.
   */
  const firstIsPattern = (program !== 'find') && (!args
    .some(function givesOrNeedsNoPattern(word,) {
      return PATTERN_OPTIONS.has(word,) || (word === '--files');
    },));
  for (let at = 0; at < args.length; at += 1) {
    /**
     Word read.
     */
    const word = args[at] ?? '';
    /**
     Whether this word begins the expression of `find`, after which no word is a path.
     */
    const beginsExpression = word.startsWith('-',)
      || (word === '(')
      || (word === '!');
    if ((program === 'find') && beginsExpression)
      break;
    if (PATTERN_OPTIONS.has(word,) || OPTIONS_WITH_VALUE.has(word,))
      at += 1;
    else if (!word.startsWith('-',))
      positional.push(word,);
  }
  return firstIsPattern ? positional.slice(1,) : positional;
}

/**
 Tells whether a search walks a whole repository: a path it searches holds `.git`.

 @param program - `rg`, `grep`, `fd`, `find` or `git grep`

 @param args - words after the program

 @param cwd - folder it starts in

 @param folderKnown - whether that folder can be told

 @param inputIsGiven - whether it is handed its input: a pipe, a `<` or paths from `xargs`

 @param files - file system questions

 @returns whether it searches from the root of a checkout

 @example
 ```ts
 await searchesARoot({ program: 'rg', args: ['x', '.'], cwd: '/repo', folderKnown: true, inputIsGiven: false, files });
 ```
 */
async function searchesARoot({
  program,
  args,
  cwd,
  folderKnown,
  inputIsGiven,
  files,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly folderKnown: boolean;
  readonly inputIsGiven: boolean;
  readonly files: HeavyWorkFiles;
},): Promise<boolean> {
  if (((program === 'grep') && (!isRecursiveGrep(args,))) || isShallow(args,))
    return false;
  /**
   Paths the words name.
   */
  const named = searchedPaths({
    program,
    args,
  },);
  // `rg` reads what it is handed when no path is named; the others walk the folder they start in.
  /**
   Whether the words name no path.
   */
  const namesNoPath = named.length === 0;
  if (namesNoPath
    && inputIsGiven
    && (program === 'rg'))
    return false;
  /**
   Paths that can be told: a relative one of an unknown folder cannot.
   */
  const told = (namesNoPath ? ['.',] : named).filter(function canBeTold(path,) {
    return folderKnown
      || isAbsolute(path,)
      || path
        .startsWith('~',);
  },);
  /**
   Whether each holds a checkout.
   */
  const holds = await Promise.all(told.map(async function holdsCheckout(path,) {
    return await files.exists(join(
      folderOfWord({
        word: path,
        cwd,
        home: files.home,
      },),
      '.git',
    ),);
  },),);
  return holds.includes(true,);
}

//endregion Search

export { searchesARoot, };
