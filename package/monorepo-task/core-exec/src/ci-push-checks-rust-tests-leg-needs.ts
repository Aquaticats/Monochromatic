/**
 What the crates of one shard of the Rust tests check need of the runner, and which other crates one of them reads.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  legNeedsOf,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import type { RustJobPrerequisite, } from './ci-push-checks-rust-job-prerequisites.data.ts';
import {
  CRATE_TEST_RUNNER_NEEDS,
  FIREFOX_NEED,
  GIT_NEED_MARK,
} from './ci-push-checks-rust-tests-runner-needs.data.ts';
import { systemLibrariesFor, } from './ci-push-checks-system-libraries.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import { isOlderGit, } from './git-releases-compared.ts';

/**
 The mark of a need that names another crate whose locked dependencies a crate's tests read.
 */
const CRATE_NEED_MARK = 'crates:';

/**
 The mark of a need that names a fixture crate whose dependencies a crate's tests fetch without a tracked `Cargo.lock`.
 */
const UNLOCKED_CRATE_NEED_MARK = 'crates-without-lock:';

/**
 One crate whose dependencies a crate's tests prepare before they run.
 */
export type CrateFetch = {
  /**
   The crate's folder.
   */
  readonly folder: string;
  /**
   Whether Cargo fetches its locked dependencies, or resolves the manifest's own without a lock.
   */
  readonly locked: boolean;
};

/**
 How a failed fetch names the dependencies it could not fetch.

 @param fetch - the crate and whether its fetch was locked

 @param own - the crate whose tests were being prepared

 @returns the reason's subject

 @example
 ```ts
 dependenciesSubjectOf({ fetch: { folder: 'package/a/core-rust', locked: true }, own: 'package/a/core-rust' }); // 'its locked dependencies'
 ```
 */
export function dependenciesSubjectOf({
  fetch,
  own,
}: {
  readonly fetch: CrateFetch;
  readonly own: string;
},): string {
  if (fetch.folder === own) return fetch.locked ? 'its locked dependencies' : 'its dependencies';
  return fetch.locked ? `the locked dependencies of ${fetch.folder}` : `the dependencies of ${fetch.folder}`;
}

/**
 The need that makes a crate's tests run while no other crate's tests run.
 */
export const RUNS_ALONE_NEED = 'runs-alone';

/**
 What one leg needs of the runner.
 */
export type CrateLegNeeds = {
  /**
   Whether a crate of the leg needs a lingering user manager.
   */
  readonly userManager: boolean;
  /**
   Whether one needs unprivileged user namespaces, which Ubuntu's AppArmor restricts.
   */
  readonly userNamespaces: boolean;
  /**
   Whether one needs Firefox on `PATH`.
   */
  readonly firefox: boolean;
  /**
   The oldest Git the crates' tests can be compared with, empty when none of them asks for one.
   */
  readonly git: string;
  /**
   The repository tools to install.
   */
  readonly tools: readonly string[];
  /**
   The Ubuntu packages to install.
   */
  readonly libraries: readonly string[];
};

/**
 The tool every leg needs: the runner of the tests.
 */
const TEST_RUNNER_TOOL = 'nextest';

/**
 Whether a need's word names another crate to fetch.

 @param word - one need

 @returns whether it does

 @example
 ```ts
 namesCrate('crates:package/a/core-rust'); // true
 ```
 */
function namesCrate(word: string,): boolean {
  return word.startsWith(CRATE_NEED_MARK,) || word.startsWith(UNLOCKED_CRATE_NEED_MARK,);
}

/**
 The other crates whose dependencies one crate's tests prepare, locked or without a tracked lock.

 @param folder - the crate folder

 @param needs - the needs data

 @returns their folders and whether each fetch is locked, in the data's order

 @example
 ```ts
 otherCrateFetchesNeededBy({ folder: 'package/a/core-rust', needs: CRATE_TEST_RUNNER_NEEDS });
 ```
 */
export function otherCrateFetchesNeededBy({
  folder,
  needs,
}: {
  readonly folder: string;
  readonly needs: readonly PackageRunnerNeed[];
},): readonly CrateFetch[] {
  return needs
    .filter(function isOfCrate(need: PackageRunnerNeed,): boolean {
      return need.folder === folder;
    },)
    .flatMap(function wordsOf(need: PackageRunnerNeed,): readonly string[] {
      return need.needs;
    },)
    .flatMap(function fetchOf(word: string,): readonly CrateFetch[] {
      if (word.startsWith(CRATE_NEED_MARK,)) return [{
        folder: word.slice(CRATE_NEED_MARK.length,),
        locked: true,
      },];
      if (word.startsWith(UNLOCKED_CRATE_NEED_MARK,)) return [{
        folder: word.slice(UNLOCKED_CRATE_NEED_MARK.length,),
        locked: false,
      },];
      return [];
    },);
}

/**
 Whether one crate's tests must run while no other crate's tests run.

 @param folder - the crate folder

 @param needs - the needs data

 @returns whether its entry names the runs-alone need

 @example
 ```ts
 runsAloneOf({ folder: 'package/a/core-rust', needs: CRATE_TEST_RUNNER_NEEDS });
 ```
 */
export function runsAloneOf({
  folder,
  needs,
}: {
  readonly folder: string;
  readonly needs: readonly PackageRunnerNeed[];
},): boolean {
  return needs.some(function isOfCrate(need: PackageRunnerNeed,): boolean {
    if (need.folder !== folder) return false;
    return need.needs
      .includes(RUNS_ALONE_NEED,);
  },);
}

/**
 What the crates of one leg need of the runner: the Ubuntu packages their compile needs, which are the closure check's own,
 and what their tests need beyond that.

 @param folders - the leg's crate folders

 @param needs - what tests need beyond the compile

 @returns the leg's needs, each once

 @example
 ```ts
 crateLegNeedsOf({ folders: ['package/ide/app'], needs: CRATE_TEST_RUNNER_NEEDS });
 ```
 */
export function crateLegNeedsOf({
  folders,
  needs = CRATE_TEST_RUNNER_NEEDS,
}: {
  readonly folders: readonly string[];
  readonly needs?: readonly PackageRunnerNeed[];
},): CrateLegNeeds {
  /**
   Whether a crate of the leg needs Firefox on `PATH`.
   */
  const firefox = needs
    .filter(function isOfLeg(need: PackageRunnerNeed,): boolean {
      return folders.includes(need.folder,);
    },)
    .some(function needsFirefox(need: PackageRunnerNeed,): boolean {
      return need.needs
        .includes(FIREFOX_NEED,);
    },);
  /**
   The releases of Git the leg's crates ask for.
   */
  const gitReleases = needs
    .filter(function isOfLeg(need: PackageRunnerNeed,): boolean {
      return folders.includes(need.folder,);
    },)
    .flatMap(function releasesOf(need: PackageRunnerNeed,): readonly string[] {
      return need.needs
        .filter(function namesGit(word: string,): boolean {
          return word.startsWith(GIT_NEED_MARK,);
        },)
        .map(function releaseOf(word: string,): string {
          return word.slice(GIT_NEED_MARK.length,);
        },);
    },);
  /**
   The newest of them, empty when there is none.
   */
  const git = gitReleases.reduce(
    function newer(
      newest: string,
      release: string,
    ): string {
      return isOlderGit({
        release: newest,
        than: release,
      },) ? release : newest;
    },
    '',
  );
  /**
   What the crates' tests need beyond their compile.
   */
  const testNeeds = legNeedsOf({
    folders,
    // A crate to fetch and a crate that runs alone are no needs of the job's steps: the crate loop meets them. Firefox
    // and Git are needs of the preparing step itself, so they are left out of the shared parser's kinds too.
    needs: needs.map(function withoutOwnKinds(need: PackageRunnerNeed,): PackageRunnerNeed {
      return {
        ...need,
        needs: need.needs
          .filter(function isForTheSharedParser(word: string,): boolean {
            return (!namesCrate(word,))
              && (word !== RUNS_ALONE_NEED)
              && (word !== FIREFOX_NEED)
              && (!word.startsWith(GIT_NEED_MARK,));
          },),
      };
    },),
  },);
  // The job's steps meet a user manager, user namespaces, repository tools, Ubuntu packages and the steps before a
  // crate's tests. A need of another kind would be passed over, so it is refused.
  /**
   Whether any need of the leg is one the job does not meet: the job installs the same Rust components in every leg.
   */
  const unmet = testNeeds.rustComponents
    .length
    > 0;
  if (unmet) {
    throw new Error(`the Rust tests check meets no such runner need yet: ${JSON.stringify(testNeeds,)}`,);
  }
  return {
    userManager: testNeeds.userManager,
    userNamespaces: testNeeds.userNamespaces,
    firefox,
    git,
    tools: [...new Set([
      TEST_RUNNER_TOOL,
      ...testNeeds.tools,
    ],),],
    libraries: [...new Set([
      ...systemLibrariesFor({ packages: folders, },),
      ...testNeeds.aptPackages,
    ],),],
  };
}

/**
 What one crate needs before its targets, when it is one of those that need more than every crate gets.

 @param folder - the crate folder

 @param prerequisites - what some crates need, by folder

 @returns the crate's entry, or nothing

 @example
 ```ts
 prerequisiteOf({ folder: 'package/ide/app', prerequisites: RUST_JOB_PREREQUISITES });
 ```
 */
export function prerequisiteOf({
  folder,
  prerequisites,
}: {
  readonly folder: string;
  readonly prerequisites: Readonly<Record<string, RustJobPrerequisite>>;
},): Absence<RustJobPrerequisite> {
  /**
   The entry of this folder, when the data holds one.
   */
  const entry = prerequisites[folder];
  return entry === undefined ? NOTHING_FOUND : present(entry,);
}

/**
 The time limit a crate's prerequisite gives its tasks, as the request of a runner takes it.

 @param prerequisite - the crate's prerequisite, when it has one

 @param namespaceMachine - whether a Namespace machine runs the task, where a limit for GitHub alone is left out

 @returns the limit, or nothing for the usual limit of a task

 @example
 ```ts
 limitOf({ prerequisite: NOTHING_FOUND }); // {}
 ```
 */
export function limitOf({
  prerequisite,
  namespaceMachine = false,
}: {
  readonly prerequisite: Absence<RustJobPrerequisite>;
  readonly namespaceMachine?: boolean;
},): { readonly limitMilliseconds?: number; } {
  if (!prerequisite.present) return {};
  /**
   Whether this limit applies only without a Namespace machine.
   */
  const githubOnly = prerequisite.value
    .onlyWithoutNamespace
    === true;
  if (namespaceMachine && githubOnly) return {};
  return { limitMilliseconds: prerequisite.value
    .limitMilliseconds, };
}

/**
 The tasks a crate's prerequisite names, none in a job that builds the crate on the runner itself.

 @param prerequisite - the crate's prerequisite, when it has one

 @param job - the job this runs in, empty outside GitHub

 @returns the tasks in order

 @example
 ```ts
 prerequisiteTasksOf({ prerequisite: NOTHING_FOUND, job: 'rust-tests' }); // []
 ```
 */
export function prerequisiteTasksOf({
  prerequisite,
  job,
}: {
  readonly prerequisite: Absence<RustJobPrerequisite>;
  readonly job: string;
},): readonly string[] {
  if (!prerequisite.present) return [];
  /**
   What the prerequisite says of its tasks.
   */
  const {
    hostBuildJobs = [],
    tasks,
  } = prerequisite.value;
  return hostBuildJobs.includes(job,) ? [] : tasks;
}
