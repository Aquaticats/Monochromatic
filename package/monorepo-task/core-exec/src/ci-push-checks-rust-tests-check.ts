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
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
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
import type { JobFilesReader, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import type { TestRunSample, } from './ci-push-checks-package-tests-sample.ts';
import { sampleRustTestsCratesOf, withCrateSampleOf, } from './ci-push-checks-rust-sample.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
  type RecordState,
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
export const RUST_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = ['.cargo/', 'pants.toml', '.github/actions/rust-toolchain-setup/', 'package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',];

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
 toolsOfCrate({ folder: 'package/terminal/app', needs: CRATE_TEST_RUNNER_NEEDS }); // ['zig']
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
}: {
  readonly changed: ChangedPaths;
  readonly redPackages: readonly string[];
  readonly testable: TestableCrates;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly needs?: readonly PackageRunnerNeed[];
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
   The changed paths that matched the shared inputs of every crate's tests.
   */
  const sharedChanged = sharedPathsAmong({
    paths,
    patterns: RUST_TESTS_SHARED_INPUT_PATTERNS,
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
  return {
    all: false,
    packages: orderedFoldersOf([
      ...[
        ...reached,
        ...readersOf({
          paths,
          tested: testable.tested,
        },),
      ].filter(function isTested(folder: string,): boolean {
        return testable.tested
          .has(folder,);
      },),
      ...keptRedPackagesOf({
        redPackages,
        testable,
        graph: testable.cargoGraph,
      },),
    ],),
  };
}

//endregion Selecting the crates one range tests

//region The plan's decision for this check

/**
 The plan's decision for the Rust tests check on one run.

 The check is heavy, so a record store that cannot be read fails it without running anything.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param testable - what can be tested

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the check's decision, with its crate list when it runs

 @example
 ```ts
 await decideRustTestsCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, testable, headCommit, textAt });
 ```
 */
export async function decideRustTestsCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  testable,
  headCommit,
  textAt,
  jobFilesFrom,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly testable: TestableCrates;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly jobFilesFrom?: JobFilesReader;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: RUST_TESTS_CHECK_ID,
      words: {
        does: 'tests',
        reads: 'tests read',
        subjects: 'Rust crates',
      },
      everyPackage: function everyTestedCrate(redPackages: readonly string[],): string {
        return orderedFoldersOf([
          ...testable.tested
            .keys(),
          ...keptRedPackagesOf({
            redPackages,
            testable,
            graph: testable.cargoGraph,
          },),
        ],)
          .join(' ',);
      },
      unreadableStore: 'fails',
      select: async function selectForTests({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<PackageSelection> {
        const base = await selectTestedCrates({
          changed,
          redPackages,
          testable,
          headCommit,
          textAt,
        },);
        return await withCrateSampleOf({
          base,
          changed,
          crates: orderedFoldersOf(testable.tested.keys(),),
          checkId: RUST_TESTS_CHECK_ID,
          headCommit,
          textAt,
          runs: 'the Rust tests',
          sharedPatterns: RUST_TESTS_SHARED_INPUT_PATTERNS,
          sampleOf: function sampleOf(): TestRunSample {
            return sampleRustTestsCratesOf({ tested: testable.tested, },);
          },
          ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
        },);
      },
    },
    record,
    kind,
    requestChanged,
    changedPathsFrom,
  },);
}

//endregion The plan's decision for this check
