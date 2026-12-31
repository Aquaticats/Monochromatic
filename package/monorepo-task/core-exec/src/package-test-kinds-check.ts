/**
 The package test kinds check: every package has the tests its kind needs, or an entry that says why; no entry outlives
 its gap; some task runs every test file; every Rust crate has a format check, or an entry that says why; and every crate
 with Rust tests has a push check that runs them, or an entry that says why. An entry that leaves a crate's code for another
 system unlinted must still leave some.

 @module
 */

import { posix, } from 'node:path';

import {
  EXCUSE_LIST,
  type Excuse,
} from './package-test-kinds-excuses.ts';
import {
  excuseListOfTree,
  speedTestEntryListOfTree,
} from './package-test-kinds-lists.ts';
import { hasCode, } from './package-test-kinds-needs.ts';
import {
  exampleTestFile,
  isPartOfAnother,
  MANIFEST_NAMES,
  needsOf,
  testExtensionFor,
  type Finding,
} from './package-test-kinds-judging.ts';
import { runTestFiles, } from './package-test-kinds-reach.ts';
import {
  repositoryOf,
  type PackageFolder,
} from './package-test-kinds-repository.ts';
import {
  RUST_FORMAT_EXCUSE_KIND,
  rustFormatChecksOf,
} from './package-test-kinds-rust-format.ts';
import {
  RUST_TESTS_FOR_RELEASE_EXCUSE_KIND,
  rustTestsForReleaseOf,
} from './package-test-kinds-rust-test-profile.ts';
import {
  RUST_TESTS_NOT_RUN_EXCUSE_KIND,
  rustCratesWithoutRunTestsOf,
} from './package-test-kinds-rust-tests-run.ts';
import { unlintedOtherSystemsOf, } from './package-test-kinds-rust-other-systems.ts';
import {
  SPEED_TEST_ENTRIES,
  type SpeedTestEntry,
} from './package-test-kinds-speed-entries.ts';
import {
  suppliedTo,
  type Supplied,
} from './package-test-kinds-supplied.ts';
import { packageFolderOf, } from './package-test-kinds-test-files.ts';
import type { CheckoutTree, } from './package-test-kinds-tree.ts';

export type { Finding, } from './package-test-kinds-judging.ts';

//region Shapes
/**
 What the check found.
 */
export type CheckResult = {
  /**
   How many packages were judged.
   */
  readonly packages: number;
  /**
   Everything refused.
   */
  readonly findings: readonly Finding[];
};

//endregion Shapes

//region The check

/**
 What an entry that leaves a crate without a format check, or without another system's Clippy, covers: the crate, which
 is all it can name.

 @returns true

 @example
 ```ts
 coversTheCrate(); // true
 ```
 */
function coversTheCrate(): boolean {
  return true;
}

/**
 Runs the check on a tree.

 @param tree - the checkout

 @returns how many packages were judged and everything refused

 @example
 ```ts
 await checkPackageTestKinds({ tree: await checkoutTreeOf({ root }) });
 ```
 */
export async function checkPackageTestKinds({ tree, }: { readonly tree: CheckoutTree; },): Promise<CheckResult> {
  /**
   Everything read from the tree.
   */
  const repository = await repositoryOf({ tree, },);
  /**
   The test files some task runs.
   */
  const run = runTestFiles({ repository, },);
  /**
   The list of excuses.
   */
  const list = await excuseListOfTree(tree,);
  /**
   The list of speed-test entries.
   */
  const speedList = await speedTestEntryListOfTree(tree,);
  /**
   The packages judged: every one but sidecars and fixtures.
   */
  const judged = [...repository.packages,].filter(function needsTests([folder,]: readonly [
    string,
    PackageFolder,
  ],): boolean {
    return !isPartOfAnother({
      repository,
      folder,
    },);
  },);
  /**
   What each judged package's run tests supply.
   */
  const supplied = new Map<string, readonly Supplied[]>(judged
    .map(function supplies([folder, entry,]: readonly [
      string,
      PackageFolder,
    ],): [
      string,
      readonly Supplied[],
    ] {
      return [
        folder,
        suppliedTo({
          repository,
          run,
          entry,
        },),
      ];
    },),);
  /**
   The packages that have a speed test. Sidecars count here although they are not judged: the speed tests of a crate
   often stand in its `.bench` folder, and an entry has to be able to name that folder.
   */
  const hasSpeedTest = new Set<string>([...repository.packages,]
    .filter(function hasSpeed([folder, entry,]: readonly [
      string,
      PackageFolder,
    ],): boolean {
      return (supplied.get(folder,) ?? suppliedTo({
        repository,
        run,
        entry,
      },)).some(function isSpeed(one,): boolean {
        return one.kind === 'speed-test';
      },);
    },)
    .map(function folderOf([folder,]: readonly [
      string,
      PackageFolder,
    ],): string {
      return folder;
    },),);
  /**
   The folders of the judged packages.
   */
  const judgedFolders = new Set<string>(judged.map(function folderOf([folder,]: readonly [
    string,
    PackageFolder,
  ],): string {
    return folder;
  },),);
  /**
   Everything refused, and the excuses that excused something.
   */
  const findings: Finding[] = [
    ...repository.unreadable,
    ...list.problems
      .map(function inList(problem,): string {
        return `${EXCUSE_LIST}: ${problem}`;
      },),
    ...speedList.problems
      .map(function inSpeedList(problem,): string {
        return `${SPEED_TEST_ENTRIES}: ${problem.detail}`;
      },),
  ].map(function unreadable(detail,): Finding {
    return {
      problem: 'unreadable',
      detail,
    };
  },);
  /**
   The excuses that still excuse something.
   */
  const used = new Set<Excuse>();
  /**
   The speed-test entries that still excuse something.
   */
  const usedSpeed = new Set<SpeedTestEntry>();
  /**
   Speed-test entries that name a covering package without a speed test, or a package that is gone.
   */
  const badCovering = new Set<SpeedTestEntry>();
  for (const entry of speedList.entries) {
    if ((entry.kind !== 'covered-by')
      || (!judgedFolders.has(entry.folder,))
      || hasSpeedTest.has(entry.folder,)) continue;
    /**
     Whether the covering package is a package of this repository.
     */
    const exists = repository.packages
      .has(entry.by,);
    if (exists && hasSpeedTest.has(entry.by,)) continue;
    badCovering.add(entry,);
    usedSpeed.add(entry,);
    findings.push({
      problem: 'covering-without-speed-test',
      folder: entry.folder,
      covering: entry.by,
      gone: !exists,
    },);
  }
  /**
   The excuse of one package for one thing.

   @param folder - the package

   @param kind - the kind

   @param covers - whether an entry's command or file pattern covers what is asked about

   @returns whether an entry excuses it

   @example
   ```ts
   excusing({ folder: 'package/a/b', kind: 'own-tests', covers: () => true });
   ```
   */
  function excusing({
    folder,
    kind,
    covers,
  }: {
    readonly folder: string;
    readonly kind: string;
    readonly covers: (name: string,) => boolean;
  },): boolean {
    if (kind === 'speed-test') {
      /**
       The speed-test entries of this package that hold.
       */
      const found = speedList.entries
        .filter(function isFor(entry,): boolean {
          return (entry.folder === folder) && (!badCovering.has(entry,));
        },);
      for (const entry of found) usedSpeed.add(entry,);
      if (found.length > 0) return true;
    }
    /**
     The excuses that cover it.
     */
    const found = list.excuses
      .filter(function isFor(excuse,): boolean {
        return (excuse.folder === folder) && (excuse.kind === kind)
          && covers(excuse.name,);
      },);
    for (const excuse of found) used.add(excuse,);
    return found.length > 0;
  }
  for (const [folder, entry,] of judged) {
    if (hasCode(entry,) && (!MANIFEST_NAMES.some(function holds(name,): boolean {
      return repository.paths
        .has(`${folder}/${name}`,);
    },))) findings.push({
      problem: 'unclear',
      folder,
    },);
    /**
     What its tests supply, as kind and command.
     */
    const has = new Set((supplied.get(folder,) ?? []).map(function keyOf(one,): string {
      return `${one.kind} ${one.command}`;
    },),);
    for (const {
      kind,
      command,
    } of needsOf(entry,)) {
      if (has.has(`${kind} ${command}`,) || excusing({
        folder,
        kind,
        covers: function isCommand(name,): boolean {
          return kind === 'speed-test' ? true : name === command;
        },
      },)) continue;
      findings.push({
        problem: 'missing',
        folder,
        kind,
        command,
        example: exampleTestFile({
          repository,
          supplied,
          kind,
          extension: testExtensionFor({
            entry,
            kind,
            command,
          },),
        },),
      },);
    }
  }
  for (const [folder,] of repository.packages) {
    /**
     The package's test files no task runs and no entry covers.
     */
    const unrun = [...repository.testFiles
      .keys(),].filter(function isUnrun(path,): boolean {
        return (packageFolderOf(path,) === folder) && (!run.has(path,))
          && (!excusing({
            folder,
            kind: 'unrun-test-files',
            covers: function matches(pattern,): boolean {
              return posix.matchesGlob(
                path.slice(folder.length + 1,),
                pattern,
              );
            },
          },));
      },);
    if (unrun.length > 0) findings.push({
      problem: 'unrun',
      folder,
      files: unrun.map(function insidePackage(path,): string {
        return path.slice(folder.length + 1,);
      },),
    },);
  }
  /**
   The crates no task checks the format of.
   */
  const format = rustFormatChecksOf({ repository, },);
  for (const folder of format.unchecked) {
    if (excusing({
      folder,
      kind: RUST_FORMAT_EXCUSE_KIND,
      covers: coversTheCrate,
    },)) continue;
    findings.push({
      problem: 'no-format-check',
      folder,
      example: format.example,
    },);
  }
  /**
   The crates whose Rust tests no push check runs.
   */
  const withoutRun = await rustCratesWithoutRunTestsOf({
    tree,
    repository,
  },);
  for (const folder of withoutRun) {
    if (excusing({
      folder,
      kind: RUST_TESTS_NOT_RUN_EXCUSE_KIND,
      covers: coversTheCrate,
    },)) continue;
    findings.push({
      problem: 'no-run-rust-tests',
      folder,
    },);
  }
  /**
   The tasks and programs that compile Rust tests for release.
   */
  const forRelease = await rustTestsForReleaseOf({
    tree,
    repository,
  },);
  for (const {
    folder,
    place,
  } of forRelease) {
    if (excusing({
      folder,
      kind: RUST_TESTS_FOR_RELEASE_EXCUSE_KIND,
      covers: function isThatPlace(name,): boolean {
        return name === place;
      },
    },)) continue;
    findings.push({
      problem: 'rust-tests-for-release',
      folder,
      place,
    },);
  }
  // These only keep an entry from reading as stale: the Rust lint job is what refuses a crate that fails for a system.
  for (const {
    folder,
    kind,
  } of await unlintedOtherSystemsOf({
    tree,
    excuses: list.excuses,
  },)) excusing({
    folder,
    kind,
    covers: coversTheCrate,
  },);
  return {
    packages: judged.length,
    findings: [
      ...findings,
      ...list.excuses
        .filter(function isUnused(excuse,): boolean {
          return !used.has(excuse,);
        },)
        .map(function stale(excuse,): Finding {
          return {
            problem: 'stale',
            folder: excuse.folder,
            excuse,
          };
        },),
      ...speedList.entries
        .filter(function isUnused(entry,): boolean {
          return !usedSpeed.has(entry,);
        },)
        .map(function staleSpeed(entry,): Finding {
          return {
            problem: 'speed-test-stale',
            folder: entry.folder,
            entryKind: entry.kind,
            covering: entry.by,
            why: entry.reason,
          };
        },),
    ],
  };
}

//endregion The check
