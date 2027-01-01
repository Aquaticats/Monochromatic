/**
 What the Rust tests check brings to the shared per-package decision: which paths every crate's tests read, how a change of
 the tool lock reaches only some crates, and which crates a push can have changed.

 @module
 */

import {
  TOOL_LOCK_PATH,
  toolLockChangesOf,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';
import {
  graphWithTaskEdges,
  type CommitTextReader,
} from './ci-push-checks-package-tests-check.ts';
import {
  keptRedPackagesOf,
  readersOf,
} from './ci-push-checks-package-tests-readers.ts';
import {
  changedFoldersOf,
  orderedFoldersOf,
  sharedPathsAmong,
  withDependentsOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  namedListOf,
  sharedInputsChangedOf,
} from './ci-push-checks-reason-lists.ts';
import { toolLockChangeMovesRows, } from './ci-push-checks-tool-lock-rows.ts';
import { ignoredPathsOfRange, } from './ci-push-checks-ignored-range-changes.ts';
import { CRATE_TEST_RUNNER_NEEDS, } from './ci-push-checks-rust-tests-runner-needs.data.ts';
import type { TestableCrates, } from './ci-push-checks-rust-tests-targets.ts';
import {
  sharedPatternsWithJobFiles,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  changedJobFilesOf,
  selectionWithSampleOf,
  type SampleProfile,
} from './ci-push-checks-package-tests-sample.ts';
import {
  packageListChangesAmongShared,
} from './ci-push-checks-package-list-changes.ts';
import { rustTestsSampleOf, } from './ci-push-checks-rust-sample.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The id of the Rust tests check in the catalogue.
 */
export const RUST_TESTS_CHECK_ID = 'rust-tests';

/**
 The files whose change selects every crate: Cargo's repository settings and the settings of the program that starts the
 tests. A lint or format setting changes no test.
 */
export const RUST_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = [
  '.cargo/',
  'pants.toml',
  '.github/actions/rust-toolchain-setup/',
  'package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',
];

/**
 What the job runs without a program of its own importing it: the `cargo-nextest` its search path finds first, and the
 configuration that one hands on. A change tests the sample, as a change to an imported program does.
 */
const JOB_FILES_FOUND_ON_THE_SEARCH_PATH: readonly string[] = [
  'package/monorepo-task/core-exec/src/cargo-nextest-wrapper.ts',
  'package/monorepo-task/core-exec/src/cargo-nextest-wrapper-ends-a-hanging-test.toml',
];

/**
 The tool lock's rows every crate's tests run with: the compiler, the test runner and the program that starts them.
 */
const TOOLS_EVERY_CRATE_RUNS_WITH: readonly string[] = [
  'rust',
  'cargo-nextest',
  'pants',
];

/**
 The mark before a tool's name in a crate's runner needs.
 */
const TOOL_NEED = 'tool:';

//endregion Constants

//region What a change of the tool lock reaches

/**
 The names of the lock's tools one crate's tests need beside the ones every crate runs with.

 @param folder - the crate folder

 @param needs - the runner needs data

 @returns each tool name

 @example
 ```ts
 toolsOfCrate({ folder: 'package/search-shadow/cli', needs: CRATE_TEST_RUNNER_NEEDS }); // ['ripgrep']
 ```
 */
function toolsOfCrate({
  folder,
  needs,
}: {
  readonly folder: string;
  readonly needs: readonly PackageRunnerNeed[];
},): readonly string[] {
  return needs
    .filter(function isOfCrate(need: PackageRunnerNeed,): boolean {
      return need.folder === folder;
    },)
    .flatMap(function needsOfCrate(need: PackageRunnerNeed,): readonly string[] {
      return need.needs;
    },)
    .filter(function isTool(need: string,): boolean {
      return need.startsWith(TOOL_NEED,);
    },)
    .map(function nameOfTool(need: string,): string {
      return need.slice(TOOL_NEED.length,);
    },);
}

/**
 What a change of the tool lock reaches: every crate, or the crates that name a tool that moved, and why when the
 compiler or a program every crate's tests run with moved.

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param crates - the tested crate folders

 @param needs - the runner needs data

 @returns whether every crate is selected, why, and the folders whose own tools moved

 @example
 ```ts
 await toolLockImpactOf({ start, headCommit, textAt, crates, needs: CRATE_TEST_RUNNER_NEEDS });
 ```
 */
async function toolLockImpactOf({
  start,
  headCommit,
  textAt,
  crates,
  needs,
}: {
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly crates: readonly string[];
  readonly needs: readonly PackageRunnerNeed[];
},): Promise<
  | {
    readonly all: true;
    readonly reason: string;
    readonly folders: readonly string[];
  }
    | {
      readonly all: false;
      readonly folders: readonly string[];
    }
  > {
  /**
   The lock at each end of the range.
   */
  const [before, after,] = await Promise.all([
    textAt({
      commit: start,
      path: TOOL_LOCK_PATH,
    },),
    textAt({
      commit: headCommit,
      path: TOOL_LOCK_PATH,
    },),
  ],);
  /**
   What the range's change of the lock did to the rows every crate's tests run with.
   */
  const everyCrateRows = toolLockChangesOf({
    before,
    after,
    names: TOOLS_EVERY_CRATE_RUNS_WITH,
  },);
  if (toolLockChangeMovesRows(everyCrateRows,)) return {
    all: true,
    folders: [],
    reason: everyCrateRows.readable
      ? `${TOOL_LOCK_PATH} changed the row(s) ${namedListOf(everyCrateRows.rows)} every crate's tests run with, so it tests every crate`
      : `${TOOL_LOCK_PATH} could not be read as a tool lock, so it tests every crate`,
  };
  return {
    all: false,
    folders: crates.filter(function namesAMovedTool(folder: string,): boolean {
      /**
       The tools this crate names.
       */
      const names = toolsOfCrate({
        folder,
        needs,
      },);
      return (names.length > 0) && toolLockChangeMovesRows(toolLockChangesOf({
        before,
        after,
        names,
      },),);
    },),
  };
}

//endregion What a change of the tool lock reaches

//region Selecting the crates one range tests

/**
 The crates one range tests: the changed ones, every crate that depends on one of those through `path =` entries, every
 crate whose test declares it reads a changed path or runs a changed package's task first, those a moved tool reaches, and
 the red ones.

 @param changed - the check's range, or `start: whole-tree` for every crate

 @param redPackages - crates the last record said were red

 @param testable - what can be tested

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param needs - the runner needs data

 @param jobFiles - the files the job runs, when they were read

 @param workflowJobChanged - whether the workflow's part for this job changed

 @param sampleProfile - the check's sample profile

 @returns every crate, or the selected crate folders ordered

 @example
 ```ts
 await selectTestedCrates({ changed, redPackages: [], testable, headCommit, textAt });
 ```
 */
export async function selectTestedCrates({
  changed,
  redPackages,
  testable,
  headCommit,
  textAt,
  needs = CRATE_TEST_RUNNER_NEEDS,
  jobFiles,
  workflowJobChanged,
  sampleProfile,
}: {
  readonly changed: ChangedPaths;
  readonly redPackages: readonly string[];
  readonly testable: TestableCrates;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly needs?: readonly PackageRunnerNeed[];
  readonly jobFiles?: readonly string[];
  readonly workflowJobChanged?: boolean;
  readonly sampleProfile?: SampleProfile;
},): Promise<PackageSelection> {
  if (changed.start === WHOLE_TREE_START) {
    return {
      all: true,
      packages: [],
    };
  }
  /**
   The changed paths this check ignores, version-only manifests and changelogs.
   */
  const ignored = await ignoredPathsOfRange({
    changed,
    headCommit,
    textAt,
  },);
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,].filter(function isRead(path: string,): boolean {
    return !ignored.has(path,);
  },);
  /**
   The inputs that select every crate.
   */
  const shared = sharedPatternsWithJobFiles({
    patterns: RUST_TESTS_SHARED_INPUT_PATTERNS,
    ...(jobFiles === undefined ? {} : { jobFiles, }),
    includeJobFiles: false,
  },);
  /**
   The changed lists of this range, read by their entries.
   */
  const listChanges = await packageListChangesAmongShared({
    paths,
    sharedPatterns: shared,
    ...(jobFiles === undefined ? {} : { jobFiles, }),
    start: changed.start,
    headCommit,
    textAt,
  },);
  /**
   The changed paths that matched the shared inputs of every crate's tests.
   */
  const sharedChanged = sharedPathsAmong({
    paths,
    patterns: shared,
  },)
    .filter(function isStillShared(path: string,): boolean {
      return !listChanges.readPaths
        .has(path,);
    },);
  if (sharedChanged.length > 0) {
    return {
      all: true,
      packages: [],
      reason: `${sharedInputsChangedOf(sharedChanged)}, so it tests every crate`,
    };
  }
  /**
   What a change of the tool lock reaches, when the range changed it.
   */
  const tools = paths.includes(TOOL_LOCK_PATH,)
    ? await toolLockImpactOf({
      start: changed.start,
      headCommit,
      textAt,
      crates: [...testable.tested
        .keys(),],
      needs,
    },)
    : {
      all: false,
      folders: [],
    } as const;
  if (tools.all) {
    return {
      all: true,
      packages: [],
      reason: tools.reason,
    };
  }
  /**
   Every folder a change reaches through the crate graph and the tasks the test targets run first.
   */
  const reached = withDependentsOf({
    folders: [
      ...changedFoldersOf(paths,),
      ...tools.folders,
    ],
    graph: graphWithTaskEdges({
      graph: testable.cargoGraph,
      tested: testable.tested,
    },),
  },);
  /**
   The crates selected before the sample.
   */
  const selected = orderedFoldersOf([
    ...[
      ...reached,
      ...readersOf({
        paths,
        tested: testable.tested,
      },),
      ...listChanges.listed,
    ].filter(function isTested(folder: string,): boolean {
      return testable.tested
        .has(folder,);
    },),
    ...keptRedPackagesOf({
      redPackages,
      testable,
      graph: testable.cargoGraph,
    },),
  ],);
  /**
   The changed job files that are no list read by its entries.
   */
  const changedJobFiles = changedJobFilesOf({
    paths,
    ...(jobFiles === undefined ? {} : { jobFiles: [
      ...jobFiles,
      ...JOB_FILES_FOUND_ON_THE_SEARCH_PATH,
    ], }),
    ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
  },)
    .filter(function isNoList(path: string,): boolean {
      return !listChanges.readPaths
        .has(path,);
    },);
  return selectionWithSampleOf({
    reachedPackages: selected,
    changedJobFiles,
    profile: sampleProfile ?? rustTestsSampleOf({
      tested: testable.tested,
      needs,
    },),
  },);
}

//endregion Selecting the crates one range tests
