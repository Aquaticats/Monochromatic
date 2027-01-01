/**
 The sample profiles of the closure rule, Rust lint and Rust tests checks when one of their programs changes.
 */

import { CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER, } from './ci-push-checks-closure-package-times.data.ts';
import {
  allRunnerNeedWays,
  runnerNeedWayOf,
} from './ci-push-checks-package-tests-runner-needs.ts';
import type {
  CommitTextReader,
  CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import {
  type SampleProfile,
  UNMEASURED_SAMPLE_COST,
} from './ci-push-checks-package-tests-sample.ts';
import type { PackageTestTarget, } from './ci-push-checks-package-tests-targets.ts';
import { RUST_JOB_PREREQUISITES, } from './ci-push-checks-rust-job-prerequisites.data.ts';
import { crateLintTargetsOf, } from './ci-push-checks-rust-lint-job-targets.ts';
import { RUST_LINT_MILLISECONDS, } from './ci-push-checks-rust-lint-times.data.ts';
import { RUNS_ALONE_NEED, } from './ci-push-checks-rust-tests-leg-needs.ts';
import {
  CRATE_TEST_RUNNER_NEEDS,
  FIREFOX_NEED,
  GIT_NEED_MARK,
} from './ci-push-checks-rust-tests-runner-needs.data.ts';
import { CRATE_TEST_MILLISECONDS, } from './ci-push-checks-rust-tests-times.data.ts';
import { isRecord, } from './package-test-kinds-manifests.ts';
import { stripJsonComments, } from './rust-closure-preparation-repository.ts';
import { RUST_UBUNTU_PACKAGES, } from './rust-ubuntu-packages.ts';

/**
 The name of the file that says which closure checks need preparation before they run.
 */
const PREREQUISITE_MANIFEST_NAME = 'monochromatic-lint.prerequisites.jsonc';

/**
 The path of one prerequisite manifest and its text.
 */
type ManifestEntry = readonly [
  string,
  string,
];

/**
 The closure rule crates prepared before their check, from their prerequisite manifests at the commit under test.

 @param folders - the crate folders to read

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files' texts at one commit, when the check chooser already read them

 @returns the prepared crate folders

 @example
 ```ts
 await preparedClosureCratesOf({ folders: ['package/ide/app'], headCommit, textAt });
 ```
 */
export async function preparedClosureCratesOf({
  folders,
  headCommit,
  textAt,
  textsAt,
}: {
  readonly folders: Iterable<string>;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): Promise<ReadonlySet<string>> {
  /**
   Every manifest path, one per crate.
   */
  const paths = [...folders,].map(function manifestPathOf(folder: string,): string {
    return `${folder}/${PREREQUISITE_MANIFEST_NAME}`;
  },);
  if (textsAt !== undefined) {
    return preparedClosureFoldersOf({
      texts: await textsAt({
        commit: headCommit,
        paths,
      },),
    },);
  }
  /**
   Each manifest's path and text, read one file at a time.
   */
  const entries = await Promise.all(paths.map(async function entryOf(path: string,): Promise<ManifestEntry> {
    return [
      path,
      await textAt({
        commit: headCommit,
        path,
      },),
    ];
  },),);
  return preparedClosureFoldersOf({ texts: new Map(entries,), },);
}

/**
 The closure rule crates prepared before their check, from their prerequisite manifests' texts by path.

 @param texts - the manifest texts by path

 @returns the prepared crate folders

 @example
 ```ts
 preparedClosureFoldersOf({ texts: new Map([['package/ide/app/monochromatic-lint.prerequisites.jsonc', '{"ide-runtime-artifacts": true}']]) });
 ```
 */
export function preparedClosureFoldersOf({
  texts,
}: {
  readonly texts: ReadonlyMap<string, string>;
},): ReadonlySet<string> {
  /**
   The folders prepared before their check.
   */
  const prepared = new Set<string>();
  for (const [path, text,] of texts) {
    if (text === '') continue;
    /**
     The manifest's named prerequisites.
     */
    const manifest: unknown = JSON.parse(stripJsonComments(text,),);
    if (!isRecord(manifest,)) continue;
    if (((manifest['ide-runtime-artifacts'] === true) || (manifest['libghostty-offline-inputs'] === true))
      && path.endsWith(`/${PREREQUISITE_MANIFEST_NAME}`,)) {
      prepared.add(path.slice(
        0,
        -(PREREQUISITE_MANIFEST_NAME.length + 1),
      ),);
    }
  }
  return prepared;
}

/**
 One crate's measured time under the closure rule.

 @param folder - the crate folder

 @returns the milliseconds

 @example
 ```ts
 closureCostOf('package/logger/core');
 ```
 */
function closureCostOf(folder: string,): number {
  return CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER[folder] ?? UNMEASURED_SAMPLE_COST;
}

/**
 The closure rule sample: plain crates, Ubuntu package needs and crates prepared before the check.

 @param folders - the crate folders to choose from

 @param preparedFolders - the crates prepared before their check

 @returns the sample profile

 @example
 ```ts
 closureSampleOf({ folders: ['package/logger/core'] });
 ```
 */
export function closureSampleOf({
  folders,
  preparedFolders = new Set<string>(),
}: {
  readonly folders: Iterable<string>;
  readonly preparedFolders?: ReadonlySet<string>;
},): SampleProfile {
  return {
    allWays: [
      'plain',
      'system-packages',
      'prepared',
    ],
    candidates: folders,
    waysOf: function waysOfClosure(folder: string,): readonly string[] {
      /**
       The ways this crate fills.
       */
      const ways: string[] = [];
      if ((RUST_UBUNTU_PACKAGES[folder]
        ?.length
        ?? 0) > 0) ways.push('system-packages',);
      if (preparedFolders.has(folder,)) ways.push('prepared',);
      return ways.length === 0 ? ['plain',] : ways;
    },
    costOf: closureCostOf,
    runs: 'closure check',
    counted: 'crate',
  };
}

/**
 One crate's measured time under Clippy and rustfmt.

 @param folder - the crate folder

 @returns the milliseconds

 @example
 ```ts
 lintCostOf('package/logger/core');
 ```
 */
function lintCostOf(folder: string,): number {
  return RUST_LINT_MILLISECONDS[folder] ?? UNMEASURED_SAMPLE_COST;
}

/**
 The `BUILD` text of every crate for a caller that reads none.

 @returns an empty text, which declares no Clippy target

 @example
 ```ts
 noBuildText();
 ```
 */
function noBuildText(): string {
  return '';
}

/**
 The Rust lint sample: plain crates, Ubuntu package needs, crates with a build prerequisite and crates with a Windows
 Clippy target.

 @param folders - the crate folders to choose from

 @param buildTextOf - reads one crate's `BUILD` file, for its Clippy targets

 @returns the sample profile

 @example
 ```ts
 rustLintSampleOf({ folders: ['package/logger/core'] });
 ```
 */
export function rustLintSampleOf({
  folders,
  buildTextOf = noBuildText,
}: {
  readonly folders: Iterable<string>;
  readonly buildTextOf?: (folder: string,) => string;
},): SampleProfile {
  return {
    allWays: [
      'plain',
      'system-packages',
      'build-prerequisite',
      'windows-target',
    ],
    candidates: folders,
    waysOf: function waysOfLint(folder: string,): readonly string[] {
      /**
       The ways this crate fills.
       */
      const ways: string[] = [];
      if ((RUST_UBUNTU_PACKAGES[folder]
        ?.length
        ?? 0) > 0) ways.push('system-packages',);
      if (RUST_JOB_PREREQUISITES[folder] !== undefined) ways.push('build-prerequisite',);
      /**
       The lint targets this crate declares.
       */
      const targets = crateLintTargetsOf({
        folder,
        buildText: buildTextOf(folder,),
      },);
      /**
       Whether a task of the crate runs Clippy for Windows.
       */
      const hasWindowsTask = targets.clippyTasks
        .some(function isWindowsTask(task: string,): boolean {
          return task.endsWith(':lint:clippy:windows',);
        },);
      /**
       Whether the job runs Clippy on the crate for a Windows triple.
       */
      const hasWindowsTriple = targets.compilerTargets
        .some(function isWindowsTriple(triple: string,): boolean {
          return triple.includes('-windows-',);
        },);
      if (hasWindowsTask || hasWindowsTriple) ways.push('windows-target',);
      return ways.length === 0 ? ['plain',] : ways;
    },
    costOf: lintCostOf,
    runs: 'Rust lint check',
    counted: 'crate',
  };
}

/**
 One crate's measured time in the Rust tests job.

 @param folder - the crate folder

 @returns the milliseconds, or the cost of a crate nobody has measured

 @example
 ```ts
 crateTestCostOf('package/logger/core');
 ```
 */
function crateTestCostOf(folder: string,): number {
  return CRATE_TEST_MILLISECONDS[folder] ?? UNMEASURED_SAMPLE_COST;
}

/**
 The Rust tests sample: plain crates, crates with a window test, Ubuntu package needs, build prerequisites and each kind
 of runner need a crate names.

 @param tested - the crates the check can test

 @param needs - what crates need of the runner before their tests

 @returns the sample profile

 @example
 ```ts
 rustTestsSampleOf({ tested: new Map() });
 ```
 */
export function rustTestsSampleOf({
  tested,
  needs = CRATE_TEST_RUNNER_NEEDS,
}: {
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  readonly needs?: readonly {
    readonly folder: string;
    readonly needs: readonly string[]
  }[];
},): SampleProfile {
  return {
    allWays: [
      'plain',
      'window-test',
      'system-packages',
      'build-prerequisite',
      ...allRunnerNeedWays(),
      FIREFOX_NEED,
      'crates:',
      RUNS_ALONE_NEED,
    ],
    candidates: tested.keys(),
    waysOf: function waysOfTests(folder: string,): readonly string[] {
      /**
       The ways this crate fills.
       */
      const ways = new Set<string>();
      if ((tested.get(folder,)
        ?.windowTestTask
        ?? '') !== '') ways.add('window-test',);
      if ((RUST_UBUNTU_PACKAGES[folder]
        ?.length
        ?? 0) > 0) ways.add('system-packages',);
      if (RUST_JOB_PREREQUISITES[folder] !== undefined) ways.add('build-prerequisite',);
      for (const need of needs) {
        if (need.folder !== folder) continue;
        for (const word of need.needs) {
          // The two needs the job's steps do not share are ways of their own under their own names.
          if ((word === RUNS_ALONE_NEED) || (word === FIREFOX_NEED)) ways.add(word,);
          else if (word.startsWith('crates:',) || word.startsWith('crates-without-lock:',)) ways.add('crates:',);
          // A newer Git comes through APT, and the one crate that asks for it is the longest of all, so no sample runs it for
          // that alone; the step that installs it has tests of its own.
          else if (word.startsWith(GIT_NEED_MARK,)) ways.add(runnerNeedWayOf('apt:git',),);
          else ways.add(runnerNeedWayOf(word,),);
        }
      }
      return ways.size === 0 ? ['plain',] : [...ways,];
    },
    costOf: crateTestCostOf,
    runs: 'Rust tests',
    counted: 'crate',
  };
}
