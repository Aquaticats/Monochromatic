#!/usr/bin/env node

/**
 The quick check that asks every Cargo lock file depending on a crate whose `Cargo.toml` or `Cargo.lock` changed,
 directly or through other crates, whether its manifest still matches it.

 Usage:

 ```sh
 SINCE=<base commit> node package/monorepo-task/core-exec/src/quick-checks-cargo-locks-current.ts
 ```

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import { cargoDependenciesOf, } from './ci-push-checks-manifests.ts';
import { isRustCrateFolder, } from './ci-push-checks-rust-crates.ts';
import { runProgram, } from './github-actions-step-support.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';

//region Constants

/**
 The crate manifest name whose change reaches its own and its dependents' lock files.
 */
const MANIFEST_FILE_NAME = 'Cargo.toml';

/**
 The crate lock file name whose currentness is asked.
 */
const LOCK_FILE_NAME = 'Cargo.lock';

/**
 How many cargo answered calls run at once: 137 locks took less than 20 seconds at six on this computer.
 */
const LOCKS_AT_ONCE = 6;

/**
 Cargo's phrase in a refusal to update a lock file because `--locked` was passed.
 */
const STALE_LOCK_PHRASE = 'cannot update the lock file';

/**
 Cargo's phrase on a refusal of `--locked`, beside the stale lock phrase.
 */
const LOCKED_REFUSAL_PHRASE = '--locked was passed';

/**
 Cargo's phrases naming a crate missing from the offline cache, copied from the captures in
 `package/linter/monochromatic-lint/doc/cargo-offline-failure-answers-2026-11-28/`.
 */
const COLD_CACHE_PHRASES: readonly string[] = [
  'no matching package named',
  'failed to download',
  'failed to select a version for the requirement',
  'offline mode (--offline)',
  'failed to lookup reference',
];

/**
 The sentence that names the one command bringing every stale lock file up to date.

 Without the network cargo-shadow cannot read how long ago a new version was published and puts the old lock file
 back, so the command here leaves `--offline` out.
 */
const REMEDY_SENTENCE = 'To bring them up to date, run `cargo metadata` without `--locked` and without `--offline` in each folder named above.';

//endregion Constants

//region Selecting the lock files to ask

/**
 The output lines of one Git command run in the checkout's root.

 @param root - the checkout root

 @param args - the arguments after `git`

 @returns each non-empty output line
 */
async function gitLinesOf({
  root,
  args,
}: {
  readonly root: string;
  readonly args: readonly string[];
},): Promise<readonly string[]> {
  /**
   What Git answered.
   */
  const result = await runProgram({
    file: 'git',
    args,
    cwd: root,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (result.status !== 0) throw new Error(`git ${args.join(' ',)} failed: ${result.stderr}`,);
  return result.stdout
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line !== '';
    },);
}

/**
 The folder each manifest belongs to, mapped to its declared path dependency folders and each dependency folder's
 dependents, plus the folders that hold a lock file.

 @param root - checkout root

 @param tracked - each tracked Cargo file

 @returns the manifest folders, the reverse dependency map and the lock folders
 */
async function cargoLockGraphOf({
  root,
  tracked,
}: {
  readonly root: string;
  readonly tracked: readonly string[];
},): Promise<{
  readonly manifests: ReadonlySet<string>;
  readonly dependents: ReadonlyMap<string, ReadonlySet<string>>;
  readonly locks: ReadonlySet<string>;
}> {
  /**
   The folder of each active crate manifest.
   */
  const manifests = new Set(tracked
    .filter(function isManifest(path: string,): boolean {
      return posix.basename(path,) === MANIFEST_FILE_NAME;
    },)
    .map(function folderOf(path: string,): string {
      return posix.dirname(path,);
    },)
    .filter(function isCrate(folder: string,): boolean {
      return isRustCrateFolder(folder,);
    },),);
  /**
   The folder of each active crate lock file.
   */
  const locks = new Set(tracked
    .filter(function isLock(path: string,): boolean {
      return posix.basename(path,) === LOCK_FILE_NAME;
    },)
    .map(function folderOf(path: string,): string {
      return posix.dirname(path,);
    },)
    .filter(function isCrate(folder: string,): boolean {
      return isRustCrateFolder(folder,);
    },),);
  /**
   The folders that depend on each folder.
   */
  const dependents = new Map<string, Set<string>>();
  await Promise.all([...manifests,].map(async function readManifest(folder: string,): Promise<void> {
    /**
     The crate's manifest text.
     */
    const text = await readFile(
      join(
        root,
        folder,
        MANIFEST_FILE_NAME,
      ),
      'utf8',
    );
    for (const entry of cargoDependenciesOf({ text, },)) {
      /**
       The dependency folder the entry resolves to.
       */
      const dependency = posix.normalize(posix.join(
        folder,
        entry,
      ),);
      if ((dependency === folder) || (!manifests.has(dependency,))) continue;
      /**
       The dependents already listed for that dependency.
       */
      const listed = dependents.get(dependency,);
      if (listed === undefined) {
        dependents.set(
          dependency,
          new Set([folder,]),
        );
      }
      else listed.add(folder,);
    }
  },),);
  return {
    manifests,
    dependents,
    locks,
  };
}

/**
 The lock folders whose lock file depends on a changed crate, directly or through other crates, ordered.

 @param changedPaths - the paths the range changed

 @param manifests - the folders holding a manifest

 @param dependents - the reverse dependency map

 @param locks - the folders holding a lock file

 @returns the ordered lock folders to ask
 */
function lockFoldersToAsk({
  changedPaths,
  manifests,
  dependents,
  locks,
}: {
  readonly changedPaths: readonly string[];
  readonly manifests: ReadonlySet<string>;
  readonly dependents: ReadonlyMap<string, ReadonlySet<string>>;
  readonly locks: ReadonlySet<string>;
},): readonly string[] {
  /**
   The changed crate folders.
   */
  const seeds = new Set<string>();
  for (const path of changedPaths) {
    if ((posix.basename(path,) !== MANIFEST_FILE_NAME) && (posix.basename(path,) !== LOCK_FILE_NAME)) continue;
    /**
     The folder holding this changed file.
     */
    const folder = posix.dirname(path,);
    if (manifests.has(folder,)) seeds.add(folder,);
  }
  /**
   The changed crates and every crate depending on them.
   */
  const reached = new Set<string>();
  /**
   The crate folders whose dependents are still to be followed.
   */
  const pending = [...seeds,];
  while (pending.length > 0) {
    /**
     The crate folder at the top of the stack.
     */
    const folder = pending.pop();
    if ((folder === undefined) || reached.has(folder,)) continue;
    reached.add(folder,);
    for (const dependent of dependents.get(folder,) ?? []) pending.push(dependent,);
  }
  return [...reached,]
    .filter(function hasLock(folder: string,): boolean {
      return locks.has(folder,);
    },)
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

//endregion Selecting the lock files to ask

//region Asking cargo

/**
 What one lock file's answer was.
 */
type LockAnswer = {
  readonly lockPath: string;
  readonly kind: 'current' | 'stale' | 'cold' | 'other';
  readonly detail: string;
};

/**
 The first non-empty line of a program's standard error.

 @param text - standard error text

 @returns the trimmed first non-empty line, or a sentence saying none came
 */
function firstNonEmptyLineOf(text: string,): string {
  return text
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function hasText(line: string,): boolean {
      return line !== '';
    },)
    ?? 'cargo printed no message';
}

/**
 Ask cargo whether one crate's lock file is current under `--locked` and `--offline`.

 @param folder - crate folder

 @param root - checkout root

 @returns the answer and, for a failure, the words explaining it
 */
async function askCargo({
  folder,
  root,
}: {
  readonly folder: string;
  readonly root: string;
},): Promise<LockAnswer> {
  /**
   The lock file path shown to the reader.
   */
  const lockPath = `${folder}/${LOCK_FILE_NAME}`;
  /**
   What cargo answered.
   */
  const result = await runProgram({
    file: 'cargo',
    args: [
      'metadata',
      '--manifest-path',
      `${folder}/${MANIFEST_FILE_NAME}`,
      '--locked',
      '--offline',
      '--format-version',
      '1',
    ],
    cwd: root,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (result.startErrorCode !== undefined) {
    return {
      lockPath,
      kind: 'other',
      detail: `could not start cargo (${result.startErrorCode})`,
    };
  }
  if (result.status === 0) return {
    lockPath,
    kind: 'current',
    detail: '',
  };
  /**
   What cargo wrote to standard error.
   */
  const { stderr, } = result;
  if (
    stderr.includes(STALE_LOCK_PHRASE,)
      && stderr.includes(LOCKED_REFUSAL_PHRASE,)
  ) {
    return {
      lockPath,
      kind: 'stale',
      detail: firstNonEmptyLineOf(stderr,),
    };
  }
  if (COLD_CACHE_PHRASES.some(function namesColdCache(phrase: string,): boolean {
    return stderr.includes(phrase,);
  },)) {
    return {
      lockPath,
      kind: 'cold',
      detail: firstNonEmptyLineOf(stderr,),
    };
  }
  return {
    lockPath,
    kind: 'other',
    detail: firstNonEmptyLineOf(stderr,),
  };
}

//endregion Asking cargo

//region The command line entry

/**
 Run the check in the checkout this process works in and print what it found.

 @example
 ```ts
 await main();
 ```
 */
async function main(): Promise<void> {
  /**
   The base commit the quick-checks command gave the check.
   */
  const { SINCE: base, } = process.env;
  if ((base === undefined) || (base === '')) {
    throw new Error('SINCE must name the base commit to compare with',);
  }
  /**
   The repository root the command runs in.
   */
  const root = process.cwd();
  /**
   Every tracked Cargo manifest and lock file.
   */
  const tracked = await gitLinesOf({
    root,
    args: [
      'ls-files',
      '--',
      `*${MANIFEST_FILE_NAME}`,
      `*${LOCK_FILE_NAME}`,
    ],
  },);
  /**
   Every path the range changed.
   */
  const changedPaths = await gitLinesOf({
    root,
    args: [
      'diff',
      '--name-only',
      base,
      'HEAD',
    ],
  },);
  /**
   The crates, their dependencies and their lock files.
   */
  const graph = await cargoLockGraphOf({
    root,
    tracked,
  },);
  /**
   The lock folders whose lock files depend on a changed crate.
   */
  const folders = lockFoldersToAsk({
    changedPaths,
    manifests: graph.manifests,
    dependents: graph.dependents,
    locks: graph.locks,
  },);
  if (folders.length === 0) return;
  /**
   What cargo answered for each asked lock folder.
   */
  const answers = await runInBoundedPool({
    items: folders,
    atOnce: LOCKS_AT_ONCE,
    run: async function answerOf(folder: string,): Promise<LockAnswer> {
      return await askCargo({
        folder,
        root,
      },);
    },
  },);
  /**
   The lock files that are stale.
   */
  const stale = answers.filter(function isStale(answer: LockAnswer,): boolean {
    return answer.kind === 'stale';
  },);
  for (const answer of answers) {
    if (answer.kind === 'current') continue;
    process.exitCode = 1;
    if (answer.kind === 'stale') {
      console.log(`${answer.lockPath} is stale`,);
      continue;
    }
    if (answer.kind === 'cold') {
      console.log(`${answer.lockPath} could not be checked: a crate is missing from the offline cache: ${answer.detail}`,);
      continue;
    }
    console.log(`${answer.lockPath} could not be checked: ${answer.detail}`,);
  }
  if (stale.length > 0) console.log(REMEDY_SENTENCE,);
}

//endregion The command line entry

if (import.meta.main) {
  try {
    await main();
  }
  catch (error) {
    console.error(`quick check cargo locks: ${String(error,)}`,);
    process.exitCode = 1;
  }
}
