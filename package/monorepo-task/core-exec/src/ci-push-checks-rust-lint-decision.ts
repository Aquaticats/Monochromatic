/**
 The plan's decision for the Rust lint check: which crates a push or a request can have changed, so their Clippy and
 rustfmt targets run again, and which of them are still red. The selection itself is in
 `ci-push-checks-rust-lint-check.ts`, so each file stays under the module's line budget.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import { packageListChangesAmongShared, } from './ci-push-checks-package-list-changes.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import type { PackageSelection, } from './ci-push-checks-per-package-selection.ts';
import {
  isRustLintCrateFolder,
  RUST_LINT_CHECK_ID,
  rustLintCratesOf,
  selectRustLintCrates,
  type ToolLockReader,
} from './ci-push-checks-rust-lint-check.ts';
import { RUST_LINT_SHARED_INPUT_PATTERNS, } from './ci-push-checks-rust-lint-inputs.data.ts';
import {
  jobFilesOfRange,
  type JobFilesReader,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import { rustLintSampleOf, } from './ci-push-checks-rust-sample.ts';
import { workflowJobChangeOfRange, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import type {
  ChangedPaths,
  RecordState,
} from './ci-push-checks-types.ts';

//region The plan's decision for this check

/**
 The plan's decision for the Rust lint check on one run.

 The check is heavy, so a record store that cannot be read fails it without running anything.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files' texts at one commit in one answer, when it was given

 @param jobFilesFrom - reads the files the job runs, or nothing to keep the task folder as a shared input

 @param buildTextOf - reads one folder's `BUILD` file, for the Windows Clippy target

 @returns the check's decision, with its crate list when it runs

 @example
 ```ts
 await decideRustLintCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph, cargoFolders, headCommit, textAt });
 ```
 */
export async function decideRustLintCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
  cargoFolders,
  headCommit,
  textAt,
  textsAt,
  jobFilesFrom,
  buildTextOf,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
  readonly headCommit: string;
  readonly textAt: ToolLockReader;
  readonly textsAt?: (request: { readonly commit: string; readonly paths: readonly string[]; },) => Promise<ReadonlyMap<string, string>>;
  readonly jobFilesFrom?: JobFilesReader;
  readonly buildTextOf?: (folder: string,) => string;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: RUST_LINT_CHECK_ID,
      words: {
        does: 'lints',
        reads: 'Clippy and rustfmt read',
        subjects: 'Rust crates',
      },
      everyPackage: function everyCrate(): string {
        return rustLintCratesOf({ cargoFolders, },)
          .join(' ',);
      },
      unreadableStore: 'fails',
      isRecordedFolder: isRustLintCrateFolder,
      select: async function selectForLint({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<PackageSelection> {
        /**
         The files the job runs, when they were read.
         */
        const { jobFiles, } = await jobFilesOfRange({
          changed,
          ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
        },);
        /**
         Whether the workflow's part for this job changed, read only when the job files were read.
         */
        const workflowJob = jobFiles === undefined
          ? {}
          : await workflowJobChangeOfRange({
            changed,
            checkId: RUST_LINT_CHECK_ID,
            headCommit,
            textAt,
          },);
        /**
         The changed lists of this range, read by their entries.
         */
        const listChanges = await packageListChangesAmongShared({
          paths: [...changed.paths,],
          sharedPatterns: RUST_LINT_SHARED_INPUT_PATTERNS,
          ...(jobFiles === undefined ? {} : { jobFiles, }),
          start: changed.start,
          headCommit,
          textAt,
        },);
        return await selectRustLintCrates({
          changed,
          redPackages,
          graph,
          cargoFolders,
          headCommit,
          textAt,
          ...(textsAt === undefined ? {} : { textsAt, }),
          listChanges,
          ...(jobFiles === undefined ? {} : { jobFiles, }),
          ...workflowJob,
          sampleProfile: rustLintSampleOf({
            folders: rustLintCratesOf({ cargoFolders, },),
            ...(buildTextOf === undefined ? {} : { buildTextOf, }),
          },),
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
