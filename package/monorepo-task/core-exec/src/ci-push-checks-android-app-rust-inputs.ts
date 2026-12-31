/**
 Keeps the `hashFiles` patterns of the Android app's Rust build and Clippy caches true: every crate the app's Cargo
 manifest reaches through `path` entries, every file of those crates, and every file their sources name with `#[path]`,
 `include!`, `include_str!` or `include_bytes!` outside them.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- the Android check reads the app's small Rust inputs synchronously before any task starts. */

import {
  readdirSync,
  readFileSync,
} from 'node:fs';
import {
  join,
  posix,
} from 'node:path';

import {
  cargoDependenciesOf,
  cargoFolderOf,
} from './ci-push-checks-manifests.ts';
import { pathMatches, } from './ci-push-checks-paths.ts';

/**
 The workflow that holds the Android job's Rust cache patterns.
 */
export const ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH = '.github/workflows/push-checks.yml';

/**
 The key in that workflow holding the patterns.
 */
const PATTERNS_KEY = 'ANDROID_APP_RUST_INPUTS';

/**
 The app native crate's manifest, relative to the repository root.
 */
const APP_MANIFEST = 'package/music-player/android-app/rust/Cargo.toml';

/**
 The files the two cached tasks read besides the crates their manifests name.
 */
const OTHER_REQUIRED_FILES: readonly string[] = [
  '.cargo/config.toml',
  'clippy.toml',
  'package/music-player/android-app/BUILD',
];

/**
 How many spaces start a line.

 @param line - one line of the workflow

 @returns the leading spaces' count

 @example
 ```ts
 indentOf('  a'); // 2
 ```
 */
function indentOf(line: string,): number {
  return line.length
    - line.trimStart()
      .length;
}

/**
 The `hashFiles` patterns the Android job puts in `ANDROID_APP_RUST_INPUTS`.

 @param repositoryRoot - the repository to read the workflow from

 @returns each pattern, as written, including the leading `!` of an exclusion

 @throws {@link Error} When the workflow declares no such block or it is empty

 @example
 ```ts
 rustInputPatternsOf({ repositoryRoot: '/repo' }).includes('.cargo/config.toml'); // true
 ```
 */
export function rustInputPatternsOf({
  repositoryRoot,
}: {
  readonly repositoryRoot: string;
},): readonly string[] {
  /**
   The workflow's text.
   */
  const workflow = readFileSync(
    join(
      repositoryRoot,
      ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH,
    ),
    'utf8',
  );
  /**
   The workflow's lines.
   */
  const lines = workflow.split('\n',);
  /**
   Where the key stands.
   */
  const keyAt = lines.findIndex(function isKey(line: string,): boolean {
    return line.trim()
      .startsWith(`${PATTERNS_KEY}:`,);
  },);
  if (keyAt === (-1)) throw new Error(`${ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH} declares no ${PATTERNS_KEY} patterns`,);
  /**
   The key's indentation, which the block's lines exceed.
   */
  const keyIndent = indentOf(lines[keyAt] ?? '',);
  /**
   The patterns read.
   */
  const patterns: string[] = [];
  for (const line of lines.slice(keyAt + 1,)) {
    if (line.trim() === '') continue;
    if (indentOf(line,) <= keyIndent) break;
    patterns.push(line.trim(),);
  }
  if (patterns.length === 0) throw new Error(`${ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH} declares ${PATTERNS_KEY} with no patterns`,);
  return patterns;
}

/**
 Every crate folder reached from the app's manifest through `path` entries, including the app's own crate.

 @param repositoryRoot - the repository to read the manifests from

 @returns each repository-relative folder, sorted

 @throws {@link Error} When a path entry names neither a `package/<category>/<name>` folder nor one inside the crate's own

 @example
 ```ts
 crateFoldersOf({ repositoryRoot: '/repo' }).includes('package/music-player/android-app/rust'); // true
 ```
 */
function crateFoldersOf({
  repositoryRoot,
}: {
  readonly repositoryRoot: string;
},): readonly string[] {
  /**
   The folders reached so far.
   */
  const reached = new Set<string>();
  /**
   The folders still to read.
   */
  const pending: string[] = [posix.dirname(APP_MANIFEST,),];
  while (pending.length > 0) {
    /**
     The next crate folder.
     */
    const folder = pending.pop();
    if ((folder === undefined) || reached.has(folder,)) continue;
    reached.add(folder,);
    /**
     The crate's manifest text.
     */
    const text = readFileSync(
      join(
        repositoryRoot,
        folder,
        'Cargo.toml',
      ),
      'utf8',
    );
    for (const entry of cargoDependenciesOf({ text, },)) {
      /**
       Where the entry points when it stays inside this crate's own folder, as a vendored crate does.
       */
      const inside = posix.join(
        folder,
        entry,
      );
      if (inside.startsWith(`${folder}/`,)) {
        pending.push(inside,);
        continue;
      }
      /**
       The folder the entry names.
       */
      const dependency = cargoFolderOf({
        from: folder,
        entry,
      },);
      if (dependency === '') {
        throw new Error(`${folder}/Cargo.toml names the path dependency ${entry}, which is no package/<category>/<name> crate folder`,);
      }
      pending.push(dependency,);
    }
  }
  return [...reached,].toSorted();
}

/**
 Every file below one crate folder, skipping Cargo's `target` folder.

 @param folder - the crate's repository-relative folder

 @param repositoryRoot - the repository to walk

 @returns each file's repository-relative path, sorted

 @example
 ```ts
 filesUnder({ folder: 'package/music-player/paired-text', repositoryRoot: '/repo' }).includes('package/music-player/paired-text/Cargo.toml'); // true
 ```
 */
function filesUnder({
  folder,
  repositoryRoot,
}: {
  readonly folder: string;
  readonly repositoryRoot: string;
},): readonly string[] {
  /**
   The files found so far.
   */
  const files: string[] = [];
  /**
   The folders still to walk.
   */
  const pending: string[] = [folder,];
  while (pending.length > 0) {
    /**
     The next folder.
     */
    const current = pending.pop();
    if (current === undefined) break;
    for (const entry of readdirSync(
      join(
        repositoryRoot,
        current,
      ),
      { withFileTypes: true, },
    )) {
      if (entry.name === 'target') continue;
      /**
       The entry's repository-relative path.
       */
      const path = `${current}/${entry.name}`;
      if (entry.isDirectory()) pending.push(path,);
      else if (entry.isFile()) files.push(path,);
    }
  }
  return files.toSorted();
}

/**
 The paths one Rust source names with `#[path = "..."]`, `include!`, `include_str!` or `include_bytes!`.

 @param text - the source file's text

 @param from - the source file's repository-relative path

 @returns each resolved repository-relative path

 @example
 ```ts
 namedFilesOf({ text: '#[path = "../outside.rs"]', from: 'package/a/b/src/lib.rs' }); // ['package/a/b/outside.rs']
 ```
 */
function namedFilesOf({
  text,
  from,
}: {
  readonly text: string;
  readonly from: string;
},): readonly string[] {
  /**
   The source without comment lines, so an example in a doc comment names no file.
   */
  const code = text.split('\n',)
    .filter(function notComment(line: string,): boolean {
      return !line.trimStart()
        .startsWith('//',);
    },)
    .join('\n',);
  /* oxlint-disable no-restricted-syntax/no-regex -- why regex: one line of Rust source, a fixed alternation of four literal leads, each ending at a quote; linear over the file. */
  /**
   The directive pattern.
   */
  const directive = /#\[path\s*=\s*"(?<path>[^"\n]+)"|include(?:_str|_bytes)?!\(\s*"(?<include>[^"\n]+)"/gu;
  /* oxlint-enable no-restricted-syntax/no-regex */
  /**
   The paths named.
   */
  const named: string[] = [];
  for (const match of code.matchAll(directive,)) {
    /**
     The named groups of the match.
     */
    const { groups, } = match;
    if (groups === undefined) continue;
    /**
     The target the directive names.
     */
    const target = groups.path
      ?? groups.include
      ?? '';
    if (target === '') continue;
    /**
     The target joined to the source file's folder.
     */
    const joined = posix.join(
      posix.dirname(from,),
      target,
    );
    named.push(posix.normalize(joined,),);
  }
  return named;
}

/**
 Whether the workflow patterns cover one path: one positive pattern matches and no excluded pattern does.

 @param path - the repository-relative path

 @param patterns - the workflow's patterns

 @returns whether `hashFiles` hashes that path

 @example
 ```ts
 isCovered({ path: 'clippy.toml', patterns: ['clippy.toml',], }); // true
 ```
 */
export function isCovered({
  path,
  patterns,
}: {
  readonly path: string;
  readonly patterns: readonly string[];
},): boolean {
  /**
   Whether a positive pattern matched.
   */
  let included = false;
  for (const pattern of patterns) {
    if (pattern.startsWith('!',)) {
      if (pathMatches({
        path,
        pattern: pattern.slice(1,),
      },)) return false;
    }
    else if (pathMatches({
      path,
      pattern,
    },)) included = true;
  }
  return included;
}

/**
 What the Android job's Rust cache patterns leave uncovered, and the paths to add to them.

 @param repositoryRoot - the repository to read the workflow and crates from

 @returns the patterns read, each uncovered crate, file and other required file, and the missing paths

 @example
 ```ts
 uncoveredRustInputsOf({ repositoryRoot: '/repo' }).missingPaths;
 ```
 */
export function uncoveredRustInputsOf({
  repositoryRoot,
}: {
  readonly repositoryRoot: string;
},): {
  readonly patterns: readonly string[];
  readonly uncoveredCrates: readonly string[];
  readonly uncoveredFiles: readonly string[];
  readonly uncoveredOtherFiles: readonly string[];
  readonly missingPaths: readonly string[];
} {
  /**
   The workflow patterns.
   */
  const patterns = rustInputPatternsOf({ repositoryRoot, },);
  /**
   Each crate folder the app reaches.
   */
  const crateFolders = crateFoldersOf({ repositoryRoot, },);
  /**
   The crates no pattern covers.
   */
  const uncoveredCrates = crateFolders.filter(function isUncovered(folder: string,): boolean {
    return !isCovered({
      path: `${folder}/Cargo.toml`,
      patterns,
    },);
  },);
  /**
   Every file of those crates.
   */
  const files = crateFolders.flatMap(function filesOf(folder: string,): readonly string[] {
    return filesUnder({
      folder,
      repositoryRoot,
    },);
  },);
  /**
   The files the crate sources name outside the crate folders.
   */
  const outside = new Set<string>();
  for (const file of files) {
    if (!file.endsWith('.rs',)) continue;
    for (const target of namedFilesOf({
      text: readFileSync(
        join(
          repositoryRoot,
          file,
        ),
        'utf8',
      ),
      from: file,
    },)) {
      if (!crateFolders.some(function holds(folder: string,): boolean {
        return target.startsWith(`${folder}/`,);
      },)) outside.add(target,);
    }
  }
  /**
   Every file and named outside file.
   */
  const candidates = [
    ...files,
    ...outside,
  ];
  /**
   The files no pattern covers.
   */
  const uncoveredFiles = candidates.filter(function isUncovered(file: string,): boolean {
    return !isCovered({
      path: file,
      patterns,
    },);
  },);
  /**
   The other required files no pattern covers.
   */
  const uncoveredOtherFiles = OTHER_REQUIRED_FILES.filter(function isUncovered(path: string,): boolean {
    return !isCovered({
      path,
      patterns,
    },);
  },);
  /**
   The paths to add: an uncovered crate once, not each of its files.
   */
  const missingPaths = [
    ...uncoveredCrates,
    ...uncoveredFiles.filter(function isInCoveredCrate(file: string,): boolean {
      return !uncoveredCrates.some(function isInside(folder: string,): boolean {
        return file.startsWith(`${folder}/`,);
      },);
    },),
    ...uncoveredOtherFiles,
  ].toSorted();
  return {
    patterns,
    uncoveredCrates,
    uncoveredFiles,
    uncoveredOtherFiles,
    missingPaths,
  };
}
