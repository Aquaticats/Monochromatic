/**
 Which tasks compile Rust tests for release. A release build is optimised for whoever installs the program: with
 `lto = true` and `codegen-units = 1` it optimises across every library again for each test program. Compiling the tests of
 `package/async-prompt/cli` again after one changed file took 367 processor seconds that way on 2026-12-31 and 17 with
 Cargo's quick profile, which every Rust test is compiled with here.

 Tests that are slow without optimisation get it in their crate's `Cargo.toml`, as `opt-level` under `[profile.test]`: that
 leaves out what makes a release build expensive, and one file says it for every way the tests are started.

 A task that measures speed is asked nothing, because it measures what a user gets. Its name says so. A task with another
 reason, such as tests that start the release build their job makes anyway, has an entry by its name in the list of excuses.

 @module
 */

import { posix, } from 'node:path';

import { testingStartOf, } from './package-test-kinds-cargo-runs.ts';
import type { Repository, } from './package-test-kinds-repository.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';

/**
 The kind an entry of the excuse list names for one task that compiles its tests for release, with the reason.
 */
export const RUST_TESTS_FOR_RELEASE_EXCUSE_KIND = 'rust-tests-for-release';

/**
 The words in a task's or a sidecar's name that say it measures speed.
 */
export const SPEED_WORDS: ReadonlySet<string> = new Set([
  'bench',
  'limits',
  'speed',
  'timing',
],);

/**
 How Cargo and nextest spell a release build.
 */
const RELEASE_OPTION = '--release';

/**
 The word that starts every nextest command.
 */
const NEXTEST = 'nextest';

/**
 The folder of a package that holds the programs its tasks start.
 */
const PROGRAM_FOLDER = '/bin/';

/**
 One place that compiles Rust tests for release.
 */
export type ReleaseTestBuild = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   The task as `BUILD` names it, or the program's path from the package folder.
   */
  readonly place: string;
};

/**
 Whether a name says that what it names measures speed.

 @param name - a task's or a package folder's name

 @returns whether one of its words is a speed word

 @example
 ```ts
 measuresSpeed('test.limits'); // true
 ```
 */
export function measuresSpeed(name: string,): boolean {
  return name.replaceAll(
    ':',
    '.',
  )
    .replaceAll(
      '-',
      '.',
    )
    .replaceAll(
      '_',
      '.',
    )
    .split('.',)
    .some(function isSpeedWord(word,): boolean {
      return SPEED_WORDS.has(word,);
    },);
}

/**
 Whether a program's text starts nextest with the option for a release build, both on one line.

 @param text - the program's text

 @returns whether it does

 @example
 ```ts
 startsTestsForRelease("spawn('cargo', ['nextest', 'run', '--release'])"); // true
 ```
 */
function startsTestsForRelease(text: string,): boolean {
  return text.split('\n',)
    .some(function startsThem(line,): boolean {
      /**
       Where the line names nextest.
       */
      const at = line.indexOf(NEXTEST,);
      return (at !== (-1)) && line.includes(
        RELEASE_OPTION,
        at,
      );
    },);
}

/**
 Every task and program that compiles Rust tests for release and does not measure speed.

 @param tree - the checkout

 @param repository - the loaded repository

 @returns each place, by package folder

 @example
 ```ts
 await rustTestsForReleaseOf({ tree, repository }); // [{ folder: 'package/a/b', place: 'test.unit' }]
 ```
 */
export async function rustTestsForReleaseOf({
  tree,
  repository,
}: {
  readonly tree: CheckoutTree;
  readonly repository: Repository;
},): Promise<readonly ReleaseTestBuild[]> {
  /**
   The programs packages start.
   */
  const programs = await textsOf({
    tree,
    paths: tree.paths
      .filter(function isProgram(path,): boolean {
        return path.startsWith('package/',) && path.includes(PROGRAM_FOLDER,)
          && path.endsWith('.ts',)
          && (!path.includes('.test.',));
      },),
  },);
  return [
    ...repository.targets
      .filter(function compilesForRelease(target,): boolean {
        if (measuresSpeed(target.name,) || measuresSpeed(posix.basename(target.folder,),)) return false;
        return target.groups
          .some(function testsForRelease(
            group,
            index,
          ): boolean {
            /**
             Where the words after the testing command begin.
             */
            const start = testingStartOf({
              group,
              before: target.groups[index - 1] ?? [],
            },);
            return (start !== (-1)) && group.includes(
              RELEASE_OPTION,
              start,
            );
          },);
      },)
      .map(function placeOf(target,): ReleaseTestBuild {
        return {
          folder: target.folder,
          place: target.name,
        };
      },),
    ...[...programs,].filter(function isForRelease([path, text,]: readonly [
      string,
      string,
    ],): boolean {
      return (!measuresSpeed(posix.basename(
        path,
        '.ts',
      ),)) && startsTestsForRelease(text,);
    },)
      .map(function placeOfProgram([path,]: readonly [
        string,
        string,
      ],): ReleaseTestBuild {
        /**
         The package folder: `package`, the category and the name.
         */
        const at = path.indexOf(PROGRAM_FOLDER,);
        return {
          folder: path.slice(
            0,
            at,
          ),
          place: path.slice(at + 1,),
        };
      },),
  ].toSorted(function byFolder(
    left,
    right,
  ): number {
    return left.folder < right.folder ? -1 : left.folder > right.folder ? 1 : 0;
  },);
}
