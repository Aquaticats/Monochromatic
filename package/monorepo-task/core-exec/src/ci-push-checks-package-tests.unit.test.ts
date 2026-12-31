/**
 Cases for which packages the package tests check tests: from the repository's own `BUILD` files and manifests, what a
 changed file selects, what stays red, and what the check's catalogue entry and its data name.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  lstatSync,
  readdirSync,
  readFileSync,
  readlinkSync,
} from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  allRunnerNeedWays,
  CORE_EXEC_PACKAGE_FOLDER,
  decidePackageTestsCheck,
  environmentNeededBy,
  jobFilesOf,
  legNeedsOf,
  OTHER_CHECKS_TASKS,
  PACKAGE_TEST_EXEMPTIONS,
  PACKAGE_TEST_OWN_BUILDS,
  PACKAGE_TEST_RUNNER_NEEDS,
  PACKAGE_TESTS_CHECK_ID,
  PACKAGE_TESTS_MARKER,
  PACKAGE_TESTS_SETUP_MILLISECONDS,
  PACKAGE_TESTS_SHARD_TARGET_MILLISECONDS,
  PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE,
  PACKAGE_TESTS_SHORT_SHARD_TARGET_MILLISECONDS,
  packageTestsShardCountOf,
  packageTestsShardFoldersOf,
  packageTestsShardWorksOf,
  packageTestWorksOfSelection,
  packageUnitTestTaskOf,
  SAMPLE_PACKAGE_LIMIT_MILLISECONDS,
  sampleTestRunWaysOf,
  UNMEASURED_SAMPLE_COST,
  selectTestedPackages,
  stepsNeededBy,
  testedPackagesOf,
  testToolsOf,
  typeCheckTargetOf,
  leftOutAddressesOf,
  MEASURED_RANGES,
  packageTasksOf,
  targetsIn,
  workKeyOf,
  type CommitTextReader,
  type MeasuredRange,
  type PackageSelection,
  type PackageTestTarget,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { declaredInputsOf, } from './ci-push-checks-declared-task-inputs-fixture.ts';
import {
  CHECK_CATALOGUE,
  manifestGraphOf,
  pathMatches,
  planOf,
  WHOLE_TREE_START,
  type ChangedPaths,
  type CheckDecision,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  EXCLUDE_GAMES,
  isChangelogPath,
} from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One tracked file's text, or an empty string when the checkout holds no such file.

 @param path - repository-relative path

 @returns the text

 @example
 ```ts
 textOf('BUILD');
 ```
 */
function textOf(path: string,): string {
  try {
    return readFileSync(
      join(
        REPOSITORY_ROOT,
        path,
      ),
      'utf8',
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return '';
    throw error;
  }
}

/**
 The tracked files one Git LFS include pattern names whose attributes hand them to Git LFS.

 @param pattern - one include pattern of an `lfs:` need, from the repository root

 @returns their repository-relative paths

 @example
 ```ts
 lfsFilesNamedBy({ pattern: 'package/a/core/asset/*.png', });
 ```
 */
function lfsFilesNamedBy({ pattern, }: { readonly pattern: string; },): readonly string[] {
  /**
   The tracked files the pattern names whose `filter` attribute is Git LFS's, each ended by a NUL.
   */
  const listed = spawnSync(
    'git',
    [
      '-C',
      REPOSITORY_ROOT,
      'ls-files',
      '-z',
      '--',
      EXCLUDE_GAMES,
      // One positive pathspec, because two would name every file either one matches.
      `:(glob,attr:filter=lfs)${pattern}`,
    ],
    { encoding: 'utf8', },
  );
  return listed.stdout
    .split('\0',)
    .filter(function isPath(path: string,): boolean {
      return path !== '';
    },);
}

/**
 Every package folder of the checkout.
 */
const PACKAGE_FOLDERS: readonly string[] = readdirSync(join(
  REPOSITORY_ROOT,
  'package',
),).flatMap(function foldersOfCategory(category: string,): readonly string[] {
  return readdirSync(
    join(
      REPOSITORY_ROOT,
      'package',
      category,
    ),
    { withFileTypes: true, },
  )
    .filter(function isFolder(entry,): boolean {
      return entry.isDirectory();
    },)
    .map(function folderOfEntry(entry,): string {
      return `package/${category}/${entry.name}`;
    },);
},);

/**
 Each package's `BUILD` text, as the check chooser reads it.
 */
const BUILD_FILES: ReadonlyMap<string, string> = new Map(PACKAGE_FOLDERS
  .map(function entryOf(folder: string,) {
    return [
      folder,
      textOf(`${folder}/BUILD`,),
    ] as const;
  },)
  .filter(function holdsOne(entry,): boolean {
    return entry[1] !== '';
  },),);

/**
 What can be tested in this checkout.
 */
const DECLARED = testedPackagesOf({
  buildFiles: BUILD_FILES,
  tsconfigTexts: new Map(PACKAGE_FOLDERS.map(function entryOf(folder: string,) {
    return [
      folder,
      textOf(`${folder}/tsconfig.json`,),
    ] as const;
  },),),
  rootBuildText: textOf('BUILD',),
  otherChecksTasks: OTHER_CHECKS_TASKS,
  exemptions: PACKAGE_TEST_EXEMPTIONS,
},);

/**
 The dependency graph of this checkout.
 */
const GRAPH = manifestGraphOf(PACKAGE_FOLDERS.flatMap(function manifestsOfFolder(folder: string,) {
  return [
    'package.json',
    'Cargo.toml',
  ].map(function manifest(name: string,) {
    return {
      path: `${folder}/${name}`,
      text: textOf(`${folder}/${name}`,),
    };
  },)
    .filter(function holdsText(file,): boolean {
      return file.text !== '';
    },);
},),);

/**
 What Git holds for one path of this checkout: a link's own target, and any other file's text.

 @param path - the repository-relative path

 @returns that text, or an empty string when there is none

 @example
 ```ts
 blobOf('BUILD');
 ```
 */
function blobOf(path: string,): string {
  /**
   What stands at the path, without following a link.
   */
  const stands = lstatSync(
    join(
      REPOSITORY_ROOT,
      path,
    ),
    { throwIfNoEntry: false, },
  );
  if (stands?.isSymbolicLink() !== true) return textOf(path,);
  return readlinkSync(join(
    REPOSITORY_ROOT,
    path,
  ),);
}

/**
 What can be tested, with the files the job runs read from this checkout as the check chooser reads them from the commit
 under test.
 */
const TESTABLE = {
  ...DECLARED,
  jobFiles: await jobFilesOf({
    job: PACKAGE_TESTS_CHECK_ID,
    testable: DECLARED,
    buildTextOf: function buildTextOf(folder: string,): string {
      return textOf(folder === '' ? 'BUILD' : `${folder}/BUILD`,);
    },
    textsOf: async function textsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
      return new Map(paths.map(function entryOf(path: string,) {
        return [
          path,
          blobOf(path,),
        ] as const;
      },)
        .filter(function holdsText(entry,): boolean {
          return entry[1] !== '';
        },),);
    },
    folderOfName: GRAPH.folderOfName,
  },),
};

/**
 The tools the root `BUILD` gives every test, the linter's configuration and rules and the program package among them.
 */
const TOOL_INPUTS: readonly string[] = targetsIn(textOf('BUILD',),).get('sandbox_tools',)
  ?.inputs
  ?? [];

/**
 The root files the root `BUILD` gives every test, which generated targets list as cache inputs rather than as files
 their program opens.
 */
const ROOT_INPUTS: readonly string[] = targetsIn(textOf('BUILD',),).get('sandbox_root_inputs',)
  ?.inputs
  ?? [];

/**
 Every path Git tracks in this checkout.
 */
const TRACKED: readonly string[] = spawnSync(
  'git',
  [
    'ls-files',
    '-z',
    '--',
    EXCLUDE_GAMES,
  ],
  {
    cwd: REPOSITORY_ROOT,
    encoding: 'utf8',
    maxBuffer: Number.MAX_SAFE_INTEGER,
  },
).stdout
  .split('\0',)
  .filter(function isPath(path: string,): boolean {
    return path !== '';
  },);

/**
 Every tracked path that is not one of the tools every test is given.
 */
const READABLE_TRACKED: readonly string[] = TRACKED
  .filter(function isNotToolInput(path: string,): boolean {
    return !TOOL_INPUTS.some(function isTool(tool: string,): boolean {
      return pathMatches({
        path,
        pattern: tool,
      },);
    },);
  },)
  .toSorted();

/**
 The leading text of a glob up to its first wildcard, which every path it matches starts with.

 @param pattern - the glob

 @returns its literal prefix

 @example
 ```ts
 literalPrefixOf('package/a/core/src/**'); // 'package/a/core/src/'
 ```
 */
function literalPrefixOf(pattern: string,): string {
  for (let at = 0; at < pattern.length; at += 1) {
    /**
     The pattern character at this position.
     */
    const character = pattern.charAt(at,);
    if ((character === '*') || (character === '?')) return pattern.slice(0, at,);
  }
  return pattern;
}

/**
 Where the first path not ordered before a prefix stands in a sorted list.

 @param paths - the sorted paths

 @param prefix - the text every later path is at or after

 @returns the position

 @example
 ```ts
 lowerBoundOf(['a', 'c',], 'b'); // 1
 ```
 */
function lowerBoundOf(paths: readonly string[], prefix: string,): number {
  /**
   The range still to halve.
   */
  const range = {
    low: 0,
    high: paths.length,
  };
  while (range.low < range.high) {
    /**
     The middle position of the range.
     */
    const middle = Math.floor((range.low + range.high) / 2);
    if ((paths[middle] ?? '') < prefix) range.low = middle + 1;
    else range.high = middle;
  }
  return range.low;
}

/**
 The first tracked path a glob reads, among the paths that are not tools every test is given.

 @param pattern - the glob

 @returns the path alone in a list, or an empty one when the checkout holds no tracked file the glob reads

 @example
 ```ts
 firstReadableTrackedMatching('README.md'); // ['README.md']
 ```
 */
function firstReadableTrackedMatching(pattern: string,): readonly string[] {
  /**
   The text every matching path starts with.
   */
  const prefix = literalPrefixOf(pattern,);
  for (let at = lowerBoundOf(READABLE_TRACKED, prefix,); at < READABLE_TRACKED.length; at += 1) {
    /**
     The path at this position.
     */
    const path = READABLE_TRACKED[at] ?? '';
    if ((prefix !== '') && (!path.startsWith(prefix,))) break;
    if (pathMatches({
      path,
      pattern,
    },)) return [path,];
  }
  return [];
}

/**
 A commit the stand-in ranges start at.
 */
const BASE = 'a'.repeat(40,);
/**
 A commit the stand-in ranges end at.
 */
const HEAD = 'b'.repeat(40,);

/**
 A tool lock naming one Node version and one other tool's version.

 @param node - the Node version

 @param other - the other tool's version

 @returns the lock's text

 @example
 ```ts
 toolLock({ node: '26.0.0', other: '1' });
 ```
 */
function toolLock({
  node,
  other,
}: {
  readonly node: string;
  readonly other: string;
},): string {
  return JSON.stringify({
    tools: {
      node: { version: node, },
      hyperfine: { version: other, },
    },
  },);
}

/**
 The packages one set of changed paths selects.

 @param paths - the changed paths

 @param redPackages - the red packages of the record

 @param textAt - reads a file at a commit

 @returns the selection

 @example
 ```ts
 await selectionOf({ paths: ['README.md'] });
 ```
 */
async function selectionOf({
  paths,
  redPackages = [],
  textAt = async function nothing() {
    return '';
  },
}: {
  readonly paths: readonly string[];
  readonly redPackages?: readonly string[];
  readonly textAt?: CommitTextReader;
},): Promise<PackageSelection> {
  return await selectTestedPackages({
    changed: {
      start: BASE,
      paths: new Set(paths,),
    },
    redPackages,
    graph: GRAPH,
    testable: TESTABLE,
    headCommit: HEAD,
    textAt,
  },);
}

/**
 The packages one measured range of a push run selects.

 @param range - the measured range, with its changed paths and its content-read files' texts

 @returns the selection

 @example
 ```ts
 await selectionOfRange(MEASURED_RANGES[0]);
 ```
 */
async function selectionOfRange(range: MeasuredRange,): Promise<PackageSelection> {
  return await selectTestedPackages({
    changed: {
      start: range.start,
      paths: new Set(range.paths,),
    },
    redPackages: [],
    graph: GRAPH,
    testable: TESTABLE,
    headCommit: range.head,
    textAt: async function textAt({ commit, path, },): Promise<string> {
      /**
       The content-read input's text at both ends, when this range changed it.
       */
      const held = range.texts[path];
      if (held === undefined) return '';
      if (commit === range.start) return held.before;
      if (commit === range.head) return held.after;
      return '';
    },
  },);
}

/**
 A package of this checkout that holds a manifest and declares no unit test target.
 */
const UNTESTED = [...GRAPH.folderOfName
  .values(),].find(function isUntested(folder: string,): boolean {
    return !(TESTABLE.tested
      .has(folder,) || TESTABLE.leftOut
        .has(folder,));
  },) ?? '';

/**
 The plan of one manual run that names checks and packages, over this checkout.

 @param namedChecks - the checks it names

 @param namedPackages - the package folders it names

 @returns every check's decision

 @example
 ```ts
 await namedRun({ namedChecks: ['package-tests'], namedPackages: ['package/or-throw/core'] });
 ```
 */
/**
 The package folders that hold a Rust crate.
 */
const CARGO_FOLDERS: ReadonlySet<string> = new Set(PACKAGE_FOLDERS.filter(function holdsCrate(folder: string,): boolean {
  return textOf(`${folder}/Cargo.toml`,) !== '';
},),);
/**
 The package folders that declare the Oxlint check.
 */
const LINTED_FOLDERS: ReadonlySet<string> = new Set(PACKAGE_FOLDERS.filter(function declaresLint(folder: string,): boolean {
  return textOf(`${folder}/BUILD`,).includes('name="lint.oxlint",',);
},),);

async function namedRun({
  namedChecks,
  namedPackages,
}: {
  readonly namedChecks: readonly string[];
  readonly namedPackages: readonly string[];
},): Promise<readonly CheckDecision[]> {
  return await planOf({
    kind: 'dispatch',
    headCommit: HEAD,
    baseCommit: '',
    dayStart: '',
    checks: CHECK_CATALOGUE,
    graph: GRAPH,
    cargoFolders: CARGO_FOLDERS,
    recordOf: function none() {
      return { kind: 'absent', } as const;
    },
    changedPathsFrom: async function none(): Promise<ChangedPaths> {
      return {
        start: BASE,
        paths: new Set(),
      };
    },
    testablePackages: TESTABLE,
    lintedFolders: LINTED_FOLDERS,
    namedChecks,
    namedPackages,
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: selectTestedPackages.name,
      children: [
        it({
          name: 'starts each package on a change to any tracked file its test target, or a task it runs after, declares',
          fn: async () => {
            /**
             The packages that declare each glob.
             */
            const declarers = new Map<string, string[]>();
            for (const [folder, target,] of TESTABLE.tested) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- the BUILD files are read once and every later call answers from them
              for (const glob of await declaredInputsOf({
                root: REPOSITORY_ROOT,
                tasks: [
                  target.unitTestTask,
                  target.typeCheckTask,
                ].filter(function isRun(task: string,): boolean {
                  return task !== '';
                },),
              },)) {
                declarers.set(
                  glob,
                  [
                    ...declarers.get(glob,) ?? [],
                    folder,
                  ],
                );
              }
            }
            /**
             One tracked file of each glob with the packages that declare it, so each file is planned once.
             */
            const samples = new Map<string, Set<string>>();
            for (const [glob, folders,] of declarers) {
              /**
               A tracked file the glob reads. The tools every test is given are declared inputs of every task, and a task
               reads of them only what the job runs, whose change selects core-exec and the sample.
               */
              const [sample,] = firstReadableTrackedMatching(glob,);
              if (sample === undefined) continue;
              // The root files the root BUILD gives every test are Pants cache inputs, not files these tasks open; one
              // entry of this check's own input list decides each of them.
              if (ROOT_INPUTS.some(function matchesRootInput(pattern: string,): boolean {
                return pathMatches({
                  path: sample,
                  pattern,
                },);
              },)) continue;
              // Pants invalidates a package's sandbox on a changed changelog, but no test opens one, so this check
              // ignores a changelog change.
              if (isChangelogPath(sample,)) continue;
              samples.set(
                sample,
                new Set([
                  ...samples.get(sample,) ?? [],
                  ...folders,
                ],),
              );
            }
            expect(samples.size,).toBeGreaterThan(TESTABLE.tested
              .size,);
            /**
             Each file a change to which would leave a declaring package untested.
             */
            const missed: string[] = [];
            for (const [path, folders,] of samples) {
              /**
               What a change of that file alone selects.
               */
              // oxlint-disable-next-line eslint/no-await-in-loop -- each selection is its own case, and one at a time keeps a failure readable
              const selection = await selectionOf({ paths: [path,], },);
              if (selection.all) continue;
              /**
               The packages it starts.
               */
              const started = new Set(selection.packages,);
              for (const folder of folders) {
                if (!started.has(folder,)) missed.push(`${folder} is not started by ${path}`,);
              }
            }
            expect(missed,).toStrictEqual([],);
          },
        },),
        it({
          name: 'starts the suites that declare they read a workflow, core-exec among them, on a change to the workflow alone',
          fn: async () => {
            /**
             What a change of this repository's one push workflow selects.
             */
            const selection = await selectionOf({ paths: ['.github/workflows/push-checks.yml',], },);
            expect(selection.all,).toBe(false,);
            expect(selection.packages,).toContain('package/monorepo-task/core-exec',);
            expect(selection.packages,).not.toContain('package/or-throw/core',);
            expect(selection.packages
              .length,).toBeLessThan(TESTABLE.tested
                .size / 10,);
          },
        },),
        it({
          name: 'starts the tests of a package on a change to a file its declared inputs name in another package',
          fn: async () => {
            // `external_inputs_package_pi-shared_subagent-driver` in the root BUILD names this file of another package.
            expect((await selectionOf({ paths: ['package/git-policy/cli/README.md',], },)).packages,)
              .toContain('package/pi-shared/subagent-driver',);
            // Nothing depends on the README of a package no test reads.
            expect((await selectionOf({ paths: ['README.md',], },)).packages,).toStrictEqual([],);
          },
        },),
        it({
          name: 'starts the test of the library-site switch on a change to either build\'s Gradle version, to the script and to the test',
          fn: async () => {
            // A Gradle update is the day this test is for: the script reaches into Gradle's insides, and no generic case of this file
            // notices a `BUILD` file that stops declaring another package's wrapper.
            for (const path of [
              'package/music-player/android-app/gradle/wrapper/gradle-wrapper.properties',
              'package/linter/kotlin/gradle/wrapper/gradle-wrapper.properties',
              'package/gradle/switch-library-sites/switch-library-sites.gradle.kts',
              'package/gradle/switch-library-sites/src/switch-library-sites.unit.test.ts',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each selection is its own case, and one at a time keeps a failure readable
              expect({ path, started: (await selectionOf({ paths: [path,], },)).packages
                .includes('package/gradle/switch-library-sites',), },).toStrictEqual({ path, started: true, },);
            }
          },
        },),
        it({
          name: 'selects the changed package and the packages that depend on it, not the rest',
          fn: async () => {
            /**
             What a change of one widely used package selects.
             */
            const selection = await selectionOf({ paths: ['package/or-throw/core/src/index.ts',], },);
            expect(selection.packages,).toContain('package/or-throw/core',);
            expect(selection.packages,).toContain('package/monorepo-task/core-exec',);
            expect(selection.packages
              .length,).toBeLessThan(TESTABLE.tested
                .size,);
          },
        },),
        it({
          name: 'selects a package that reads another by a relative path only its tsconfig names, and not without that reading',
          fn: async () => {
            /**
             A file of a package the ide app reads by relative imports, which no manifest of it declares.
             */
            const changed = 'package/caught-value/core/src/index.ts';
            // The job's own programs import this package, which selects core-exec and the sample, so both plans leave
            // the job's files out and show the graph alone.
            expect((await selectTestedPackages({
              changed: {
                start: BASE,
                paths: new Set([changed,],),
              },
              redPackages: [],
              graph: GRAPH,
              testable: DECLARED,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },)).packages,).toContain('package/ide/app',);
            /**
             The same change planned without reading any tsconfig, which shows the reading is what selects the app.
             */
            const without = await selectTestedPackages({
              changed: {
                start: BASE,
                paths: new Set([changed,],),
              },
              redPackages: [],
              graph: GRAPH,
              testable: testedPackagesOf({
                buildFiles: BUILD_FILES,
                tsconfigTexts: new Map(),
                rootBuildText: textOf('BUILD',),
                otherChecksTasks: OTHER_CHECKS_TASKS,
                exemptions: PACKAGE_TEST_EXEMPTIONS,
              },),
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },);
            expect(without.packages,).not.toContain('package/ide/app',);
          },
        },),
        it({
          name: 'selects a package that reads a changed one only through others, as a changed type reaches it',
          fn: async () => {
            /**
             What a change of a package at the bottom of many others selects.
             */
            const selection = await selectionOf({ paths: ['package/const/core/src/index.ts',], },);
            /**
             Packages that declare no dependency on it and read it through another package.
             */
            const indirect = selection.packages
              .filter(function declaresItNot(folder: string,): boolean {
                return (folder !== 'package/const/core') && (!(GRAPH.declares
                  .get(folder,)
                  ?? []).includes('package/const/core',));
              },);
            expect(indirect.length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'selects every package on a change to the compiler options, which some packages read without declaring them',
          fn: async () => {
            expect((await selectionOf({ paths: ['package/config/typescript/tsconfig.options.json',], },)).all,).toBe(true,);
          },
        },),
        it({
          name: 'selects every package on a change to a shared input',
          fn: async () => {
            for (const path of [
              'pants.toml',
              '.browserslistrc',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each path is its own case and the cases share one graph
              expect((await selectionOf({ paths: [path,], },)).all,).toBe(true,);
            }
          },
        },),
        it({
          name: 'tries core-exec, what the push reaches and the sample for a file the job runs, and tests every package for the root BUILD',
          fn: async () => {
            /**
             The sample of this checkout.
             */
            const sample = sampleTestRunWaysOf({
              tested: TESTABLE.tested,
              needs: PACKAGE_TEST_RUNNER_NEEDS,
            },);
            for (const path of [
              'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-one-package.ts',
              'package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',
              'package/monorepo-task/core-exec/src/tsrs-filter.ts',
              'package/monorepo-task/core-exec/src/pants-command-goal-guard.ts',
            ]) {
              /**
               What a change of that job file selects.
               */
              // oxlint-disable-next-line eslint/no-await-in-loop -- each path is its own case and the cases share one graph
              const selection = await selectionOf({ paths: [path,], },);
              expect(selection.all,).toBe(false,);
              expect(selection.packages,).toContain(CORE_EXEC_PACKAGE_FOLDER,);
              for (const folder of sample.sample) expect(selection.packages,).toContain(folder,);
              expect(selection.packages.length,).toBeLessThan(TESTABLE.tested.size,);
              /**
               The plan's reason note, or an empty string when it has none.
               */
              const note = selection.note ?? '';
              expect(note,).toContain('a program that runs the tests changed',);
              expect(note,).toContain(path,);
              expect(note,).toContain('; the sample adds ',);
              /**
               The text after the sample count label.
               */
              const sampleAddedText = note.split('; the sample adds ')[1] ?? '';
              /**
               The sample count as a number.
               */
              const sampleAdded = Math.trunc(Number(sampleAddedText.split(' ',)[0] ?? '',),);
              expect(Number.isNaN(sampleAdded,),).toBe(false,);
              expect(sampleAddedText.endsWith(' package(s)',),).toBe(true,);
            }
            expect((await selectionOf({ paths: ['BUILD',], },)).all,).toBe(true,);
            /**
             What a change to a program of another job selects.
             */
            const other = await selectionOf({ paths: ['package/monorepo-task/core-exec/src/music-player-desktop-action.ts',], },);
            expect(other.all,).toBe(false,);
            expect(other.packages,).toContain('package/monorepo-task/core-exec',);
            expect(other.packages
              .length,).toBeLessThan(TESTABLE.tested
                .size / 10,);
          },
        },),
        it({
          name: 'reads what a change of the tool lock reaches: every package when a tool that runs tests moved, none when another did',
          fn: async () => {
            /**
             A reader in which only one tool moved between the two commits.

             @param moved - whether the Node version moved as well

             @returns the reader

             @example
             ```ts
             readerOf(true);
             ```
             */
            function readerOf(moved: boolean,): CommitTextReader {
              return async function textAt({ commit, },): Promise<string> {
                return toolLock({
                  node: (moved && (commit === HEAD)) ? '27.0.0' : '26.0.0',
                  other: commit === HEAD ? '2' : '1',
                },);
              };
            }
            expect((await selectionOf({
              paths: ['chromapm.lock.json',],
              textAt: readerOf(false,),
            },)).all,).toBe(false,);
            expect((await selectionOf({
              paths: ['chromapm.lock.json',],
              textAt: readerOf(true,),
            },)).all,).toBe(true,);
            expect(testToolsOf('not a lock',),).toBe('',);
          },
        },),
        it({
          name: 'keeps a red package that declares nothing to run any more, and lets go one that left the tree or one other checks run whole',
          fn: async () => {
            expect(UNTESTED,).not.toBe('',);
            /**
             What a push that changed nothing keeps.
             */
            const selection = await selectionOf({
              paths: [],
              redPackages: [
                UNTESTED,
                'package/gone/core',
                // Its unit tests are a catalogue check's and its type check runs among a fuzz check's steps.
                'package/toml-edit/core',
              ],
            },);
            expect(selection.packages,).toStrictEqual([UNTESTED,],);
          },
        },),
        it({
          name: 'selects every package for each input the check shares with every package',
          fn: async () => {
            for (const path of [
              'BUILD',
              'pants.toml',
              '.browserslistrc',
              'browserslist-data.lock.json',
              'package/config/typescript/tsconfig.options.json',
              'package/pnpm-override/shim-katex/package.json',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each path is its own case and the cases share one graph
              expect({ path, all: (await selectionOf({ paths: [path,], },)).all, },).toStrictEqual({ path, all: true, },);
            }
          },
        },),
        it({
          name: 'selects no package, or only the package that declares it, for a root file the check\'s programs and tools do not open',
          fn: async () => {
            for (const [path, packages,] of [
              ['.gitignore', [],],
              ['oxlint.config.ts', [],],
              // Only this package's tasks declare it as their own input.
              ['chromapm.plan.jsonc', ['package/wg/cli-quicker',],],
              ['speed_test_entries.json', [],],
            ] as const) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each path is its own case and the cases share one graph
              expect({ path, selection: await selectionOf({ paths: [path,], },), },).toStrictEqual({
                path,
                selection: {
                  all: false,
                  packages,
                },
              },);
            }
          },
        },),
        it({
          name: 'chooses no package for a manifest whose only change is its version line, and still chooses one for another field',
          fn: async () => {
            /**
             What a manifest with only its version changed selects.
             */
            const versionOnly = await selectionOf({
              paths: ['package/dom/core/package.json',],
              textAt: async function textAt({ commit, },): Promise<string> {
                return commit === BASE ? '{"version":"1.0.0"}' : '{"version":"1.0.1"}';
              },
            },);
            expect(versionOnly,).toStrictEqual({
              all: false,
              packages: [],
            },);
            /**
             What the same manifest selects when a field other than its version changed.
             */
            const realChange = await selectionOf({
              paths: ['package/dom/core/package.json',],
              textAt: async function textAt({ commit, },): Promise<string> {
                return commit === BASE ? '{"version":"1.0.0","description":"before"}' : '{"version":"1.0.1","description":"after"}';
              },
            },);
            expect(realChange.packages,).toContain('package/dom/core',);
          },
        },),
        it({
          name: 'reads unit_test_exempt_packages.json by its entries, selecting the package whose entry changed',
          fn: async () => {
            /**
             The list before the range.
             */
            const before = JSON.stringify({ 'package/dom/core': { 'own-tests': 'no unit test yet', }, },);
            /**
             The list after the range.
             */
            const after = JSON.stringify({ 'package/dom/core': { 'own-tests': 'still no unit test', }, },);
            expect(await selectionOf({
              paths: ['unit_test_exempt_packages.json',],
              textAt: async function textAt({ commit, },): Promise<string> {
                return commit === BASE ? before : after;
              },
            },),).toStrictEqual({
              all: false,
              packages: ['package/dom/core',],
            },);
          },
        },),
        it({
          name: 'reads sandbox-deps.json by its entries, selecting the package whose entry changed',
          fn: async () => {
            /**
             The manifest before the range.
             */
            const before = JSON.stringify({
              packages: { 'package/dom/core': { dep: { kind: 'store', version: '1.0.0', }, }, },
            },);
            /**
             The manifest after the range.
             */
            const after = JSON.stringify({
              packages: { 'package/dom/core': { dep: { kind: 'store', version: '2.0.0', }, }, },
            },);
            /**
             The packages whose tasks declare they read the manifest, which the job's sandbox setup opens for them.
             */
            const declaring = [...TESTABLE.tested.values(),]
              .filter(function declaresIt(target,): boolean {
                return target.outsideReads.includes('sandbox-deps.json',);
              },)
              .map(function folderOfTarget(target,): string {
                return target.folder;
              },);
            expect(await selectionOf({
              paths: ['sandbox-deps.json',],
              textAt: async function textAt({ commit, },): Promise<string> {
                return commit === BASE ? before : after;
              },
            },),).toStrictEqual({
              all: false,
              packages: [...new Set([
                ...declaring,
                'package/dom/core',
              ],),].toSorted(function byPath(left: string, right: string,): number {
                return left.localeCompare(right,);
              },),
            },);
          },
        },),
        it({
          name: 'reads a pnpm-workspace catalog entry by its name, selecting the packages that declare that tool from the catalog',
          fn: async () => {
            /**
             The workspace file before the range.
             */
            const before = "catalog:\n  'tinytool': '>=1.0.0'\n";
            /**
             The workspace file after the range.
             */
            const after = "catalog:\n  'tinytool': '>=2.0.0'\n";
            /**
             The lock at the head, with one importer declaring the changed tool from the catalog.
             */
            const lock = [
              "lockfileVersion: '9.0'",
              '',
              'importers:',
              '  package/dom/core:',
              '    devDependencies:',
              '      tinytool:',
              "        specifier: 'catalog:'",
              '        version: 1.0.0',
              '',
            ].join('\n',);
            expect(await selectionOf({
              paths: ['pnpm-workspace.yaml',],
              textAt: async function textAt({ commit, path, },): Promise<string> {
                if (path === 'pnpm-workspace.yaml') return commit === BASE ? before : after;
                return lock;
              },
            },),).toStrictEqual({
              all: false,
              packages: ['package/dom/core',],
            },);
          },
        },),
        it({
          name: 'selects every package when pnpm-workspace.yaml changes outside its catalog',
          fn: async () => {
            /**
             The workspace file before the range.
             */
            const before = "catalog:\n  'tinytool': '>=1.0.0'\nhoist: false\n";
            /**
             The workspace file after the range.
             */
            const after = "catalog:\n  'tinytool': '>=1.0.0'\nhoist: true\n";
            expect((await selectionOf({
              paths: ['pnpm-workspace.yaml',],
              textAt: async function textAt({ commit, },): Promise<string> {
                return commit === BASE ? before : after;
              },
            },)).all,).toBe(true,);
          },
        },),
        it({
          name: 'selects the packages the three measured ranges reach, from fixtures of their changed paths',
          fn: async () => {
            /**
             Each measured range by its run number.
             */
            const byRun = new Map(MEASURED_RANGES.map(function entryOf(range: MeasuredRange,) {
              return [range.run, range,] as const;
            },),);
            /**
             The range of run 51843381525.
             */
            const first = byRun.get('51843381525',);
            if (first === undefined) throw new Error('the fixture holds no run 51843381525',);
            /**
             The range of run 51848198654.
             */
            const second = byRun.get('51848198654',);
            if (second === undefined) throw new Error('the fixture holds no run 51848198654',);
            /**
             The range of run 51858781061.
             */
            const third = byRun.get('51858781061',);
            if (third === undefined) throw new Error('the fixture holds no run 51858781061',);
            // Run 51843381525 changed the job's own programs, so every package's tests run.
            expect((await selectionOfRange(first,)).all,).toBe(true,);
            // Run 51848198654 changed lock and sandbox-deps entries of nine packages, so those and their dependents run.
            /**
             What the range of run 51848198654 selects.
             */
            const secondSelection = await selectionOfRange(second,);
            expect(secondSelection.all,).toBe(false,);
            expect(secondSelection.packages,).toContain('package/dom/core',);
            expect(secondSelection.packages
              .length,).toBeLessThan(TESTABLE.tested
                .size,);
            // Run 51858781061 changed the root importer's rolldown dependency in the lock, which reaches every package.
            expect((await selectionOfRange(third,)).all,).toBe(true,);
          },
        },),
      ],
    }),
    describe({
      name: typeCheckTargetOf.name,
      children: [
        it({
          name: 'runs the window test of a package whose TypeScript tests declare one, and of no crate',
          fn: async () => {
            /**
             The packages of this checkout with a window test this check runs.
             */
            const withWindowTest = [...BUILD_FILES,].filter(function hasOne([folder, text,],): boolean {
              expect(targetsIn(text,),).toBe(targetsIn(text,),);
              return packageTasksOf({
                folder,
                targets: targetsIn(text,),
                leftOutAddresses: new Set(),
              },)
                .windowTestTask
                !== '';
            },)
              .map(function folderOfEntry([folder,],): string {
                return folder;
              },);
            expect(withWindowTest,).toStrictEqual([],);
            /**
             A package with both targets, the window test left out by an exemption.
             */
            const leftOut = packageTasksOf({
              folder: 'package/a/app',
              targets: targetsIn('adhoc_tool(\n    name="test.unit",\n)\nadhoc_tool(\n    name="test.wayland",\n)\n',),
              leftOutAddresses: leftOutAddressesOf({
                otherChecksTasks: ['//package/a/app:test:wayland',],
                exemptions: [],
              },),
            },);
            expect(leftOut.windowTestTask,).toBe('',);
            expect(leftOut.unitTestTask,).toBe('//package/a/app:test:unit',);
            expect(leftOut.leftOut,).toBe(true,);
          },
        },),
        it({
          name: 'gives a type check to each package whose lint.types names the compiler anywhere it reaches, however it runs it',
          fn: async () => {
            /**
             Each package that names the compiler under its lint.types and got no type check, read from the text of each
             target reached so the reading does not share the check's own.
             */
            const unchecked = [...BUILD_FILES,].filter(function namesCompilerUnchecked([folder, text,],): boolean {
              /**
               The package's targets.
               */
              const targets = targetsIn(text,);
              if (typeCheckTargetOf({
                folder,
                targets,
              },).present) return false;
              /**
               The target names still to read.
               */
              const pending = ['lint.types',];
              /**
               The names read.
               */
              const read = new Set<string>();
              while (pending.length > 0) {
                /**
                 The next name.
                 */
                const name = pending.pop() ?? '';
                if (read.has(name,) || (!targets.has(name,))) continue;
                read.add(name,);
                for (const address of [
                  ...targets.get(name,)
                    ?.dependencies
                    ?? [],
                  ...targets.get(name,)
                    ?.invokes
                    ?? [],
                ]) {
                  pending.push(address.startsWith(':',) ? address.slice(1,) : address.replace(`//${folder}:`, '',),);
                }
              }
              // Each target of a generated BUILD file ends with a bracket alone on its line.
              return text.split('\n)\n',)
                .some(function isReachedCompile(block: string,): boolean {
                  return [...read,].some(function isItsName(name: string,): boolean {
                    return block.includes(`name="${name}"`,);
                  },) && (block.includes('tsrs',) || block.includes('//:tsc"',));
                },);
            },)
              .map(function folderOfEntry([folder,],): string {
                return folder;
              },);
            expect(unchecked,).toStrictEqual([],);
          },
        },),
        it({
          name: 'finds the wrapper of the compiler a target starts by the path of its file, and expects no line of a file written',
          fn: async () => {
            expect(typeCheckTargetOf({
              folder: 'package/a/app',
              targets: targetsIn(
                'adhoc_tool(\n    name="lint.types",\n    runnable="//:node",\n    args=[\n'
                  + '        "../../monorepo-task/core-exec/src/tsrs-filter.ts",\n        "--noEmit",\n    ],\n)\n',
              ),
            },),).toStrictEqual({
              present: true,
              value: {
                name: 'lint.types',
                printsWhatItWrote: false,
              },
            },);
          },
        },),
        it({
          name: 'runs the target of the TypeScript part where lint.types also compiles Rust, and none for a Rust package',
          fn: async () => {
            /**
             The target each of three packages of this checkout is type checked by.
             */
            const targets = [
              'package/search-shadow/cli',
              'package/agent-harness-shared/qwen-token-plan-individual-listing',
              'package/git-policy/cli',
            ].map(function targetOfFolder(folder: string,): string {
              /**
               The package's type check target, when it has one.
               */
              const target = typeCheckTargetOf({
                folder,
                targets: targetsIn(textOf(`${folder}/BUILD`,),),
              },);
              return target.present ? target.value
                .name : '';
            },);
            expect(targets,).toStrictEqual([
              'lint.types.tooling',
              'lint.types',
              '',
            ],);
          },
        },),
        it({
          name: 'expects no compiler line of a target that runs the compiler by itself, which prints none on a pass',
          fn: async () => {
            expect(typeCheckTargetOf({
              folder: 'package/zfs/request-to-openzfs-kernel-device',
              targets: targetsIn(textOf('package/zfs/request-to-openzfs-kernel-device/BUILD',),),
            },),).toStrictEqual({
              present: true,
              value: {
                name: 'lint.types.tooling',
                printsWhatItWrote: false,
              },
            },);
          },
        },),
        it({
          name: 'leaves a type check another check runs to that check, and keeps the unit tests of the same package',
          fn: async () => {
            /**
             The tasks of a package whose type check a fuzz check's step runs, and of one whose tests a catalogue check runs.
             */
            const tasks = [
              'package/toml-edit/core.fuzz',
              'package/logger/core',
            ].map(function tasksOfFolder(folder: string,) {
              /**
               What this check runs of it.
               */
              const {
                typeCheckTask,
                unitTestTask,
              } = packageTasksOf({
                folder,
                targets: targetsIn(textOf(`${folder}/BUILD`,),),
                leftOutAddresses: leftOutAddressesOf({
                  otherChecksTasks: OTHER_CHECKS_TASKS,
                  exemptions: PACKAGE_TEST_EXEMPTIONS,
                },),
              },);
              return [
                typeCheckTask,
                unitTestTask,
              ];
            },);
            expect(tasks,).toStrictEqual([
              [
                '',
                '//package/toml-edit/core.fuzz:test:unit',
              ],
              [
                '//package/logger/core:lint:types',
                '',
              ],
            ],);
          },
        },),
      ],
    },),
    describe({
      name: sampleTestRunWaysOf.name,
      children: [
        it({
          name: 'chooses one tested package for every way the tests run, and reports a way no package fills',
          fn: async () => {
            /**
             The sample of this checkout.
             */
            const result = sampleTestRunWaysOf({
              tested: TESTABLE.tested,
              needs: PACKAGE_TEST_RUNNER_NEEDS,
            },);
            // No active package has a window test here or asks for Rust while the Electron packages are paused.
            expect(result.missing,).toStrictEqual([
              'window-test',
              'android-sdk',
              'rust',
            ],);
            expect(allRunnerNeedWays()
              .every(function isAccountedFor(way: string,): boolean {
                return result.ways.has(way,) || result.missing.includes(way,) || result.leftToTheDailyRun.includes(way,);
              },),).toBe(true,);
            expect(result.sample
              .every(function isTested(folder: string,): boolean {
                return TESTABLE.tested.has(folder,);
              },),).toBe(true,);
            /**
             The sample without the only package whose tests pull a container image.
             */
            const withoutImage = sampleTestRunWaysOf({
              tested: new Map([...TESTABLE.tested,]
                .filter(function isNotContainerPackage([folder,],): boolean {
                  return folder !== 'package/pi-shared/subagent-driver';
                },),),
              needs: PACKAGE_TEST_RUNNER_NEEDS,
            },);
            expect(withoutImage.missing,).toContain('image:',);
          },
        },),
        it({
          name: 'leaves a way only a slow package fills to the daily run, unless nobody has measured that package',
          fn: async () => {
            /**
             The package that needs something of the runner no other one needs.
             */
            const slow = 'package/slow/cli';
            /**
             A package with the same need, whose time each case sets.
             */
            const other = 'package/other/cli';
            /**
             The sample for the given times.

             @param times - each package's measured time

             @returns the sample

             @example
             ```ts
             sampleFor({ 'package/slow/cli': 1_000 });
             ```
             */
            function sampleFor(times: Readonly<Record<string, number>>,): ReturnType<typeof sampleTestRunWaysOf> {
              return sampleTestRunWaysOf({
                tested: new Map(Object.keys(times,)
                  .map(function targetOf(folder,): readonly [string, PackageTestTarget] {
                    return [
                      folder,
                      {
                        folder,
                        unitTestTask: `//${folder}:test:unit`,
                        typeCheckTask: '',
                        testTasks: [],
                        lintTasks: [],
                        taskDependencyFolders: [],
                        tsconfigFolders: [],
                        outsideReads: [],
                        namedFileReads: [],
                      },
                    ];
                  },),),
                needs: Object.keys(times,)
                  .map(function needOf(folder,) {
                    return {
                      folder,
                      needs: ['own-control-group',],
                      reason: 'its tests read their control group',
                    };
                  },),
                millisecondsOf: function timeOf(folder: string,): number {
                  return times[folder] ?? 0;
                },
              },);
            }
            /**
             The time just over the limit.
             */
            const overTheLimit = SAMPLE_PACKAGE_LIMIT_MILLISECONDS + 1;
            /**
             The sample when only the slow package has the need.
             */
            const alone = sampleFor({ [slow]: overTheLimit, },);
            expect(alone.sample,).toStrictEqual([],);
            expect(alone.leftToTheDailyRun,).toContain('own-control-group',);
            expect(alone.missing,).not.toContain('own-control-group',);
            /**
             The sample when a faster package has it too.
             */
            const withAnother = sampleFor({
              [slow]: overTheLimit,
              [other]: SAMPLE_PACKAGE_LIMIT_MILLISECONDS,
            },);
            expect(withAnother.ways
              .get('own-control-group',),).toBe(other,);
            expect(withAnother.leftToTheDailyRun,).toStrictEqual([],);
            // A new package has no time yet, and the sample may be the first to try what it needs.
            expect(sampleFor({ [slow]: UNMEASURED_SAMPLE_COST, },).ways
              .get('own-control-group',),).toBe(slow,);
            // The package with the programs is tested whenever one of them changes, however long it takes.
            expect(sampleFor({ [CORE_EXEC_PACKAGE_FOLDER]: overTheLimit, },).ways
              .get('own-control-group',),).toBe(CORE_EXEC_PACKAGE_FOLDER,);
          },
        },),
        it({
          name: 'chooses the least measured package of a way and picks another when it leaves or changes its way',
          fn: async () => {
            /**
             One package target with unit tests and whichever other way a case names.

             @param folder - the package folder

             @param unitTestTask - the unit test task, or an empty string

             @param windowTestTask - its window test task, when the case adds one

             @returns the target

             @example
             ```ts
             targetOf({ folder: 'package/a/core' });
             ```
             */
            function targetOf({
              folder,
              unitTestTask = `//${folder}:test:unit`,
              windowTestTask,
            }: {
              readonly folder: string;
              readonly unitTestTask?: string;
              readonly windowTestTask?: string;
            },): PackageTestTarget {
              return {
                folder,
                unitTestTask,
                typeCheckTask: '',
                testTasks: [],
                lintTasks: [],
                taskDependencyFolders: [],
                tsconfigFolders: [],
                outsideReads: [],
                namedFileReads: [],
                ...(windowTestTask === undefined ? {} : { windowTestTask, }),
              };
            }
            /**
             Three packages, one with a window test.
             */
            const tested = new Map([
              ['package/a/core', targetOf({ folder: 'package/a/core', },),],
              ['package/b/core', targetOf({ folder: 'package/b/core', },),],
              ['package/window/app', targetOf({
                folder: 'package/window/app',
                unitTestTask: '',
                windowTestTask: '//package/window/app:test:wayland',
              },),],
            ],);
            /**
             The container need two of them share.
             */
            const needs = [
              {
                folder: 'package/a/core',
                needs: ['image:registry.test/app:1',],
                reason: 'its tests start the image',
              },
              {
                folder: 'package/window/app',
                needs: ['image:registry.test/app:1',],
                reason: 'its tests start the image',
              },
            ];
            /**
             Each package's measured time.
             */
            const times = new Map([
              ['package/a/core', 1_000,],
              ['package/b/core', 5_000,],
              ['package/window/app', 2_000,],
            ],);
            /**
             The least measured time of one package.

             @param folder - the package folder

             @returns its time

             @example
             ```ts
             millisecondsOf('package/a/core');
             ```
             */
            function millisecondsOf(folder: string,): number {
              return times.get(folder,)
                ?? 0;
            }
            /**
             The sample before any package leaves.
             */
            const first = sampleTestRunWaysOf({
              tested,
              needs,
              millisecondsOf,
            },);
            expect(first.ways.get('unit-test',),).toBe('package/a/core',);
            expect(first.ways.get('window-test',),).toBe('package/window/app',);
            expect(first.ways.get('image:',),).toBe('package/a/core',);
            /**
             The sample once the cheapest unit-test package leaves.
             */
            const withoutA = new Map([...tested,]
              .filter(function isNotA([folder,],): boolean {
                return folder !== 'package/a/core';
              },),);
            const second = sampleTestRunWaysOf({
              tested: withoutA,
              needs: [needs[1] ?? {
                folder: 'package/window/app',
                needs: [],
                reason: 'no other entry',
              },],
              millisecondsOf,
            },);
            expect(second.ways.get('unit-test',),).toBe('package/b/core',);
            expect(second.ways.get('image:',),).toBe('package/window/app',);
            expect(second.missing,).not.toContain('unit-test',);
            expect(second.missing,).not.toContain('image:',);
            /**
             The sample once the window package loses its window test.
             */
            const changed = new Map([...tested,]
              .map(function changedWay([folder, target,]): readonly [string, PackageTestTarget] {
                return [
                  folder,
                  folder === 'package/window/app' ? targetOf({ folder, },) : target,
                ];
              },),);
            const third = sampleTestRunWaysOf({
              tested: changed,
              needs,
              millisecondsOf,
            },);
            expect(third.missing,).toContain('window-test',);
          },
        },),
      ],
    },),
    describe({
      name: decidePackageTestsCheck.name,
      children: [
        it({
          name: 'fails without running anything when the record store cannot be read, as a heavy check does',
          fn: async () => {
            /**
             The decision of a push whose record read failed.
             */
            const decision = await decidePackageTestsCheck({
              record: {
                kind: 'unreadable',
                message: 'the API answered 502',
              },
              kind: 'push-main',
              requestChanged: {
                start: 'whole-tree',
                paths: new Set(),
              },
              changedPathsFrom: async function none(): Promise<ChangedPaths> {
                return {
                  start: BASE,
                  paths: new Set(),
                };
              },
              graph: GRAPH,
              testable: TESTABLE,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },);
            expect(decision.run,).toBe(false,);
            expect(decision.fail,).toBe(true,);
          },
        },),
        it({
          name: 'names the changed program that runs the tests and how many packages the sample adds',
          fn: async () => {
            /**
             A program the package tests job runs.
             */
            const jobFile = 'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-one-package.ts';
            /**
             The decision of a push that changed it.
             */
            const decision = await decidePackageTestsCheck({
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              kind: 'push-main',
              requestChanged: {
                start: BASE,
                paths: new Set([jobFile,],),
              },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return {
                  start: BASE,
                  paths: new Set([jobFile,],),
                };
              },
              graph: GRAPH,
              testable: TESTABLE,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.reason,).toContain('a program that runs the tests changed',);
            expect(decision.reason,).toContain(jobFile,);
            expect(decision.reason,).toContain('; the sample adds ',);
            /**
             The text after the sample count label.
             */
            const sampleAddedText = decision.reason.split('; the sample adds ')[1] ?? '';
            /**
             The sample count as a number.
             */
            const sampleAdded = Math.trunc(Number(sampleAddedText.split(' ',)[0] ?? '',),);
            expect(Number.isNaN(sampleAdded,),).toBe(false,);
            expect(sampleAddedText.endsWith(' package(s)',),).toBe(true,);
            /**
             The packages the decision tests.
             */
            const selected = decision.packages
              .split(' ',);
            expect(selected,).toContain(CORE_EXEC_PACKAGE_FOLDER,);
            expect(selected.length,).toBeLessThan(TESTABLE.tested.size,);
            expect(sampleTestRunWaysOf({
              tested: TESTABLE.tested,
              needs: PACKAGE_TEST_RUNNER_NEEDS,
            },).sample
              .every(function isSelected(folder: string,): boolean {
                return selected.includes(folder,);
              },),).toBe(true,);
          },
        },),
        it({
          name: 'the daily run tests every package whatever changed',
          fn: async () => {
            /**
             A program the package tests job runs.
             */
            const jobFile = 'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-one-package.ts';
            /**
             The decision of the daily run.
             */
            const decision = await decidePackageTestsCheck({
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              kind: 'schedule',
              requestChanged: {
                start: WHOLE_TREE_START,
                paths: new Set([jobFile,],),
              },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return {
                  start: 'whole-tree',
                  paths: new Set([jobFile,],),
                };
              },
              graph: GRAPH,
              testable: TESTABLE,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.packages,).toBe([...TESTABLE.tested
              .keys(),]
              .toSorted(function byPath(left: string, right: string,): number {
                return left.localeCompare(right,);
              },)
              .join(' ',),);
            expect(decision.reason,).toContain('the daily run starts the whole Linux profile over the whole tree',);
          },
        },),
        it({
          name: 'keeps a red package in the list even when a shared input selects every package',
          fn: async () => {
            /**
             The decision of a push that changed a shared input.
             */
            const decision = await decidePackageTestsCheck({
              record: {
                kind: 'found',
                commit: BASE,
                state: `state=1:${UNTESTED}`,
              },
              kind: 'push-main',
              requestChanged: {
                start: 'whole-tree',
                paths: new Set(),
              },
              changedPathsFrom: async function shared(): Promise<ChangedPaths> {
                return {
                  start: BASE,
                  paths: new Set(['pants.toml',],),
                };
              },
              graph: GRAPH,
              testable: TESTABLE,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },);
            expect(decision.packages
              .split(' ',),).toContain(UNTESTED,);
          },
        },),
      ],
    },),
    describe({
      name: 'the plan of a manual run',
      children: [
        it({
          name: 'starts only the checks it names, gives a sharded check it leaves out one placeholder shard, and refuses an unknown name',
          fn: async () => {
            /**
             The plan of a run that names the package tests alone.
             */
            const decisions = await planOf({
              kind: 'dispatch',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: '',
              checks: CHECK_CATALOGUE,
              graph: GRAPH,
              cargoFolders: new Set<string>(),
              recordOf: function none() {
                return { kind: 'absent', } as const;
              },
              changedPathsFrom: async function none(): Promise<ChangedPaths> {
                return {
                  start: BASE,
                  paths: new Set(),
                };
              },
              testablePackages: TESTABLE,
              namedChecks: [PACKAGE_TESTS_CHECK_ID,],
            },);
            expect(decisions.filter(function runs(decision: CheckDecision,): boolean {
              return decision.run;
            },)
              .map(function idOf(decision: CheckDecision,): string {
                return decision.id;
              },),).toStrictEqual([PACKAGE_TESTS_CHECK_ID,],);
            expect(decisions.find(function isLint(decision: CheckDecision,): boolean {
              return decision.id === 'oxlint-packages';
            },)
              ?.matrix,).toBe('[{"shard":1,"shards":1}]',);
            /**
             Why a run naming an unknown check was refused.
             */
            let refusal = '';
            try {
              await planOf({
                kind: 'dispatch',
                headCommit: HEAD,
                baseCommit: '',
                dayStart: '',
                checks: CHECK_CATALOGUE,
                graph: GRAPH,
                cargoFolders: new Set<string>(),
                recordOf: function none() {
                  return { kind: 'absent', } as const;
                },
                changedPathsFrom: async function none(): Promise<ChangedPaths> {
                  return {
                    start: BASE,
                    paths: new Set(),
                  };
                },
                namedChecks: ['package-test',],
              },);
            }
            catch (error) {
              refusal = String(error,);
            }
            expect(refusal,).toContain('package-test',);
          },
        },),
        it({
          name: 'looks only at the packages it names, records nothing, and leaves a named check with none of its own packages alone',
          fn: async () => {
            /**
             The plan of a run that names two checks and two TypeScript packages, one of them twice. Both take a few seconds, so
             the times the daily update measures leave them in one job.
             */
            const decisions = await namedRun({
              namedChecks: [
                PACKAGE_TESTS_CHECK_ID,
                'closure-rust',
              ],
              namedPackages: [
                'package/typeface/aquaticat',
                'package/pipe/core',
                'package/typeface/aquaticat',
              ],
            },);
            /**
             The package tests check's answer.
             */
            const tests = decisions.find(function isTests(decision: CheckDecision,): boolean {
              return decision.id === PACKAGE_TESTS_CHECK_ID;
            },);
            expect(tests,).toMatchObject({
              run: true,
              packages: 'package/pipe/core package/typeface/aquaticat',
              record: 'never',
              matrix: '[{"shard":1,"shards":1}]',
            },);
            expect(tests?.carry,).toBe(undefined,);
            expect(decisions.filter(function runs(decision: CheckDecision,): boolean {
              return decision.run;
            },)
              .map(function idOf(decision: CheckDecision,): string {
                return decision.id;
              },),).toStrictEqual([PACKAGE_TESTS_CHECK_ID,],);
            expect(decisions.find(function isClosure(decision: CheckDecision,): boolean {
              return decision.id === 'closure-rust';
            },)
              ?.matrix,).toBe('[{"shard":1,"shards":1}]',);
          },
        },),
        it({
          name: 'gives the Oxlint and closure checks the named packages that are theirs',
          fn: async () => {
            /**
             The plan of a run that names both checks and one package of each.
             */
            const decisions = await namedRun({
              namedChecks: [
                'oxlint-packages',
                'closure-rust',
              ],
              namedPackages: [
                'package/or-throw/core',
                'package/fy/cli-rust',
              ],
            },);
            expect(decisions.find(function isLint(decision: CheckDecision,): boolean {
              return decision.id === 'oxlint-packages';
            },)
              ?.packages,).toBe('package/or-throw/core',);
            expect(decisions.find(function isClosure(decision: CheckDecision,): boolean {
              return decision.id === 'closure-rust';
            },)
              ?.packages,).toBe('package/fy/cli-rust',);
          },
        },),
        it({
          name: 'runs whole a named check that cannot be narrowed to packages, beside one that can',
          fn: async () => {
            /**
             The plan of a run that names a check of each kind and one package.
             */
            const decisions = await namedRun({
              namedChecks: [
                PACKAGE_TESTS_CHECK_ID,
                'music-player-android-app',
              ],
              namedPackages: ['package/or-throw/core',],
            },);
            /**
             The checks the check chooser starts.
             */
            const running = decisions
              .filter(function runs(decision: CheckDecision,): boolean {
                return decision.run;
              },)
              .map(function idOf(decision: CheckDecision,): string {
                return decision.id;
              },)
              .toSorted();
            expect(running,).toStrictEqual([
              'music-player-android-app',
              PACKAGE_TESTS_CHECK_ID,
            ],);
          },
        },),
        it({
          name: 'lints only the named crates in a run that names the Rust lint check, and records nothing',
          fn: async () => {
            const decisions = await namedRun({
              namedChecks: ['rust-lint',],
              namedPackages: ['package/fy/cli-rust',],
            },);
            expect(decisions.find(function isRustLint(decision: CheckDecision,): boolean {
              return decision.id === 'rust-lint';
            },),).toMatchObject({
              run: true,
              packages: 'package/fy/cli-rust',
              record: 'never',
              matrix: '[{"shard":1,"shards":1}]',
            },);
          },
        },),
        it({
          name: 'fails the plan for a folder no named check can check, for names without a check, and for checks of which none can be narrowed',
          fn: async () => {
            for (const [namedChecks, namedPackages, word,] of [
              [
                [PACKAGE_TESTS_CHECK_ID,],
                ['package/or-throw/cores',],
                'package/or-throw/cores',
              ],
              [
                [],
                ['package/or-throw/core',],
                'checks input',
              ],
              [
                ['lint',],
                ['package/or-throw/core',],
                'none of the checks it names (lint)',
              ],
            ] as const) {
              /**
               Why the run was refused.
               */
              let refusal = '';
              try {
                // oxlint-disable-next-line eslint/no-await-in-loop -- each refused run is its own case
                await namedRun({
                  namedChecks,
                  namedPackages,
                },);
              }
              catch (error) {
                refusal = String(error,);
              }
              expect(refusal,).toContain(word,);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'what the check names',
      children: [
        it({
          name: 'is in the catalogue under the id and marker its record steps carry, and runs no task another check runs',
          fn: async () => {
            expect(CHECK_CATALOGUE.find(function isIt(check,): boolean {
              return check.id === PACKAGE_TESTS_CHECK_ID;
            },)
              ?.marker,).toBe(PACKAGE_TESTS_MARKER,);
            // Its unit tests are a catalogue check's, so only its type check is left to run here.
            expect(TESTABLE.tested
              .get('package/logger/core',)
              ?.unitTestTask,).toBe('',);
            expect(TESTABLE.tested
              .get('package/monorepo-task/core-exec',)
              ?.unitTestTask,).toBe('//package/monorepo-task/core-exec:test:unit',);
            /**
             Each task of the check that another check runs as well.
             */
            const twice = [...TESTABLE.tested
              .values(),].flatMap(function tasksRunTwice(target,): readonly string[] {
                return [
                  target.typeCheckTask,
                  target.unitTestTask,
                ].filter(function isRunElsewhere(task: string,): boolean {
                  return OTHER_CHECKS_TASKS.includes(task,);
                },);
              },);
            expect(twice,).toStrictEqual([],);
          },
        },),
        it({
          name: 'leaves a type check to another check only while a step of the workflow runs it, so none is run by nobody',
          fn: async () => {
            /**
             The push checks workflow, whose steps name the tasks they run.
             */
            const workflow = textOf('.github/workflows/push-checks.yml',);
            /**
             The type checks left to other checks that no line of the workflow runs.
             */
            const unrun = OTHER_CHECKS_TASKS.filter(function isUnrunTypeCheck(task: string,): boolean {
              return task.endsWith(':lint:types',) && (!workflow.split('\n',)
                .some(function isLine(line: string,): boolean {
                  return line.trim() === task;
                },));
            },);
            expect(unrun,).toStrictEqual([],);
          },
        },),
        it({
          name: 'exempts only tasks that exist and that no other check runs, each with its reason',
          fn: async () => {
            for (const exemption of PACKAGE_TEST_EXEMPTIONS) {
              /**
               The package folder the task names.
               */
              const folder = exemption.task
                .slice(
                '//'.length,
                exemption.task
                  .indexOf(':',),
                );
              expect(exemption.task,).toBe(packageUnitTestTaskOf({ folder, },),);
              expect(BUILD_FILES.get(folder,) ?? '',).toContain('name="test.unit",',);
              expect(OTHER_CHECKS_TASKS,).not.toContain(exemption.task,);
              expect(exemption.reason,).not.toBe('',);
            }
          },
        },),
      ],
    },),
    describe({
      name: legNeedsOf.name,
      children: [
        it({
          name: 'asks only for what the packages of one leg need, each once, sorted by what installs it',
          fn: async () => {
            /**
             Needs of two packages, one of which shares a tool with the other.
             */
            const needs = [
              {
                folder: 'package/one/core',
                needs: [
                  'user-manager',
                  'user-namespaces',
                  'system-node',
                  'own-control-group',
                  'hwmon',
                  'mount-proc',
                  'podman',
                  'scanner',
                  'tool:sops',
                  'tool:dprint',
                  'rust:rustfmt',
                  'apt:ffmpeg',
                  'task://package/tool/cli:build',
                  'image:registry.test/library/thing:1',
                  'lfs:package/one/core/asset/*.png',
                  'env:STATED_ABSENCE=a=b',
                ],
                reason: 'every kind',
              },
              {
                folder: 'package/two/core',
                needs: [
                  'tool:sops',
                  'tool:age',
                ],
                reason: 'a shared tool',
              },
            ];
            expect(legNeedsOf({
              folders: [
                'package/one/core',
                'package/two/core',
              ],
              needs,
            },),).toStrictEqual({
              userManager: true,
              userNamespaces: true,
              systemNode: true,
              ownControlGroup: true,
              hwmon: true,
              mountProc: true,
              podman: true,
              jdk: false,
              androidSdk: false,
              scanner: true,
              tools: [
                'age',
                'dprint',
                'sops',
              ],
              rustToolchain: true,
              rustComponents: ['rustfmt',],
              aptPackages: ['ffmpeg',],
            },);
            expect(legNeedsOf({
              folders: ['package/other/core',],
              needs,
            },),).toStrictEqual({
              userManager: false,
              userNamespaces: false,
              systemNode: false,
              ownControlGroup: false,
              hwmon: false,
              mountProc: false,
              podman: false,
              jdk: false,
              androidSdk: false,
              scanner: false,
              tools: [],
              rustToolchain: false,
              rustComponents: [],
              aptPackages: [],
            },);
            // The toolchain can be needed without a component of it.
            expect(legNeedsOf({
              folders: ['package/bare/core',],
              needs: [
                {
                  folder: 'package/bare/core',
                  needs: ['rust',],
                  reason: 'its tests build a crate',
                },
              ],
            },),).toMatchObject({
              rustToolchain: true,
              rustComponents: [],
            },);
            expect(stepsNeededBy({
              folder: 'package/one/core',
              needs,
            },),).toStrictEqual([
              {
                kind: 'task',
                target: '//package/tool/cli:build',
              },
              {
                kind: 'image',
                target: 'registry.test/library/thing:1',
              },
              {
                kind: 'lfs',
                target: 'package/one/core/asset/*.png',
              },
            ],);
            expect(environmentNeededBy({
              folder: 'package/one/core',
              needs,
            },),).toStrictEqual({ STATED_ABSENCE: 'a=b', },);
            expect(environmentNeededBy({
              folder: 'package/two/core',
              needs,
            },),).toStrictEqual({},);
          },
        },),
        it({
          name: 'refuses a variable stated without a name or a value',
          fn: async () => {
            for (const word of [
              'env:NAME',
              'env:=1',
              'env:NAME=',
            ]) {
              expect(function read() {
                return environmentNeededBy({
                  folder: 'package/one/core',
                  needs: [
                    {
                      folder: 'package/one/core',
                      needs: [word,],
                      reason: 'malformed',
                    },
                  ],
                },);
              },).toThrow('states no name and value',);
            }
          },
        },),
        it({
          name: 'states the missing git wrapper for the subagent driver alone',
          fn: async () => {
            expect(PACKAGE_TEST_RUNNER_NEEDS.flatMap(function statedVariables(entry,) {
              return Object.keys(environmentNeededBy({
                folder: entry.folder,
                needs: [entry,],
              },),)
                .map(function statement(name: string,) {
                  return `${entry.folder} ${name}`;
                },);
            },),).toStrictEqual(['package/pi-shared/subagent-driver PI_SUBAGENT_GIT_WRAPPER_ABSENT_ACKNOWLEDGED',],);
          },
        },),
        it({
          name: 'holds needs and build exceptions only for packages the check tests, each with a reason, and tasks that exist',
          fn: async () => {
            for (const entry of [
              ...PACKAGE_TEST_RUNNER_NEEDS,
              ...PACKAGE_TEST_OWN_BUILDS,
            ]) {
              expect(TESTABLE.tested
                .has(entry.folder,),).toBe(true,);
              expect(entry.reason,).not.toBe('',);
            }
            for (const entry of PACKAGE_TEST_RUNNER_NEEDS) {
              expect(legNeedsOf({
                folders: [entry.folder,],
                needs: PACKAGE_TEST_RUNNER_NEEDS,
              },),).toBeDefined();
              for (const step of stepsNeededBy({
                folder: entry.folder,
                needs: PACKAGE_TEST_RUNNER_NEEDS,
              },)) {
                if (step.kind === 'image') {
                  // The image a test starts is named in its source; an entry that pulls another one serves no test.
                  expect(readdirSync(join(
                    REPOSITORY_ROOT,
                    entry.folder,
                    'src',
                  ),)
                    .some(function namesImage(name: string,): boolean {
                      return name.endsWith('.unit.test.ts',) && textOf(`${entry.folder}/src/${name}`,)
                        .includes(`'${step.target}'`,);
                    },),).toBe(true,);
                  continue;
                }
                if (step.kind === 'lfs') {
                  // A pattern fetches files of its own package that the repository keeps in Git LFS; one that names
                  // none fetches nothing and serves no test.
                  for (const pattern of step.target
                    .split(',',)) {
                    expect(pattern.startsWith(`${entry.folder}/`,),).toBe(true,);
                    expect(lfsFilesNamedBy({ pattern, },).length,).toBeGreaterThan(0,);
                  }
                  continue;
                }
                /**
                 The task's package folder and target name.
                 */
                const [folder = '', target = '',] = step.target
                  .slice('//'.length,)
                  .split(':',);
                expect(textOf(`${folder}/BUILD`,),).toContain(`name="${target}",`,);
              }
            }
          },
        },),
      ],
    },),
    describe({
      name: packageTestsShardCountOf.name,
      children: [
        it({
          name: 'aims for the shorter time up to the shards that find a free machine, and for the longer time beyond them',
          fn: async () => {
            /**
             The work one shard of the shorter time holds.
             */
            const shortShard = PACKAGE_TESTS_SHORT_SHARD_TARGET_MILLISECONDS - PACKAGE_TESTS_SETUP_MILLISECONDS;
            /**
             The work one shard of the longer time holds.
             */
            const longShard = PACKAGE_TESTS_SHARD_TARGET_MILLISECONDS - PACKAGE_TESTS_SETUP_MILLISECONDS;
            /**
             The shards of a run whose work fills some count of shards, in items of a tenth of one each.

             @param count - how many shards the work fills

             @param shard - the work one of them holds

             @returns the shards the check chooser starts
             */
            function shardsOf({
              count,
              shard,
            }: {
              readonly count: number;
              readonly shard: number;
            },): number {
              return packageTestsShardCountOf({
                packages: 'package/a/core',
                cwd: REPOSITORY_ROOT,
                works: Array.from(
                  { length: count * 10, },
                  function workAt(
                    _value: unknown,
                    at: number,
                  ) {
                    return {
                      folder: `package/a/${String(at,)}`,
                      partIndex: 1,
                      partCount: 1,
                      files: [],
                      includesOtherWork: true,
                      milliseconds: shard / 10,
                      longestFileMilliseconds: 0,
                    };
                  },
                ),
              },);
            }
            expect(shardsOf({
              count: PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE - 1,
              shard: shortShard,
            },),).toBe(PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE - 1,);
            // Work for one more shard of the shorter time than find a machine stays at those that do.
            expect(shardsOf({
              count: PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE + 1,
              shard: shortShard,
            },),).toBe(PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE,);
            expect(shardsOf({
              count: PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE * 2,
              shard: longShard,
            },),).toBe(PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE * 2,);
          },
        },),
        it({
          name: 'starts no more shards than work items, and gives every package or part to exactly one shard',
          fn: async () => {
            expect(packageTestsShardCountOf({
              packages: 'package/a/core',
              cwd: REPOSITORY_ROOT,
            },),).toBe(1,);
            /**
             Every testable package of this checkout.
             */
            const all = [...TESTABLE.tested
              .keys(),].join(' ',);
            /**
             Every work item those packages make.
             */
            const works = packageTestWorksOfSelection({
              folders: all.split(' ',),
              cwd: REPOSITORY_ROOT,
            },);
            /**
             How many shards they need.
             */
            const total = packageTestsShardCountOf({
              packages: all,
              cwd: REPOSITORY_ROOT,
              works,
            },);
            expect(total,).toBeGreaterThan(1,);
            /**
             The work items of every shard together.
             */
            const dealt = Array.from(
              { length: total, },
              function shardAt(
                _value: unknown,
                at: number,
              ) {
                return packageTestsShardWorksOf({
                  packages: all,
                  cwd: REPOSITORY_ROOT,
                  works,
                  shard: {
                    index: at + 1,
                    total,
                  },
                },);
              },
            ).flat();
            expect(dealt.map(function keyOf(work) {
              return workKeyOf(work,);
            },)
              .toSorted(),).toStrictEqual(works.map(function keyOf(work) {
                return workKeyOf(work,);
              },)
                .toSorted(),);
            expect(packageTestsShardFoldersOf({
              packages: all,
              cwd: REPOSITORY_ROOT,
              works,
              shard: {
                index: 1,
                total,
              },
            },).every(function isAFolder(folder: string,): boolean {
              return all.split(' ',)
                .includes(folder,);
            },),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
