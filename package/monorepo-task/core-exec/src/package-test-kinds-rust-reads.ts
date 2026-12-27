/**
 The files and folders of other packages that one Rust test names in a string, a `join` chain, `concat!`, `include_str!`
 or `#[path]`.

 A path held in a variable, returned by a function, built by `format!` with a value, or opened through a child process
 stays unseen.

 @module
 */

import { posix, } from 'node:path';

import type { RustFacts, } from './package-test-kinds-rust.ts';
import { rustReadPathLiteralsOf, } from './package-test-kinds-rust-paths.ts';

//region Shapes

/**
 One path of another package a Rust test names.
 */
export type RustReadCandidate = {
  /**
   The repository-relative path.
   */
  readonly path: string;
  /**
   Whether the path names a folder rather than a tracked file.
   */
  readonly isFolder: boolean;
};

/**
 What one candidate extraction reads.
 */
type CandidateSources = {
  /**
   The test file's path.
   */
  readonly testFile: string;
  /**
   The test's package folder.
   */
  readonly folder: string;
  /**
   The crate's folder, where relative paths from `CARGO_MANIFEST_DIR` start.
   */
  readonly crateFolder: string;
  /**
   Every tracked file.
   */
  readonly tracked: ReadonlySet<string>;
  /**
   Every tracked folder.
   */
  readonly directories: ReadonlySet<string>;
};

//endregion Shapes

//region Resolving one path

/**
 Whether a text holds only `.` and `/`, so it names a parent folder rather than a file or a named folder.

 @param text - the path text

 @returns whether it is only parent segments

 @example
 ```ts
 isOnlyParentSegments('../'); // true
 ```
 */
function isOnlyParentSegments(text: string,): boolean {
  for (const character of text) {
    if ((character !== '.') && (character !== '/')) return false;
  }
  return true;
}

/**
 Whether a resolved path names another package or a folder in one: a tracked file, or a folder at or below a package
 folder.

 @param path - a repository-relative path

 @param tracked - every tracked file

 @param directories - every tracked folder

 @returns `file`, `folder`, or nothing

 @example
 ```ts
 kindOfPath({ path: 'package/c/d/src/x.ts', tracked, directories }); // 'file'
 ```
 */
function kindOfPath({
  path,
  tracked,
  directories,
}: {
  readonly path: string;
  readonly tracked: ReadonlySet<string>;
  readonly directories: ReadonlySet<string>;
},): 'file' | 'folder' | '' {
  if (tracked.has(path,)) return 'file';
  if (directories.has(path,) && (path.split('/').length >= 3)) return 'folder';
  return '';
}

/**
 Adds one candidate resolved against a base folder.

 @param options - the raw path, its base, the tree sets and the found candidates

 @example
 ```ts
 addResolved({ raw: '../../c/d/x.ts', base: 'package/a/b', tracked, directories, found });
 ```
 */
function addResolved({
  raw,
  base,
  tracked,
  directories,
  found,
}: {
  readonly raw: string;
  readonly base: string;
  readonly tracked: ReadonlySet<string>;
  readonly directories: ReadonlySet<string>;
  readonly found: Map<string, RustReadCandidate>;
},): void {
  /**
   The normalized path.
   */
  const normalized = posix.normalize(posix.join(
    base,
    raw,
  ),);
  /**
   The normalized path without a trailing slash.
   */
  const path = normalized.endsWith('/')
    ? normalized.slice(
      0,
      -1,
    )
    : normalized;
  if (!path.startsWith('package/',)) return;
  /**
   The kind of path it names.
   */
  const kind = kindOfPath({
    path,
    tracked,
    directories,
  },);
  if (kind === '') return;
  found.set(
    path,
    {
      path,
      isFolder: kind === 'folder',
    },
  );
}

/**
 Adds one path written from the repository root.

 @param options - the raw path, the tree sets and the found candidates

 @example
 ```ts
 addFromRoot({ raw: 'package/c/d/src/x.ts', tracked, directories, found });
 ```
 */
function addFromRoot({
  raw,
  tracked,
  directories,
  found,
}: {
  readonly raw: string;
  readonly tracked: ReadonlySet<string>;
  readonly directories: ReadonlySet<string>;
  readonly found: Map<string, RustReadCandidate>;
},): void {
  /**
   The raw path without a trailing slash.
   */
  const trimmed = raw.endsWith('/')
    ? raw.slice(
      0,
      -1,
    )
    : raw;
  if (!trimmed.startsWith('package/',)) return;
  /**
   The kind of path it names.
   */
  const kind = kindOfPath({
    path: trimmed,
    tracked,
    directories,
  },);
  if (kind === '') return;
  found.set(
    trimmed,
    {
      path: trimmed,
      isFolder: kind === 'folder',
    },
  );
}

//endregion Resolving one path

//region What one test names

/**
 Every path of another package that one Rust test's facts name, including its relative compile-time paths and assembled
 paths.

 @param sources - the test and the tree

 @param facts - the test's Rust facts

 @returns each candidate, once

 @example
 ```ts
 rustReadCandidatesOf({ testFile, folder, crateFolder, tracked, directories, facts });
 ```
 */
export function rustReadCandidatesOf({
  testFile,
  folder,
  crateFolder,
  tracked,
  directories,
  facts,
}: CandidateSources & { readonly facts: RustFacts; },): readonly RustReadCandidate[] {
  /**
   The candidates found so far, by their path.
   */
  const found = new Map<string, RustReadCandidate>();
  /**
   The compile-time paths, which count from the source file.
   */
  const compileTime = new Set(facts.compileTimePaths,);
  for (const value of facts.strings) {
    if (compileTime.has(value,)) continue;
    if (value.startsWith('package/',)) {
      addFromRoot({
        raw: value,
        tracked,
        directories,
        found,
      },);
      continue;
    }
    if ((!value.startsWith('./',)) && (!value.startsWith('../',))) continue;
    if (isOnlyParentSegments(value,)) continue;
    addResolved({
      raw: value,
      base: crateFolder,
      tracked,
      directories,
      found,
    },);
  }
  for (const value of facts.joinedPaths) {
    if (value.startsWith('package/',)) {
      addFromRoot({
        raw: value,
        tracked,
        directories,
        found,
      },);
      continue;
    }
    if ((!value.startsWith('./',)) && (!value.startsWith('../',))) continue;
    if (isOnlyParentSegments(value,)) continue;
    addResolved({
      raw: value,
      base: crateFolder,
      tracked,
      directories,
      found,
    },);
  }
  for (const value of facts.compileTimePaths) {
    if (value.startsWith('package/',)) {
      addFromRoot({
        raw: value,
        tracked,
        directories,
        found,
      },);
      continue;
    }
    if (value.startsWith('/',)) continue;
    addResolved({
      raw: value,
      base: posix.dirname(testFile,),
      tracked,
      directories,
      found,
    },);
  }
  return [...found.values(),];
}

/**
 The foreign paths a test-level-excused Rust test passes inside a file-reading call or macro, resolved the way its facts
 are.

 @param options - the test, its facts and the source

 @returns each such path

 @example
 ```ts
 rustReadCandidatePathsOf({ testFile, crateFolder, tracked, directories, compileTimePaths: [], sourceText });
 ```
 */
export function rustReadCandidatePathsOf({
  testFile,
  crateFolder,
  tracked,
  directories,
  compileTimePaths,
  sourceText,
}: {
  readonly testFile: string;
  readonly crateFolder: string;
  readonly tracked: ReadonlySet<string>;
  readonly directories: ReadonlySet<string>;
  readonly compileTimePaths: readonly string[];
  readonly sourceText: string;
},): ReadonlySet<string> {
  /**
   The candidates found so far.
   */
  const found = new Map<string, RustReadCandidate>();
  /**
   The compile-time paths, which count from the source file.
   */
  const compileTime = new Set(compileTimePaths,);
  for (const value of rustReadPathLiteralsOf({ sourceText, },)) {
    if (value.startsWith('package/',)) {
      addFromRoot({
        raw: value,
        tracked,
        directories,
        found,
      },);
      continue;
    }
    if (compileTime.has(value,)) {
      addResolved({
        raw: value,
        base: posix.dirname(testFile,),
        tracked,
        directories,
        found,
      },);
      continue;
    }
    if ((!value.startsWith('./',)) && (!value.startsWith('../',))) continue;
    if (isOnlyParentSegments(value,)) continue;
    addResolved({
      raw: value,
      base: crateFolder,
      tracked,
      directories,
      found,
    },);
  }
  return new Set([...found.keys(),],);
}

//endregion What one test names
