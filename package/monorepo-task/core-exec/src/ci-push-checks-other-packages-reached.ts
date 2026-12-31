/**
 The packages beyond the changed ones that each test check selects for a branch, by the check chooser's own selection.

 A change to a shared configuration selects every package of a check, so that check's list says nothing useful and is
 left out of the line: the landing note names only other packages a change reaches, not every package a shared input
 selects.

 @module
 */

import {
  changedRangeFromMainOf,
} from './ci-push-checks-changed-branch.ts';
import {
  CHECK_CATALOGUE,
} from './ci-push-checks-catalogue.ts';
import {
  planOf,
} from './ci-push-checks-chooser.ts';
import {
  packageInputsOf,
} from './ci-push-checks-chooser-package-inputs.ts';
import {
  commitOf,
} from './ci-push-checks-git.ts';
import {
  cargoFoldersOf,
  manifestsOf,
} from './ci-push-checks-manifest-reads.ts';
import {
  manifestGraphOf,
} from './ci-push-checks-manifests.ts';
import {
  changedFoldersOf,
} from './ci-push-checks-per-package-selection.ts';
import {
  changedPathsReader,
} from './ci-push-checks-run.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type CheckDecision,
  type ProgramRequest,
  type ProgramRun,
  type ProgramRunner,
  type PushCheck,
  type RecordState,
} from './ci-push-checks-types.ts';
import {
  run,
} from './land-a-branch-running-a-program.ts';

//region The checks and the line's shape

/**
 The checks that test packages or crates, in the order a command names them.
 */
const TEST_CHECK_IDS: readonly string[] = [
  'rust-tests',
  'package-tests',
  'browser-tests',
  'windows-firewall-tests',
  'windows-crate-tests',
];

/**
 The packages one test check reached beyond the packages the branch changed.
 */
export type ReachedPackages = {
  /**
   The check's id.
   */
  readonly check: string;
  /**
   The package folders it selected beyond the changed ones, ordered.
   */
  readonly packages: readonly string[];
};

/**
 What the package-by-package checks read of one commit.
 */
type PackageInputsOfCheck = Awaited<ReturnType<typeof packageInputsOf>>;

/**
 The checks of {@link TEST_CHECK_IDS} from the catalogue.

 @returns each check, in the named order

 @example
 ```ts
 testChecks();
 ```
 */
function testChecks(): readonly PushCheck[] {
  return TEST_CHECK_IDS.map(function checkOf(id: string,) {
    return CHECK_CATALOGUE.find(function isCheck(check,) {
      return check.id === id;
    },);
  },)
    .filter(function isFound(check,): check is PushCheck {
      return check !== undefined;
    },);
}

/**
 The record state a branch check reads, which ignores the record store because it reuses no recorded pass.

 @returns the absent record

 @example
 ```ts
 noRecord();
 ```
 */
function noRecord(): RecordState {
  return { kind: 'absent', };
}

/**
 Runs one program the check chooser reads through, in one worktree.

 @param worktree - the worktree every Git read runs in

 @param environment - the environment every program gets

 @returns the runner

 @example
 ```ts
 runnerIn({ worktree: '/r', environment: process.env });
 ```
 */
function runnerIn({
  worktree,
  environment,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
},): ProgramRunner {
  return async function runIn(request: ProgramRequest,): Promise<ProgramRun> {
    /**
     What the program answered.
     */
    const answer = await run({
      program: request.program,
      args: request.args,
      cwd: worktree,
      environment,
      ...(request.input === undefined ? {} : { input: request.input, }),
    },);
    return {
      code: answer.exitStatus,
      stdout: answer.stdout,
      stderr: answer.stderr,
    };
  };
}

/**
 The folders one test check can test, or nothing for a check whose packages are not one set.

 @param check - the check's id

 @param inputs - what the package-by-package checks read

 @returns every folder the check can test, or nothing

 @example
 ```ts
 everyTestableFoldersOf({ check: 'package-tests', inputs });
 ```
 */
function everyTestableFoldersOf({
  check,
  inputs,
}: {
  readonly check: string;
  readonly inputs: PackageInputsOfCheck;
},): Absence<readonly string[]> {
  if (check === 'package-tests') {
    /**
     What the package tests check can test.
     */
    const { testablePackages, } = inputs;
    /**
     The tested packages of the package tests check.
     */
    const { tested, } = testablePackages;
    return present([...tested.keys(),],);
  }
  if (check === 'rust-tests') {
    /**
     What the Rust tests check can test.
     */
    const { testableCrates, } = inputs;
    /**
     The tested crates of the Rust tests check.
     */
    const { tested, } = testableCrates;
    return present([...tested.keys(),],);
  }
  if (check === 'browser-tests') {
    /**
     What the browser tests check can test.
     */
    const { browserSuites, } = inputs;
    /**
     The tested suites of the browser tests check.
     */
    const { tested, } = browserSuites;
    return present([...tested.keys(),],);
  }
  return NOTHING_FOUND;
}

/**
 Whether one check selected every package it can test after a shared configuration change.

 @param decision - the check's decision

 @param selected - the folders the check selected

 @param inputs - what the package-by-package checks read

 @returns whether every package was selected for a shared configuration

 @example
 ```ts
 isEverySelection({ decision, selected: ['package/a/core'], inputs });
 ```
 */
function isEverySelection({
  decision,
  selected,
  inputs,
}: {
  readonly decision: CheckDecision;
  readonly selected: readonly string[];
  readonly inputs: PackageInputsOfCheck;
},): boolean {
  /**
   The check's reason line.
   */
  const { reason, } = decision;
  if (!reason.includes('every ',)) return false;
  /**
   Every folder the check can test, when it tests one set of packages.
   */
  const every = everyTestableFoldersOf({
    check: decision.id,
    inputs,
  },);
  if (!every.present) return false;
  /**
   Every testable folder.
   */
  const folders = every.value;
  /**
   The selected folders, for a lookup by each testable folder.
   */
  const selectedSet = new Set(selected,);
  if (selectedSet.size !== folders.length) return false;
  for (const folder of folders) {
    if (!selectedSet.has(folder,)) return false;
  }
  return true;
}

//endregion The checks and the line's shape

//region Reading a branch with the check chooser

/**
 The packages beyond the changed ones that each test check selects for a branch, by the check chooser's own selection.

 @param worktree - the branch's worktree

 @param environment - the environment every program gets

 @returns each check that reached other packages, with its package folders

 @example
 ```ts
 await otherPackagesReachedOf({ worktree: '/r', environment: process.env });
 ```
 */
export async function otherPackagesReachedOf({
  worktree,
  environment,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<readonly ReachedPackages[]> {
  /**
   The program runner every Git read goes through.
   */
  const runner = runnerIn({
    worktree,
    environment,
  },);
  /**
   The branch's head commit.
   */
  const head = await commitOf({
    runner,
    revision: 'HEAD',
  },);
  if (!head.present) throw new Error('HEAD is no commit, so the branch changes cannot be read',);
  /**
   The branch's changes from its merge base with main.
   */
  const changed = await changedRangeFromMainOf({
    runner,
    headCommit: head.value,
  },);
  /**
   The package folders the branch's changed paths sit in.
   */
  const changedFolders = new Set(changedFoldersOf(changed.paths,),);
  /**
   Every manifest of the commit under test.
   */
  const manifests = await manifestsOf({
    commit: head.value,
    runner,
    cwd: worktree,
  },);
  /**
   The dependency graph of those manifests.
   */
  const graph = manifestGraphOf(manifests,);
  /**
   What the package-by-package checks read of this commit beside its manifests.
   */
  const inputs = await packageInputsOf({
    commit: head.value,
    runner,
    namedChecks: '',
    manifests,
    cwd: worktree,
  },);
  /**
   Each check's decision for the branch's changed range.
   */
  const decisions = await planOf({
    kind: 'dispatch',
    headCommit: head.value,
    baseCommit: '',
    changedFrom: changed.start,
    dayStart: '',
    checks: testChecks(),
    graph,
    cargoFolders: cargoFoldersOf(manifests,),
    recordOf: noRecord,
    changedPathsFrom: changedPathsReader({
      runner,
      headCommit: head.value,
    },),
    ...inputs,
  },);
  return decisions
    .filter(function ran(decision,) {
      return decision.run;
    },)
    .map(function packagesOf(decision,): ReachedPackages {
      /**
       The folders the check selected.
       */
      const selected = (decision.packages ?? '')
        .split(' ',)
        .filter(function hasText(folder: string,): boolean {
          return folder !== '';
        },);
      /**
       The folders the check selected beyond the changed ones.
       */
      const packages = selected
        .filter(function isOther(folder: string,): boolean {
          return !changedFolders.has(folder,);
        },)
        .toSorted(function byFolder(
          left: string,
          right: string,
        ): number {
          return left.localeCompare(right,);
        },);
      return {
        check: decision.id,
        packages: isEverySelection({
          decision,
          selected,
          inputs,
        },)
          ? []
          : packages,
      };
    },)
    .filter(function reachedAny({ packages }: ReachedPackages,): boolean {
      /**
       The first package the check reached, when it reached any.
       */
      const [first,] = packages;
      return first !== undefined;
    },);
}

//endregion Reading a branch with the check chooser
