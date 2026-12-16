/**
 Round 11 of the crate split, read out of the plan's own decision about which libraries are lifted and out of the package
 folders it names.

 The decision is a goal and never a status. It lists the libraries that become packages of their own, in the order of the
 lifts, and the crate names whose files fold into the program; no row of it says whether a library stands, so the reading
 compares the tree with it and never reads an answer out of it.
 */
import { join, } from 'node:path';

import {
  CORE_RUST_FOLDER,
  type CrateSources,
  type ReadingContext,
  type RoundReading,
  UNREAD_LIFT,
} from './the-crate-split-rounds-left-reading.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import { liftedLibrariesReadingOf, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  liftedLibraryReadingsOf,
} from './the-crate-split-rounds-left-whether-a-library-has-left.ts';
import { everyLibrarySentenceOf, } from './the-crate-split-rounds-left-the-sentence-a-librarys-line-prints.ts';

/**
 Round 11, `refactor/git-policy-cli-split-lift-<library>`: step 10's lifts.

 Each library the plan lifts has left the program crate when every fact the plan's step 10 and its stand-alone test give can
 be read from the tree can hold, which `the-crate-split-rounds-left-whether-a-library-has-left.ts` reads together: a
 manifest stands at `package/<job>/core-rust/Cargo.toml` and declares a package, with a `README.md` and a `mise.toml`
 beside it; the package holds source of its own; no file the placing gives the library still stands under the program
 crate's `src` folder; every file the placing gives it stands at the path its placement names; its files write no crate of
 the program; its manifest names a path dependency pinned to one version for every library crate its files name and names
 no crate of the program; and the program's manifest names the library wherever a file of the program names its crate. A
 manifest alone is not a lift: it can be written while every file the plan gives the library still stands in the program
 crate, which is the state both this line and round 10 must not read done. The names and the count come from the plan's
 data, so the line does not go stale as a library is added to the order, and the line prints how many rows of the plan's
 data name each library beside how many of the files the placing gives it still stand.

 What no reading of files proves is that the package builds, lints and passes its tests from its own manifest, which the
 plan's stand-alone test asks and the plan's "How standing alone will be shown" shows by running them. The line says so on
 every run.

 @param root - repository root the data and the package folders are read from

 @param sources - the program crate's sources, read once for every predicate

 @returns the reading, done when every library the plan lifts has left the program crate

 @example
 ```ts
 const reading = await roundEleven({ root: '/repo', sources });
 ```
 */
export async function roundEleven({
  root,
  sources,
}: ReadingContext & {
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The decision about the libraries the plan lifts, and the refusal when it holds no list this round can read.
   */
  const decision = await liftedLibrariesReadingOf({ root, },);
  if (decision.problem !== undefined) {
    return {
      number: 11,
      round: 'split-lift-<library>',
      done: false,
      read: {
        count: 1,
        noun: 'entry',
      },
      reason: `no lift is known: ${decision.problem}`,
    };
  }
  /**
   The libraries the plan lifts, in the order it lifts them, which is the decision this round stands on.
   */
  const libraries = decision.lifted;
  /**
   One reading per library, each asked of the four facts that make a lift.
   */
  const readings = await liftedLibraryReadingsOf({
    root,
    sources,
    libraries,
  },);
  /**
   Those that have not left the program crate.
   */
  const absent = readings.filter(function notLifted(reading) {
    return !reading.lifted;
  },);
  return {
    number: 11,
    round: 'split-lift-<library>',
    done: (absent.length === 0) && (readings.length > 0),
    read: {
      count: readings.length,
      noun: 'entries',
    },
    reason: readings.length === 0
      ? `the plan lifts no library, so nothing proves a lift; ${UNREAD_LIFT}`
      : `${everyLibrarySentenceOf({ readings, },)}; ${UNREAD_LIFT}`,
  };
}

/**
 The manifest of one library the plan names.

 @param root - repository root the package folders are read from

 @param library - the library's job name, which the plan gives its package folder

 @returns absolute path of the manifest the library would publish itself with

 @example
 ```ts
 const manifest = libraryManifestOf({ root: '/repo', library: 'safe-file-saving' });
 ```
 */
export function libraryManifestOf({
  root,
  library,
}: {
  readonly root: string;
  readonly library: string;
},): string {
  return join(
    root,
    'package',
    library,
    CORE_RUST_FOLDER,
    'Cargo.toml',
  );
}

/**
 A path of the tree as a reading's reason names it, which every reading of this file answers with.

 @param root - repository root the path sits under

 @param path - absolute path to name

 @returns the path a reader opens from the repository's top level

 @example
 ```ts
 const named = namedInTree({ root: '/repo', path: '/repo/package/git-policy/cli/Cargo.toml' });
 ```
 */
export function namedInTree({
  root,
  path,
}: {
  readonly root: string;
  readonly path: string;
},): string {
  return nameInTree({
    root,
    path,
  },);
}
