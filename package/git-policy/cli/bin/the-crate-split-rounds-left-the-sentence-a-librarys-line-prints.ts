/**
 The sentences rounds 10 and 11 print about a library's lift: what one library's line says, and what every library's line
 says when it asks about all of them.

 A sentence names every fact that does not hold, in the order the reading finds them, and the counts it prints are the
 places the plan's data names for the library and the files the placing gives it that still stand in the program crate. The
 reading that answers the facts is `the-crate-split-rounds-left-whether-a-library-has-left.ts`, which this file prints and
 never asks; the fields it reads are named here so the sentences can stand apart from the reading that fills them.
 */
import {
  CORE_RUST_FOLDER,
  PACKAGE_FOLDER,
  PROGRAM_MANIFEST,
} from './the-crate-split-rounds-left-reading.ts';

/**
 The page step 10 asks a lift to write beside its manifest, which the lifted sentence says stands there.
 */
const README_FILE = 'README.md';

/**
 The task file step 10 asks a lift to write beside its manifest.
 */
const MISE_FILE = 'mise.toml';

/**
 The facts of one library's lift that its line prints, as the reading answers them.

 It is the reading's own shape, read through the fields a sentence names, so a reading and a sentence can be written apart
 without either holding a copy of the other's answer.
 */
export type SentenceReading = {
  /**
   The library's job name, which the plan gives its package folder.
   */
  readonly library: string;
  /**
   Its manifest's path, as a reader opens it from the repository's top level.
   */
  readonly manifest: string;
  /**
   How many Rust sources its package holds, under `package/<job>/core-rust`.
   */
  readonly packageSources: number;
  /**
   How many rows of the plan's data name the library.
   */
  readonly namedPlaces: number;
  /**
   The files standing under the program crate's source root that the placing gives it, by their path under `src`.
   */
  readonly stillStanding: readonly string[];
  /**
   Whether every fact the reading asks holds.
   */
  readonly lifted: boolean;
  /**
   One sentence for each fact that does not hold.
   */
  readonly why: readonly string[];
};

/**
 What one library's line says about its own lift, for the round that asks about one library.

 @param reading - the library's reading

 @returns the sentence the line prints after the library's name, which names every fact that does not hold

 @example
 ```ts
 const said = oneLibrarySentenceOf({ reading });
 ```
 */
export function oneLibrarySentenceOf({ reading, }: {
  readonly reading: SentenceReading;
},): string {
  /**
   The places and the files still standing, as the line prints them for one library.
   */
  const counts = countsSentenceOf({ reading, },);
  if (!reading.lifted) {
    /**
     The facts that do not hold, as one sentence.
     */
    const why = reading.why
      .join('; ',);
    return `${reading.library} does not read lifted: ${why}; files the placing gives it: ${counts}`;
  }
  return `${reading.library} reads lifted: its manifest stands at ${reading.manifest} with a ${README_FILE} and a `
    + `${MISE_FILE} beside it, its package holds ${
      String(reading.packageSources,)
    } Rust sources of its own that name no crate of the program and owe their own library crates a path dependency pinned `
    + `to one version, and none of the files the placing gives it stands in ${PACKAGE_FOLDER}/src; files the `
    + `placing gives it: ${counts}`;
}

/**
 What every library's line says about their lifts, for the round that asks about all of them.

 @param readings - one reading per library the plan lifts, in the line's order

 @returns the sentence the line prints, which names every library that does not read lifted and how far each lift is

 @example
 ```ts
 const said = everyLibrarySentenceOf({ readings });
 ```
 */
export function everyLibrarySentenceOf({ readings, }: {
  readonly readings: readonly SentenceReading[];
},): string {
  /**
   The places and the files still standing, as the line prints them for every library.
   */
  const counts = readings.map(function said(reading) {
    return countsSentenceOf({ reading, },);
  },)
    .join('; ',);
  /**
   The libraries that do not read lifted.
   */
  const absent = readings.filter(function notLifted(reading) {
    return !reading.lifted;
  },);
  if (absent.length > 0) {
    /**
     Each library that does not read lifted, with the facts that do not hold for it.
     */
    const named = absent.map(function said(reading) {
      return `${reading.library} (${reading.why
        .join('; ',)})`;
    },)
      .join('; ',);
    return `${String(absent.length,)} of ${String(readings.length,)} libraries do not read lifted: ${named}; files the `
      + `placing gives each library: ${counts}`;
  }
  /**
   How many files the placing gives the libraries together still stand in the program crate.
   */
  const standingNow = readings
    .flatMap(function standing(reading) {
      return reading.stillStanding;
    },)
    .length;
  return `every one of the ${String(readings.length,)} libraries reads lifted: each holds a manifest under `
    + `package/<job>/${CORE_RUST_FOLDER} with a ${README_FILE} and a ${MISE_FILE} beside it, source of its own that names `
    + `no crate of the program and holds a path dependency pinned to one version for each library crate its files name, ${
      standingNow === 0
        ? 'none of the files the placing gives them stands'
        : `files the placing gives them that still stand: ${String(standingNow,)}`
    } in ${PACKAGE_FOLDER}/src, and ${PROGRAM_MANIFEST} names every library a file of the program names; files the `
    + `placing gives each library: ${counts}`;
}

/**
 How far one library's lift has come: the places the plan's data names for it, and the files of those still inside the
 program crate.

 @param reading - the library's reading

 @returns `<job>: places <n>, standing <m>`

 @example
 ```ts
 const counted = countsSentenceOf({ reading });
 ```
 */
function countsSentenceOf({ reading, }: {
  readonly reading: SentenceReading;
},): string {
  /**
   The files the placing gives it that still stand inside the program crate.
   */
  const filesStanding = reading.stillStanding;
  return `${reading.library}: places ${String(reading.namedPlaces,)}, standing ${String(filesStanding.length,)}`;
}
