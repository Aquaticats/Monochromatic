/**
 Which crates of `package/windows-firewall` one run tests on Windows, and the plan's decision for that check.

 A push tests the crates it can have changed: a crate whose own files changed, a crate that depends through Cargo on a
 folder whose files changed, every crate when the job itself changed, and the crates that were red at the last run that
 looked at them. The dependencies are read from the `Cargo.toml` files alone: a crate's `package.json` names what its
 README videos are recorded with, and no test reads that.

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
import { jobChangeOf, } from './ci-push-checks-windows-firewall-job-inputs.ts';
import { ignoredPathsOfRange, } from './ci-push-checks-ignored-range-changes.ts';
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
 The id of the Windows firewall tests check in the catalogue.
 */
export const WINDOWS_FIREWALL_CHECK_ID = 'windows-firewall-tests';

/**
 The folder whose crates the check tests.
 */
export const WINDOWS_FIREWALL_FOLDER = 'package/windows-firewall/';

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
 Every crate folder the check tests, ordered.

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @returns the crates of the Windows firewall

 @example
 ```ts
 windowsFirewallCratesOf({ cargoFolders: new Set(['package/windows-firewall/command-app']) });
 ```
 */
export function windowsFirewallCratesOf({
  cargoFolders,
}: {
  readonly cargoFolders: ReadonlySet<string>;
},): readonly string[] {
  return orderedFoldersOf([...cargoFolders,].filter(function isCrate(folder: string,): boolean {
    return folder.startsWith(WINDOWS_FIREWALL_FOLDER,);
  },),);
}

/**
 Whether one changed path is a file of a folder that a test of a crate built from it can read.

 @param path - repository-relative changed path

 @param folder - the folder

 @returns whether the path is under the folder and is no document and no file of another tool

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

 @param changed - the check's range, or `start: whole-tree` for every crate

 @param redPackages - crates the last record said were red

 @param crates - every crate the check tests

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns every crate, or the selected crate folders ordered

 @example
 ```ts
 await selectWindowsFirewallCrates({ changed, redPackages: [], crates, headCommit, textAt });
 ```
 */
export async function selectWindowsFirewallCrates({
  changed,
  redPackages,
  crates,
  headCommit,
  textAt,
}: {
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
    checkId: WINDOWS_FIREWALL_CHECK_ID,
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
 The plan's decision for the Windows firewall tests check on one run.

 The daily run starts nothing here: every change that can reach a crate starts the check on its own push, red crates stay
 selected until they pass, and a second run would cost Windows minutes to say the same.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param cargoFolders - every folder that holds a crate

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the check's decision, with its crate list when it runs

 @example
 ```ts
 await decideWindowsFirewallCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, cargoFolders, headCommit, textAt });
 ```
 */
export async function decideWindowsFirewallCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  cargoFolders,
  headCommit,
  textAt,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly cargoFolders: ReadonlySet<string>;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageDecision> {
  if (kind === 'schedule') return {
    id: WINDOWS_FIREWALL_CHECK_ID,
    run: false,
    start: WHOLE_TREE_START,
    reason: 'a push starts it when it can have changed a crate, so the daily run does not run it again',
    record: 'never',
    packages: '',
    fail: false,
  };
  /**
   Every crate the check tests.
   */
  const crates = windowsFirewallCratesOf({ cargoFolders, },);
  return await decidePackageCheck({
    check: {
      id: WINDOWS_FIREWALL_CHECK_ID,
      words: {
        does: 'tests',
        reads: 'tests on Windows read',
        subjects: 'Windows firewall crates',
      },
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
        return await selectWindowsFirewallCrates({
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
