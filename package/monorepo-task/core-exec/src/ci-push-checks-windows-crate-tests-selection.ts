/**
 Which crates one Windows crate-test check runs on Windows, and the plan's decision for that check.

 A push tests the crates it can have changed: a crate whose own files changed, a crate that depends through Cargo on a
 folder whose files changed, every crate when the job itself changed, and the crates that were red at the last run that
 looked at them. The dependencies are read from the `Cargo.toml` files alone: a crate's `package.json` names what its
 README videos are recorded with, and no test reads that. Each check gives its crates as a list, so a third crate is one
 line of `ci-push-checks-windows-crate-tests-groups.data.ts`.

 @module
 */

import {
  cargoDependenciesOf,
  cargoFolderOf,
} from './ci-push-checks-manifests.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import {
  orderedFoldersOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import { jobChangeOf, } from './ci-push-checks-windows-crate-tests-job-inputs.ts';
import type { WindowsCrateTestGroup, } from './ci-push-checks-windows-crate-tests-groups.data.ts';
import { ignoredPathsOfRange, } from './ci-push-checks-ignored-range-changes.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import { CRATE_TEST_EXTRA_READS, } from './ci-push-checks-rust-tests-extra-reads.data.ts';
import {
  PUSH_CHECKS_WORKFLOW_PATH,
  workflowJobChangeOfRange,
} from './ci-push-checks-what-a-workflow-change-reaches.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The folders inside a crate that no test reads: documents, the README's pictures and videos, and licence texts.

 `assets/`, with an s, is not among them: a crate compiles its icon in from there.
 */
const FOLDERS_NO_TEST_READS: readonly string[] = [
  'doc/',
  'screenshot/',
  'asset/',
  'LICENSES/',
];

/**
 The files of a crate folder that belong to other tools than Cargo: the task runner and the TypeScript of the videos.
 */
const FILES_NO_TEST_READS: ReadonlySet<string> = new Set([
  'BUILD',
  'package.json',
  'tsconfig.json',
],);

/**
 The folders of a crate that Cargo and nextest read only when that crate itself is tested, never for a crate that depends
 on it: its integration tests, benches, examples and nextest settings.
 */
const FOLDERS_OF_ITS_OWN_TESTS: readonly string[] = [
  'tests/',
  'benches/',
  'examples/',
  '.config/',
];

//endregion Constants

//region The crates and what each reads

/**
 Whether one changed path is a file that a test of a crate built from a folder reads.

 @param path - repository-relative changed path

 @param folder - the folder

 @returns whether the path is under the folder or one of the extra files its tests read, and is no document and no
   file of another tool

 @example
 ```ts
 isCrateTestInputPath({ path: 'package/a/core/src/lib.rs', folder: 'package/a/core' }); // true
 isCrateTestInputPath({ path: 'package/a/core/README.md', folder: 'package/a/core' }); // false
 ```
 */
export function isCrateTestInputPath({
  path,
  folder,
}: {
  readonly path: string;
  readonly folder: string;
},): boolean {
  if (anyPathMatches({
    path,
    patterns: CRATE_TEST_EXTRA_READS[folder] ?? [],
  },)) return true;
  if (!path.startsWith(`${folder}/`,)) return false;
  /**
   The path from the folder.
   */
  const inside = path.slice(folder.length + 1,);
  if (inside.endsWith('.md',)) return false;
  if (FOLDERS_NO_TEST_READS.some(function isUnder(unread: string,): boolean {
    return inside.startsWith(unread,);
  },)) return false;
  return !FILES_NO_TEST_READS.has(inside,);
}

/**
 Whether one path of a folder is read only when the folder's own crate is tested.

 @param path - repository-relative path under the folder

 @param folder - the folder

 @returns whether a crate that depends on the folder never reads the path

 @example
 ```ts
 isOwnTestsPath({ path: 'package/a/core/tests/one.rs', folder: 'package/a/core' }); // true
 ```
 */
function isOwnTestsPath({
  path,
  folder,
}: {
  readonly path: string;
  readonly folder: string;
},): boolean {
  return FOLDERS_OF_ITS_OWN_TESTS.some(function isUnder(own: string,): boolean {
    return path.startsWith(`${folder}/${own}`,);
  },);
}

/**
 One crate folder and every folder its `Cargo.toml` reaches through `path` dependencies, followed to the end.

 @param folder - the crate

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the crate first, then what it depends on

 @example
 ```ts
 await cargoClosureOf({ folder: 'package/windows-firewall/command-app', headCommit, textAt });
 ```
 */
export async function cargoClosureOf({
  folder,
  headCommit,
  textAt,
}: {
  readonly folder: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<readonly string[]> {
  /**
   The folders reached so far.
   */
  const reached = new Set([folder,],);
  /**
   The folders whose manifest is still to be read.
   */
  const pending = [folder,];
  /* oxlint-disable eslint/no-await-in-loop -- each manifest says which one is read next. */
  while (pending.length > 0) {
    /**
     The folder whose manifest is read now.
     */
    const current = pending.pop() ?? '';
    for (const entry of cargoDependenciesOf({
      text: await textAt({
        commit: headCommit,
        path: `${current}/Cargo.toml`,
      },),
    },)) {
      /**
       The folder this dependency names, or nothing outside the package folders.
       */
      const dependency = cargoFolderOf({
        from: current,
        entry,
      },);
      if ((dependency === '') || reached.has(dependency,)) continue;
      reached.add(dependency,);
      pending.push(dependency,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return [...reached,];
}

//endregion The crates and what each reads

//region Selecting and deciding

/**
 The crates one range tests.

 @param checkId - the check's id in the catalogue

 @param changed - the check's range, or `start: whole-tree` for every crate

 @param redPackages - crates the last record said were red

 @param crates - every crate the check tests

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns every crate, or the selected crate folders ordered

 @example
 ```ts
 await selectWindowsCrateTests({ checkId: 'windows-firewall-tests', changed, redPackages: [], crates, headCommit, textAt });
 ```
 */
export async function selectWindowsCrateTests({
  checkId,
  changed,
  redPackages,
  crates,
  headCommit,
  textAt,
}: {
  readonly checkId: string;
  readonly changed: ChangedPaths;
  readonly redPackages: readonly string[];
  readonly crates: readonly string[];
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageSelection> {
  if (changed.start === WHOLE_TREE_START) return {
    all: true,
    packages: [],
  };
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
   Why the job itself changed, when it did.
   */
  const jobChange = await jobChangeOf({
    paths,
    start: changed.start,
    headCommit,
    textAt,
  },);
  if (jobChange.present) return {
    all: true,
    packages: [],
    reason: `${jobChange.value}, so it tests every crate`,
  };
  /**
   Whether the workflow changed the job's own part.
   */
  const workflowChange = await workflowJobChangeOfRange({
    changed,
    checkId,
    headCommit,
    textAt,
  },);
  if (workflowChange.workflowJobChanged === true) return {
    all: true,
    packages: [],
    reason: `shared input ${PUSH_CHECKS_WORKFLOW_PATH} changed the job's own part, so it tests every crate`,
  };
  /**
   Each crate that reads a changed file, itself or through what it depends on, and an empty string for the others.
   */
  const reached = await Promise.all(crates.map(async function reachedOrNot(crate: string,): Promise<string> {
    /**
     The folders this crate is built from.
     */
    const closure = await cargoClosureOf({
      folder: crate,
      headCommit,
      textAt,
    },);
    return closure.some(function holdsAChange(folder: string,): boolean {
      return paths.some(function isInput(path: string,): boolean {
        return isCrateTestInputPath({
          path,
          folder,
        },) && ((folder === crate) || (!isOwnTestsPath({
          path,
          folder,
        },)));
      },);
    },)
      ? crate
      : '';
  },),);
  return {
    all: false,
    packages: orderedFoldersOf([
      ...reached.filter(function isReached(crate: string,): boolean {
        return crate !== '';
      },),
      ...redPackages.filter(function isStillThere(crate: string,): boolean {
        return crates.includes(crate,);
      },),
    ],),
  };
}

/**
 The plan's decision for one Windows crate-test check on one run.

 The daily run starts nothing here: every change that can reach a crate starts the check on its own push, red crates stay
 selected until they pass, and a second run would cost Windows minutes to say the same.

 @param group - the check and its crates

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the check's decision, with its crate list when it runs

 @example
 ```ts
 await decideWindowsCrateTestsCheck({ group, record, kind: 'push-main', requestChanged, changedPathsFrom, headCommit, textAt });
 ```
 */
export async function decideWindowsCrateTestsCheck({
  group,
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  headCommit,
  textAt,
}: {
  readonly group: WindowsCrateTestGroup;
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageDecision> {
  if (kind === 'schedule') return {
    id: group.id,
    run: false,
    start: WHOLE_TREE_START,
    reason: 'a push starts it when it can have changed a crate, so the daily run does not run it again',
    record: 'never',
    packages: '',
    fail: false,
  };
  /**
   Every crate the check tests, ordered.
   */
  const crates = orderedFoldersOf(group.crates,);
  return await decidePackageCheck({
    check: {
      id: group.id,
      words: group.words,
      everyPackage: function everyCrate(): string {
        return crates.join(' ',);
      },
      unreadableStore: 'fails',
      select: async function selectForWindows({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<PackageSelection> {
        return await selectWindowsCrateTests({
          checkId: group.id,
          changed,
          redPackages,
          crates,
          headCommit,
          textAt,
        },);
      },
    },
    record,
    kind,
    requestChanged,
    changedPathsFrom,
  },);
}

//endregion Selecting and deciding
