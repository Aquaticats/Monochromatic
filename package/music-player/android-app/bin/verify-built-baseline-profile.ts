#!/usr/bin/env node
/**
 Checks that the baseline profile R8 rewrote for the release APK names a method of the rows each list draws.

 The check reads the built profile text and R8's mapping, so a renamed method still passes through its source file,
 and a test fails when a row falls out of the profile again.

 @example
 ```bash
 node bin/verify-built-baseline-profile.ts build/intermediates/r8_art_profile/release/minifyReleaseWithR8/baseline-prof.txt build/outputs/mapping/release/mapping.txt
 ```
 */

import { readFileSync, } from 'node:fs';

/** Package that holds the app's Kotlin classes. */
const PACKAGE_NAME = 'dev.monochromatic.musicplayer';

/** One row a list draws, with the source file and Kotlin function that draw it. */
export interface RowSource {
  /** What a listener sees the row as, printed when the built profile misses it. */
  readonly row: string;
  /**
   Source file whose top-level functions the Kotlin compiler puts in the file's `Kt` class;
   a folder before it is the package below the app's own,
   where the code the generator writes lives.
   */
  readonly source: string;
  /** Kotlin function that draws the row, before any value-class name suffix R8 writes with a hyphen. */
  readonly functionName: string;
}

/** Rows the song list, the folder list and Search draw, whose drawing functions the built profile must name. */
export const ROW_SOURCES: readonly RowSource[] = [
  { row: 'song row', source: 'generated/SongRow.kt', functionName: 'SongRow', },
  { row: 'folder row', source: 'FolderNameList.kt', functionName: 'folderNameLine', },
  { row: 'Search result row', source: 'SearchPage.kt', functionName: 'searchResultRow', },
];

/**
 Obfuscated `class|method` pairs a built baseline profile text names.

 @param profile - text of a baseline profile after R8 rewrote it
 @returns `class|method` names in the profile

 @example
 ```ts
 namedPairsOfBuiltProfile('HSPLvi3;->d(Lrj3;)V'); // Set(['vi3|d'])
 ```
 */
export function namedPairsOfBuiltProfile(profile: string,): Set<string> {
  /** Named pairs collected from the profile's method lines. */
  const pairs = new Set<string>();
  for (const line of profile.split('\n',)) {
    const match = /^[A-Z]*L([^;]+);->([^(]+)\(/u.exec(line,);
    if (match === null) continue;
    pairs.add(`${match[1]!}|${match[2]!}`,);
  }
  return pairs;
}

/**
 Declared original class and method of each obfuscated pair in R8's mapping.

 @param mapping - text of R8's `mapping.txt`
 @returns map from `class|method` to the original class and method it declares

 @example
 ```ts
 declaredMethodsOfMapping('com.example.Foo -> a:\n    void bar() -> b');
 // Map { 'a|b' => { className: 'com.example.Foo', methodName: 'bar' } }
 ```
 */
export function declaredMethodsOfMapping(mapping: string,): Map<string, { className: string; methodName: string; }> {
  /** Current original class header. */
  let currentOriginal = '';
  /** Current obfuscated class header. */
  let currentObfuscated = '';
  /** Declared original methods by obfuscated pair. */
  const declared = new Map<string, { className: string; methodName: string; }>();
  /** Mapping lines, for the residual signature look-ahead. */
  const lines = mapping.split('\n',);
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index]!;
    if (line === '' || line.startsWith('#',)) continue;
    if (!line.startsWith(' ',)) {
      const classMatch = /^(\S+) -> (\S+):$/u.exec(line,);
      if (classMatch !== null) {
        currentOriginal = classMatch[1]!;
        currentObfuscated = classMatch[2]!;
      }
      continue;
    }
    const trimmed = line.trim();
    const arrow = trimmed.lastIndexOf(' -> ',);
    if (arrow < 0) continue;
    const left = trimmed.slice(0, arrow,).replace(/^\d+:\d+:/u, '',);
    const paren = left.indexOf('(',);
    if (paren < 0) continue;
    const before = left.slice(0, paren,);
    const space = before.indexOf(' ',);
    if (space < 0) continue;
    const token = before.slice(space + 1,);
    const dot = token.lastIndexOf('.',);
    const tokenClass = dot >= 0 ? token.slice(0, dot,) : null;
    const className = tokenClass === null
      ? currentOriginal
      : tokenClass === currentOriginal || tokenClass === currentOriginal.slice(currentOriginal.lastIndexOf('.',) + 1,)
        ? currentOriginal
        : tokenClass;
    const methodName = dot >= 0 ? token.slice(dot + 1,) : token;
    const declaresMethod = tokenClass === null
      || tokenClass === currentOriginal
      || tokenClass === currentOriginal.slice(currentOriginal.lastIndexOf('.',) + 1,)
      || (index + 1 < lines.length && lines[index + 1]!.includes('residualsignature',));
    if (!declaresMethod) continue;
    const pair = `${currentObfuscated}|${trimmed.slice(arrow + 4,)}`;
    if (!declared.has(pair,)) declared.set(pair, { className, methodName, },);
  }
  return declared;
}

/**
 Whether a method R8's mapping declares is the Kotlin function that draws a row.

 Kotlin mangles a function with a value-class parameter by adding a hyphen and a hash, such as
 `searchResultRow-tOXsyB8`, and R8's mapping keeps that suffix, so the function is matched before the hyphen.

 @param declaredName - method name in R8's mapping
 @param functionName - Kotlin function declared in the row source file
 @returns true for the row's own drawing function, false for a helper or lambda beside it
 */
function drawsRow(declaredName: string, functionName: string,): boolean {
  return declaredName === functionName || declaredName.startsWith(`${functionName}-`,);
}

/**
 Class the Kotlin compiler puts a source file's top-level functions in.

 @param source - source file of a row, as {@link RowSource} names it
 @returns full class name

 @example
 ```ts
 classOfSource('generated/SongRow.kt'); // 'dev.monochromatic.musicplayer.generated.SongRowKt'
 ```
 */
function classOfSource(source: string,): string {
  return `${PACKAGE_NAME}.${source.slice(0, -'.kt'.length,).replaceAll('/', '.',)}Kt`;
}

/**
 Row source files whose drawing function for the row the built profile names none of.

 @param profile - text of the built baseline profile after R8 rewrote it
 @param mapping - text of R8's `mapping.txt`
 @returns row source files whose drawing function the built profile does not name

 @example
 ```ts
 missingRowSources(namedPairs, mapping); // ['FolderNameList.kt']
 ```
 */
export function missingRowSources(profile: string, mapping: string,): string[] {
  /** Pairs the built profile names. */
  const named = namedPairsOfBuiltProfile(profile,);
  /** Declared classes and methods from the mapping. */
  const declared = declaredMethodsOfMapping(mapping,);
  return ROW_SOURCES
    .filter(function isMissing(rowSource,) {
      const rowClass = classOfSource(rowSource.source,);
      for (const pair of named) {
        const method = declared.get(pair,);
        if (method?.className === rowClass && drawsRow(method.methodName, rowSource.functionName,)) return false;
      }
      return true;
    },)
    .map(function sourceOf(rowSource,) {
      return rowSource.source;
    },);
}

/**
 One original row method the built profile names for each row source.

 @param profile - text of the built baseline profile after R8 rewrote it
 @param mapping - text of R8's `mapping.txt`
 @returns one line per row source naming the original method and the rewritten pair

 @example
 ```ts
 rowProfileSamples(profile, mapping); // ['generated/SongRow.kt: ... -> vi3|d']
 ```
 */
export function rowProfileSamples(profile: string, mapping: string,): string[] {
  /** Pairs the built profile names. */
  const named = namedPairsOfBuiltProfile(profile,);
  /** Declared classes and methods from the mapping. */
  const declared = declaredMethodsOfMapping(mapping,);
  /** Samples collected, one for each row source found. */
  const samples: string[] = [];
  for (const rowSource of ROW_SOURCES) {
    const rowClass = classOfSource(rowSource.source,);
    for (const pair of named) {
      const method = declared.get(pair,);
      if (method?.className !== rowClass || !drawsRow(method.methodName, rowSource.functionName,)) continue;
      samples.push(`${rowSource.source}: ${method.className}.${method.methodName} -> ${pair}`,);
      break;
    }
  }
  return samples;
}

// Run the check when this file is the program the runtime started.
if (import.meta.url === `file://${process.argv[1]}`) {
  const [profilePath, mappingPath,] = process.argv.slice(2,);
  if (profilePath === undefined || mappingPath === undefined) {
    throw new Error('usage: verify-built-baseline-profile.ts <built-profile> <mapping>',);
  }
  const profile = readFileSync(profilePath, 'utf8',);
  const mapping = readFileSync(mappingPath, 'utf8',);
  const missing = missingRowSources(profile, mapping,);
  if (missing.length > 0) {
    const missingRows = ROW_SOURCES
      .filter(rowSource => missing.includes(rowSource.source,),)
      .map(rowSource => `${rowSource.row} (${rowSource.functionName} in ${rowSource.source})`,);
    throw new Error(
      `The release baseline profile names no function that draws ${missingRows.join(', ',)}; record it again with `
        + '`pants --no-pantsd export-codegen //package/music-player/android-app:profile`. '
        + `The built profile is ${profilePath}.`,
    );
  }
  for (const sample of rowProfileSamples(profile, mapping,)) console.log(`release baseline profile names a row of ${sample}`,);
}
