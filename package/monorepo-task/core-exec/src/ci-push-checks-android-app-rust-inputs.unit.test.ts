/**
 Keeps the `hashFiles` patterns of the Android app's Rust build and Clippy caches true: every crate the app's Cargo
 manifest reaches through `path` entries, every file of those crates, and every file their sources name with `#[path]`,
 `include!`, `include_str!` or `include_bytes!` outside them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readdirSync,
  readFileSync,
} from 'node:fs';
import {
  join,
  posix,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  cargoDependenciesOf,
  cargoFolderOf,
  pathMatches,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The workflow that holds the Android job's Rust cache patterns.
 */
const WORKFLOW_PATH = '.github/workflows/push-checks.yml';

/**
 The app native crate's manifest, relative to the repository root.
 */
const APP_MANIFEST = 'package/music-player/android-app/rust/Cargo.toml';

/**
 The files the two cached tasks read besides the crates their manifests name.
 */
const OTHER_REQUIRED_FILES: readonly string[] = [
  '.cargo/config.toml',
  'chromapm.lock.json',
  'clippy.toml',
  'package/music-player/android-app/BUILD',
];

/**
 The files a build leaves behind, which the cache patterns must not cover.
 */
const BUILD_OUTPUTS: readonly string[] = [
  'package/music-player/android-app/app/build/android-app-rust-part-build.native.txt',
  'package/music-player/android-app/app/src/main/jniLibs/arm64-v8a/libmusicplayer_native.so',
  'package/music-player/android-app/rust/target/release/libmusicplayer_native.so',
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
  return line.length - line.trimStart()
    .length;
}

/**
 The `hashFiles` patterns the Android job puts in `ANDROID_APP_RUST_INPUTS`.

 @returns each pattern, as written, including the leading `!` of an exclusion

 @throws {@link Error} When the workflow declares no such block or it is empty

 @example
 ```ts
 rustInputPatternsOf().includes('.cargo/config.toml'); // true
 ```
 */
function rustInputPatternsOf(): readonly string[] {
  /**
   The workflow's lines.
   */
  const lines = readFileSync(
    join(
      REPOSITORY_ROOT,
      WORKFLOW_PATH,
    ),
    'utf8',
  ).split('\n',);
  /**
   Where the key stands.
   */
  const keyAt = lines.findIndex(function isKey(line: string,): boolean {
    return line.trim()
      .startsWith('ANDROID_APP_RUST_INPUTS:',);
  },);
  if (keyAt === (-1)) throw new Error(`${WORKFLOW_PATH} declares no ANDROID_APP_RUST_INPUTS patterns`,);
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
  if (patterns.length === 0) throw new Error(`${WORKFLOW_PATH} declares ANDROID_APP_RUST_INPUTS with no patterns`,);
  return patterns;
}

/**
 Every crate folder reached from the app's manifest through `path` entries, including the app's own crate.

 @returns each repository-relative folder, sorted

 @throws {@link Error} When a path entry names no `package/<category>/<name>` folder

 @example
 ```ts
 crateFoldersOf().includes('package/music-player/android-app/rust'); // true
 ```
 */
function crateFoldersOf(): readonly string[] {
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
        REPOSITORY_ROOT,
        folder,
        'Cargo.toml',
      ),
      'utf8',
    );
    for (const entry of cargoDependenciesOf({ text, },)) {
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

 @returns each file's repository-relative path, sorted

 @example
 ```ts
 filesUnder('package/music-player/paired-text').includes('package/music-player/paired-text/Cargo.toml'); // true
 ```
 */
function filesUnder(folder: string,): readonly string[] {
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
        REPOSITORY_ROOT,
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
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one line of Rust source, a fixed alternation of four literal leads, each ending at a quote; linear over the file.
  const directive = /#\[path\s*=\s*"(?<path>[^"\n]+)"|include(?:_str|_bytes)?!\(\s*"(?<include>[^"\n]+)"/gu;
  /**
   The paths named.
   */
  const named: string[] = [];
  for (const match of code.matchAll(directive,)) {
    /**
     The target the directive names.
     */
    const target = match.groups?.path ?? match.groups?.include ?? '';
    if (target === '') continue;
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
function isCovered({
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

await describe({
  name: '',
  children: [
    describe({
      name: 'the Android app Rust cache patterns',
      children: [
        it({
          name: 'cover every crate the app reaches by path, every file of those crates and every file they name outside them, and the other files the tasks read',
          fn: async () => {
            /**
             The workflow patterns.
             */
            const patterns = rustInputPatternsOf();
            /**
             Each crate folder the app reaches.
             */
            const crateFolders = crateFoldersOf();
            /**
             The crates no pattern covers.
             */
            const uncoveredCrates = crateFolders.filter(function isUncovered(folder: string,): boolean {
              return !isCovered({
                path: `${folder}/Cargo.toml`,
                patterns,
              },);
            },);
            expect(uncoveredCrates,).toStrictEqual([],);
            /**
             Every file of those crates.
             */
            const files = crateFolders.flatMap(function filesOf(folder: string,): readonly string[] {
              return filesUnder(folder,);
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
                    REPOSITORY_ROOT,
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
             The files no pattern covers.
             */
            const uncoveredFiles = [...files, ...outside,].filter(function isUncovered(file: string,): boolean {
              return !isCovered({
                path: file,
                patterns,
              },);
            },);
            expect(uncoveredFiles,).toStrictEqual([],);
            /**
             The other required files no pattern covers.
             */
            const uncoveredOthers = OTHER_REQUIRED_FILES.filter(function isUncovered(path: string,): boolean {
              return !isCovered({
                path,
                patterns,
              },);
            },);
            expect(uncoveredOthers,).toStrictEqual([],);
          },
        },),
        it({
          name: 'leave build outputs out and name both restore keys with hashFiles',
          fn: async () => {
            /**
             The workflow patterns.
             */
            const patterns = rustInputPatternsOf();
            /**
             The build outputs some pattern covers.
             */
            const coveredOutputs = BUILD_OUTPUTS.filter(function isCoveredOutput(path: string,): boolean {
              return isCovered({
                path,
                patterns,
              },);
            },);
            expect(coveredOutputs,).toStrictEqual([],);
            /**
             The workflow text.
             */
            const workflow = readFileSync(
              join(
                REPOSITORY_ROOT,
                WORKFLOW_PATH,
              ),
              'utf8',
            );
            for (const role of [
              'build',
              'clippy',
            ]) {
              expect(workflow,).toContain(`key: music-player-android-rust-v1-${role}-\${{ runner.os }}-\${{ runner.arch }}-\${{ hashFiles(env.ANDROID_APP_RUST_INPUTS) }}`,);
            }
          },
        },),
      ],
    },),
  ],
},);
