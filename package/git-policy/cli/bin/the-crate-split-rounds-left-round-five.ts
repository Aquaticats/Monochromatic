/**
 Round 5 of the crate split, read out of the two facts the plan's placement data gives: which crate each source file goes
 to, and which crate each module it names at the crate root goes to.

 The reading is the plan's own relation: a source file the plan places in a library names a module the plan places in the
 program crate, through `crate::`, which is how this crate names its own modules at the root. A lifted library names
 another crate instead, so the count falls to zero as the uses close.

 The record's own number (51 uses in 23 files on 2026-12-07) was taken by a script of that round which is not kept, so
 this reading counts the relation itself rather than agreeing with a count no file holds. It prints how many sources the
 data places in a library and how many paths name a module it places in no one crate, so a reader can see how much of the
 relation it measured.
 */
import { basename, } from 'node:path';

import {
  type CratePlacement,
  cratePlacementOf,
} from './the-crate-split-rounds-left-placement-readings.ts';
import {
  type CrateSources,
  PROGRAM_CRATE,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import {
  firstFew,
  isNameCharacter,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { sourceRootOf, } from './the-crate-split-rounds-left-sources.ts';

/**
 The spelling of a path from the crate root, which this crate's own modules are named through.
 */
const AT_THE_CRATE_ROOT = 'crate::';

/**
 The crate one source file goes to, as the plan's own data places it.

 A module the data does not know takes the crate its source folder shares, and a file neither rule places is read as the
 program's own, so an unknown file is never counted as a library's.

 @param placement - the plan's placement maps

 @param source - absolute path of the source

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns the crate name

 @example
 ```ts
 const crate = crateOfSource({ placement, source: '/repo/package/git-policy/cli/src/native/lock/mod.rs', sourceRoot: '/repo/package/git-policy/cli/src' });
 ```
 */
function crateOfSource({
  placement,
  source,
  sourceRoot,
}: {
  readonly placement: CratePlacement;
  readonly source: string;
  readonly sourceRoot: string;
},): string {
  /**
   The source's path under `src`, which is how the plan's folder map is keyed.
   */
  const under = nameInTree({
    root: sourceRoot,
    path: source,
  },);
  /**
   Where the file's own name begins.
   */
  const cut = under.lastIndexOf('/',);
  /**
   The folder the file sits in, keyed the way the plan's folder map is.
   */
  const folder = cut === (-1) ? '' : under.slice(
    0,
    cut,
  );
  return placement.byModule
    .get(basename(source,)
      .replace(
      '.rs',
      '',
      ),)
    ?? placement.byFolder
      .get(folder,)
    ?? PROGRAM_CRATE;
}

/**
 The names of the crate-root modules one text names, in the order they stand.

 @param text - one source file's text

 @returns the first path segment of every `crate::` path the text writes

 @example
 ```ts
 const names = crateRootNamesIn({ text: 'use crate::one_module::thing;' });
 ```
 */
function crateRootNamesIn({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The names found so far.
   */
  const names: string[] = [];
  /**
   Where the next `crate::` stands, and `-1` once none stands further on.
   */
  const found = { at: text.indexOf(AT_THE_CRATE_ROOT,), };
  while (found.at !== (-1)) {
    /**
     Where the name after `crate::` begins.
     */
    const from = found.at + AT_THE_CRATE_ROOT.length;
    /**
     How far the name runs, and whether the text holds a character at that place.
     */
    const run = { end: from, };
    while (run.end < text.length) {
      /**
       Whether the character at that place may stand in a name.
       */
      const inName = isNameCharacter({
        line: text,
        index: run.end,
      },);
      if (!inName)
        break;
      run.end += 1;
    }
    if (run.end > from)
      names.push(text.slice(
        from,
        run.end,
      ),);
    found.at = text.indexOf(
      AT_THE_CRATE_ROOT,
      run.end,
    );
  }
  return names;
}

/**
 Round 5, `refactor/git-policy-cli-split-libraries-stand-alone`: step 5's changes, which remove the uses that keep a
 library from standing alone.

 @param root - repository root the plan's data is read from

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when no library-placed file names a program-placed module

 @example
 ```ts
 const reading = await roundFive({ root: '/repo', sources });
 ```
 */
export async function roundFive({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The plan's placement maps.
   */
  const placement = await cratePlacementOf({ root, },);
  /**
   The crate's `src` folder, which is where the plan's paths start.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   What the reading found: the uses, the files that make them, the paths the data cannot place, and how many sources it
   does place in a library.
   */
  const found = {
    uses: 0,
    files: 0,
    examples: [] as string[],
    placed: 0,
    unplaceable: 0,
  };
  for (const source of sources.sources) {
    if (crateOfSource({
      placement,
      source,
      sourceRoot,
    },) === PROGRAM_CRATE)
      continue;
    found.placed += 1;
    /**
     How many program-placed modules this file names.
     */
    const here = crateRootNamesIn({ text: sources.texts
      .get(source,)
      ?? '', },)
      .filter(function namesTheProgram(name) {
        /**
         The crate the plan places that module in, and nothing when it places the module in no one crate.
         */
        const crate = placement.byModule
          .get(name,)
          ?? placement.byFolder
            .get(`native/${name}`,);
        if (crate === undefined) {
          found.unplaceable += 1;
          return false;
        }
        return crate === PROGRAM_CRATE;
      },)
      .length;
    if (here === 0)
      continue;
    found.uses += here;
    found.files += 1;
    found.examples
      .push(
      nameInTree({
        root,
        path: source,
      },),
      );
  }
  return {
    number: 5,
    round: 'split-libraries-stand-alone',
    done: found.uses === 0,
    read: {
      count: sources.sources
        .length,
      noun: 'source files',
    },
    reason: found.uses === 0
      ? 'no file the plan places in a library names a module the plan places in the program'
      : `${String(found.uses,)} uses in ${String(found.files,)} files keep a library from standing alone: ${
        firstFew(found.examples,)
      }; the plan places ${String(found.placed,)} of these ${String(sources.sources
        .length,)} sources in a library, `
        + `and ${String(found.unplaceable,)} paths name a module it places in no one crate, which this reading cannot `
        + 'count',
  };
}
