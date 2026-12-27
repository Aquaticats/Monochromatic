/**
 The plan's answers that are not one check's coverage: the checks that decide package by package, and the checks a manual
 run does not name.

 @module
 */

import {
  BROWSER_TESTS_CHECK_ID,
  decideBrowserTestsCheck,
} from './ci-push-checks-browser-tests-check.ts';
import { browserTestsShardMatrixOf, } from './ci-push-checks-browser-tests-shards.ts';
import { decideClosureRustCheck, } from './ci-push-checks-closure-check-decision.ts';
import { CLOSURE_RUST_CHECK_ID, } from './ci-push-checks-closure-record-state.ts';
import { closureShardMatrixOf, } from './ci-push-checks-closure-shards.ts';
import {
  CONTAINER_TESTS_CHECK_ID,
  decideContainerTestsCheck,
  namedContainerTestsDecisionOf,
} from './ci-push-checks-container-tests-check.ts';
import { containerTestsShardMatrixOf, } from './ci-push-checks-container-tests-shards.ts';
import type { TestableContainerTasks, } from './ci-push-checks-container-tests-targets.ts';
import {
  decideFuzzCheck,
  FUZZ_CHECK_ID,
  namedFuzzTasksDecisionOf,
} from './ci-push-checks-fuzz-check.ts';
import { fuzzTasksShardMatrixOf, } from './ci-push-checks-fuzz-shards.ts';
import {
  decideGuardInspectionsCheck,
  GUARD_INSPECTIONS_CHECK_ID,
} from './ci-push-checks-guard-inspections.ts';
import { guardInspectionsShardMatrixOf, } from './ci-push-checks-guard-inspections-shards.ts';
import type { TestableFuzzTasks, } from './ci-push-checks-fuzz-targets.ts';
import { decideOxlintCheck, } from './ci-push-checks-oxlint-check-decision.ts';
import { OXLINT_PACKAGES_CHECK_ID, } from './ci-push-checks-oxlint-record-state.ts';
import { oxlintShardMatrixOf, } from './ci-push-checks-oxlint-shards.ts';
import {
  decidePackageTestsCheck,
  PACKAGE_TESTS_CHECK_ID,
  type CommitTextReader,
  type CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import { packageTestsShardMatrixOf, } from './ci-push-checks-package-tests-shards.ts';
import { RUST_LINT_CHECK_ID, } from './ci-push-checks-rust-lint-check.ts';
import { decideRustLintCheck, } from './ci-push-checks-rust-lint-decision.ts';
import { rustLintShardMatrixOf, } from './ci-push-checks-rust-lint-shards.ts';
import { RUST_TESTS_CHECK_ID, } from './ci-push-checks-rust-tests-check.ts';
import { decideRustTestsCheck, } from './ci-push-checks-rust-tests-decision.ts';
import { rustTestsShardMatrixOf, } from './ci-push-checks-rust-tests-shards.ts';
import type { TestableCrates, } from './ci-push-checks-rust-tests-targets.ts';
import type {
  SampleProfile,
  TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import {
  decideWindowsFirewallCheck,
  WINDOWS_FIREWALL_CHECK_ID,
} from './ci-push-checks-windows-firewall-selection.ts';
import type { RunKind, } from './ci-push-checks-decision.ts';
import type { JobFilesReader, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { RootBuildImpactReader, } from './ci-push-checks-what-a-root-build-change-reaches.ts';
import type { PackagePlanner, } from './ci-push-checks-package-planner.ts';
import type { PackageDecision, } from './ci-push-checks-per-package-decision.ts';
import { oneShardMatrix, } from './ci-push-checks-per-package-shards.ts';
import { STATE_MERGE_OF_CHECK, } from './ci-push-checks-per-package-state-checks.ts';
import {
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
  type Absence,
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
  type RecordState,
} from './ci-push-checks-types.ts';

/**
 The decision of a check a manual run did not name, which starts nothing and records nothing.

 A check that runs packages in shards still gets one placeholder shard, because GitHub refuses an empty matrix before the
 job's condition can skip it.

 @param check - the check the run did not name

 @returns its decision

 @example
 ```ts
 unnamedDecisionOf(check);
 ```
 */
export function unnamedDecisionOf(check: PushCheck,): CheckDecision {
  /**
   Whether the check runs its packages in shards.
   */
  const sharded = STATE_MERGE_OF_CHECK.has(check.id,);
  return {
    id: check.id,
    run: false,
    start: WHOLE_TREE_START,
    reason: 'the manual run names other checks',
    record: 'never',
    fail: false,
    ...(sharded
      ? {
        packages: '',
        matrix: oneShardMatrix(),
      }
      : {}),
  };
}

/**
 The planner of one check that decides package by package, or nothing for a check that decides as one.

 @param id - the check's id

 @param record - what the store answered for this check

 @param kind - the kind of run

 @param requestChanged - the range of a request's cumulative comparison, or no range when it has no base

 @param rangeAt - reads one anchor commit's range, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param cargoFolders - every folder that holds a crate

 @param testable - what the package tests check can test

 @param browserSuites - the packages that hold browser tests

 @param lintedFolders - the folders whose `BUILD` file declares an Oxlint task, or nothing when they were not read

 @param crates - what the Rust tests check can test

 @param containerTasks - what the container tests check can run

 @param fuzzTasks - what the fuzz check can run

 @param namedCases - the guard case names a manual run gave, or nothing

 @param isNamed - whether a manual run names this check

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param rootImpactReaders - for each check that reads the root `BUILD` by its content, by its id

 @param jobFilesReaders - for each check that took all of the task folder as a shared input, by its id

 @returns the planner, or nothing

 @example
 ```ts
 packagePlannerOf({ id: 'oxlint-packages', record, kind, requestChanged, rangeAt, graph, cargoFolders, testable, browserSuites, crates, headCommit, textAt });
 ```
 */
export function packagePlannerOf({
  id,
  record,
  kind,
  requestChanged,
  rangeAt,
  graph,
  cargoFolders,
  testable,
  browserSuites,
  lintedFolders,
  crates,
  containerTasks,
  fuzzTasks,
  namedCases,
  isNamed,
  headCommit,
  textAt,
  textsAt,
  rootImpactReaders,
  jobFilesReaders,
  buildTextOf,
  oxlintSample,
}: {
  readonly id: string;
  readonly record: RecordState;
  readonly kind: RunKind;
  readonly requestChanged: ChangedPaths;
  readonly rangeAt: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
  readonly testable: TestablePackages;
  readonly browserSuites: TestablePackages;
  readonly lintedFolders?: ReadonlySet<string>;
  readonly crates: TestableCrates;
  readonly containerTasks: TestableContainerTasks;
  readonly fuzzTasks: TestableFuzzTasks;
  readonly namedCases?: readonly string[];
  readonly isNamed: boolean;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
  readonly rootImpactReaders?: ReadonlyMap<string, RootBuildImpactReader>;
  readonly jobFilesReaders?: ReadonlyMap<string, JobFilesReader>;
  readonly buildTextOf?: (folder: string,) => string;
  readonly oxlintSample?: SampleProfile;
},): Absence<PackagePlanner> {
  /**
   This check's reader of the root `BUILD`, when it reads that file by its content.
   */
  const rootReader = rootImpactReaders?.get(id,);
  /**
   It as each decision takes it.
   */
  const rootImpact = rootReader === undefined ? {} : { rootImpactFrom: rootReader, };
  /**
   This check's reader of the files its job runs, when all of the task folder was a shared input of it.
   */
  const jobReader = jobFilesReaders?.get(id,);
  /**
   It as each decision takes it.
   */
  const jobFiles = jobReader === undefined ? {} : { jobFilesFrom: jobReader, };
  /**
   What every per-package decision reads of this run.
   */
  const run = {
    record,
    kind,
    requestChanged,
    changedPathsFrom: rangeAt,
    graph,
  } as const;
  if (id === OXLINT_PACKAGES_CHECK_ID) {
    return present({
      decision: async function decideLint(): Promise<PackageDecision> {
        return await decideOxlintCheck({
          ...run,
          ...rootImpact,
          ...jobFiles,
          headCommit,
          textAt,
          ...(textsAt === undefined ? {} : { textsAt, }),
          ...(lintedFolders === undefined
            ? {}
            : {
              lintable: {
                ...(oxlintSample === undefined ? {} : { sample: oxlintSample, }),
                linted: lintedFolders,
                present: new Set([
                  ...testable.present,
                  ...graph.folderOfName
                    .values(),
                ],),
              },
            }),
        },);
      },
      matrixOf: oxlintShardMatrixOf,
    },);
  }
  if (id === CLOSURE_RUST_CHECK_ID) {
    return present({
      decision: async function decideClosure(): Promise<PackageDecision> {
        return await decideClosureRustCheck({
          ...run,
          ...rootImpact,
          ...jobFiles,
          cargoFolders,
          headCommit,
          textAt,
          ...(textsAt === undefined ? {} : { textsAt, }),
        },);
      },
      matrixOf: closureShardMatrixOf,
    },);
  }
  if (id === PACKAGE_TESTS_CHECK_ID) {
    return present({
      decision: async function decideTests(): Promise<PackageDecision> {
        return await decidePackageTestsCheck({
          ...run,
          ...rootImpact,
          testable,
          headCommit,
          textAt,
          ...(textsAt === undefined ? {} : { textsAt, }),
        },);
      },
      matrixOf: packageTestsShardMatrixOf,
    },);
  }
  if (id === BROWSER_TESTS_CHECK_ID) {
    return present({
      decision: async function decideBrowserTests(): Promise<PackageDecision> {
        return await decideBrowserTestsCheck({
          ...run,
          ...rootImpact,
          ...jobFiles,
          suites: browserSuites,
          headCommit,
          textAt,
        },);
      },
      matrixOf: browserTestsShardMatrixOf,
    },);
  }
  if (id === RUST_LINT_CHECK_ID) {
    return present({
      decision: async function decideLintOfRust(): Promise<PackageDecision> {
        return await decideRustLintCheck({
          ...run,
          ...jobFiles,
          cargoFolders,
          headCommit,
          textAt,
          ...(buildTextOf === undefined ? {} : { buildTextOf, }),
        },);
      },
      matrixOf: rustLintShardMatrixOf,
    },);
  }
  if (id === WINDOWS_FIREWALL_CHECK_ID) {
    return present({
      decision: async function decideWindows(): Promise<PackageDecision> {
        return await decideWindowsFirewallCheck({
          ...run,
          cargoFolders,
          headCommit,
          textAt,
        },);
      },
      matrixOf: oneShardMatrix,
    },);
  }
  if (id === RUST_TESTS_CHECK_ID) {
    return present({
      decision: async function decideCrateTests(): Promise<PackageDecision> {
        return await decideRustTestsCheck({
          ...run,
          ...jobFiles,
          testable: crates,
          headCommit,
          textAt,
        },);
      },
      matrixOf: rustTestsShardMatrixOf,
    },);
  }
  if (id === CONTAINER_TESTS_CHECK_ID) {
    return present({
      decision: async function decideContainerTasks(): Promise<PackageDecision> {
        return await decideContainerTestsCheck({
          ...run,
          isNamed,
          testable: containerTasks,
          headCommit,
          textAt,
        },);
      },
      matrixOf: containerTestsShardMatrixOf,
      namedDecision: function decideNamedContainerTasks({ named, }: { readonly named: readonly string[]; },): PackageDecision {
        return namedContainerTestsDecisionOf({
          named,
          testable: containerTasks,
        },);
      },
    },);
  }
  if (id === GUARD_INSPECTIONS_CHECK_ID) {
    return present({
      decision: async function decideGuardCases(): Promise<PackageDecision> {
        return await decideGuardInspectionsCheck({
          ...run,
          isNamed,
          ...(namedCases === undefined ? {} : { namedCases, }),
          headCommit,
          textAt,
          ...(textsAt === undefined ? {} : { textsAt, }),
        },);
      },
      matrixOf: guardInspectionsShardMatrixOf,
    },);
  }
  if (id === FUZZ_CHECK_ID) {
    return present({
      decision: async function decideFuzzTasks(): Promise<PackageDecision> {
        return await decideFuzzCheck({
          ...run,
          isNamed,
          testable: fuzzTasks,
          headCommit,
          textAt,
        },);
      },
      matrixOf: fuzzTasksShardMatrixOf,
      namedDecision: function decideNamedFuzzTasks({ named, }: { readonly named: readonly string[]; },): PackageDecision {
        return namedFuzzTasksDecisionOf({
          named,
          testable: fuzzTasks,
        },);
      },
    },);
  }
  return NOTHING_FOUND;
}
