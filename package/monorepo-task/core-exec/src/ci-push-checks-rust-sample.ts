/**
 The crate samples of the closure rule, Rust lint and Rust tests checks when one of their programs changes.
 */

import { closurePackageMillisecondsOf, } from './ci-push-checks-closure-package-times.ts';
import { jobFilesOfRange, type JobFilesReader, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import { packageListChangesAmongShared, } from './ci-push-checks-package-list-changes.ts';
import { orderedFoldersOf, type PackageSelection, } from './ci-push-checks-per-package-selection.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import { allRunnerNeedWays, runnerNeedWayOf, } from './ci-push-checks-package-tests-runner-needs.ts';
import {
  changedJobFilesOf,
  sampleWaysOf,
  selectionWithSampleOf,
  type TestRunSample,
} from './ci-push-checks-package-tests-sample.ts';
import type { PackageTestTarget, } from './ci-push-checks-package-tests-targets.ts';
import { RUST_JOB_PREREQUISITES, } from './ci-push-checks-rust-job-prerequisites.data.ts';
import { crateLintTargetsOf, } from './ci-push-checks-rust-lint-job-targets.ts';
import { rustLintMillisecondsOf, } from './ci-push-checks-rust-lint-shards.ts';
import { CRATE_TEST_RUNNER_NEEDS, } from './ci-push-checks-rust-tests-runner-needs.data.ts';
import { crateTestMillisecondsOf, } from './ci-push-checks-rust-tests-shards.ts';
import { WHOLE_TREE_START, type ChangedPaths, } from './ci-push-checks-types.ts';
import { workflowJobChangeOfRange, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import { RUST_UBUNTU_PACKAGES, } from './rust-ubuntu-packages.ts';

/** The closure rule sample: plain crates, Ubuntu packages and crates prepared before the check. */
export function sampleClosureCratesOf({
  folders,
  preparedFolders = new Set<string>(),
  millisecondsOf = function millisecondsOfClosure(folder: string,): number {
    return closurePackageMillisecondsOf({ folder, },);
  },
}: {
  readonly folders: Iterable<string>;
  readonly preparedFolders?: ReadonlySet<string>;
  readonly millisecondsOf?: (folder: string,) => number;
},): TestRunSample {
  return sampleWaysOf({
    folders,
    allWays: ['plain', 'system-packages', 'prepared',],
    waysOf: function waysOfClosure(folder: string,): readonly string[] {
      const ways: string[] = [];
      if ((RUST_UBUNTU_PACKAGES[folder]?.length ?? 0) > 0) ways.push('system-packages',);
      if (preparedFolders.has(folder,)) ways.push('prepared',);
      return ways.length === 0 ? ['plain',] : ways;
    },
    millisecondsOf,
  },);
}

/** The Rust lint sample: plain crates, Ubuntu packages, a build prerequisite and a Windows Clippy target. */
export function sampleRustLintCratesOf({
  folders,
  buildTextOf = function noBuild() {
    return '';
  },
  millisecondsOf = function millisecondsOfLint(folder: string,): number {
    return rustLintMillisecondsOf({ folder, },);
  },
}: {
  readonly folders: Iterable<string>;
  readonly buildTextOf?: (folder: string,) => string;
  readonly millisecondsOf?: (folder: string,) => number;
},): TestRunSample {
  return sampleWaysOf({
    folders,
    allWays: ['plain', 'system-packages', 'build-prerequisite', 'windows-target',],
    waysOf: function waysOfLint(folder: string,): readonly string[] {
      const ways: string[] = [];
      if ((RUST_UBUNTU_PACKAGES[folder]?.length ?? 0) > 0) ways.push('system-packages',);
      if (RUST_JOB_PREREQUISITES[folder] !== undefined) ways.push('build-prerequisite',);
      const targets = crateLintTargetsOf({ folder, buildText: buildTextOf(folder,), },);
      if (targets.compilerTargets.some((triple,) => triple.includes('-windows-',),)
        || targets.clippyTasks.some((task,) => task.endsWith(':lint:clippy:windows',),)) ways.push('windows-target',);
      return ways.length === 0 ? ['plain',] : ways;
    },
    millisecondsOf,
  },);
}

/** The Rust tests sample: plain crates, window tests, Ubuntu packages, a build prerequisite and each runner need kind. */
export function sampleRustTestsCratesOf({
  tested,
  needs = CRATE_TEST_RUNNER_NEEDS,
  millisecondsOf = crateTestMillisecondsOf,
}: {
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  readonly needs?: readonly { readonly folder: string; readonly needs: readonly string[] }[];
  readonly millisecondsOf?: (folder: string,) => number;
},): TestRunSample {
  return sampleWaysOf({
    folders: tested.keys(),
    allWays: ['plain', 'window-test', 'system-packages', 'build-prerequisite', ...allRunnerNeedWays(), 'crates:',],
    waysOf: function waysOfTests(folder: string,): readonly string[] {
      const ways = new Set<string>();
      if ((tested.get(folder,)?.windowTestTask ?? '') !== '') ways.add('window-test',);
      if ((RUST_UBUNTU_PACKAGES[folder]?.length ?? 0) > 0) ways.add('system-packages',);
      if (RUST_JOB_PREREQUISITES[folder] !== undefined) ways.add('build-prerequisite',);
      for (const need of needs) {
        if (need.folder !== folder) continue;
        for (const word of need.needs) ways.add(word.startsWith('crates:',) ? 'crates:' : runnerNeedWayOf(word,),);
      }
      return ways.size === 0 ? ['plain',] : ways;
    },
    millisecondsOf,
  },);
}

/** The closure rule crates prepared before their check, read from their prerequisite manifests. */
export async function preparedClosureCratesOf({
  folders,
  headCommit,
  textAt,
}: {
  readonly folders: Iterable<string>;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<ReadonlySet<string>> {
  const texts = await Promise.all([...folders,].map(async function textOf(folder: string,): Promise<readonly [
    string,
    string,
  ]> {
    return [folder, await textAt({ commit: headCommit, path: `${folder}/monochromatic-lint.prerequisites.jsonc`, },),];
  },),);
  return new Set(texts
    .filter(([, text,],) => /"(?:ide-runtime-artifacts|libghostty-offline-inputs)"\s*:\s*true/.test(text,),)
    .map(([folder,],) => folder,),);
}

/** Adds the changed lists, the changed job files' sample and the note to one check's selection. */
export async function withCrateSampleOf({
  base,
  changed,
  crates,
  checkId,
  jobFilesFrom,
  sampleOf,
  runs,
  sharedPatterns,
  headCommit,
  textAt,
}: {
  readonly base: PackageSelection;
  readonly changed: ChangedPaths;
  readonly crates: readonly string[];
  readonly checkId: string;
  readonly jobFilesFrom?: JobFilesReader;
  readonly sampleOf: () => TestRunSample;
  readonly runs: string;
  readonly sharedPatterns: readonly string[];
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageSelection> {
  if (base.all || (changed.start === WHOLE_TREE_START)) return base;
  const jobFiles = (await jobFilesOfRange({
    changed,
    ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
  },)).jobFiles ?? [];
  const lists = await packageListChangesAmongShared({
    paths: [...changed.paths,],
    sharedPatterns: [...sharedPatterns, ...jobFiles,],
    start: changed.start,
    headCommit,
    textAt,
  },);
  const changedJobFiles = changedJobFilesOf({
    paths: [...changed.paths,],
    jobFiles,
    ...(jobFilesFrom === undefined
      ? { workflowJobChanged: false, }
      : await workflowJobChangeOfRange({ changed, checkId, headCommit, textAt, },)),
  },).filter((path,) => !lists.readPaths.has(path,),);
  const crateSet = new Set(crates,);
  const beforeSample = orderedFoldersOf([
    ...base.packages,
    ...lists.listed.filter((folder,) => crateSet.has(folder,),),
  ],);
  if ((changedJobFiles.length === 0) && (beforeSample.length === base.packages.length)) return base;
  if (changedJobFiles.length === 0) return { all: false, packages: beforeSample, };
  return {
    all: false,
    ...selectionWithSampleOf({
      reachedPackages: beforeSample,
      changedJobFiles,
      sample: sampleOf(),
      runs,
      counted: 'crate',
    },),
  };
}
