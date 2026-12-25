/**
 What the crates of one shard of the Rust tests check need of the runner, and which other crates one of them reads.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  legNeedsOf,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import { CRATE_TEST_RUNNER_NEEDS, } from './ci-push-checks-rust-tests-runner-needs.data.ts';
import { systemLibrariesFor, } from './ci-push-checks-system-libraries.ts';

/**
 The mark of a need that names another crate whose locked dependencies a crate's tests read.
 */
const CRATE_NEED_MARK = 'crates:';

/**
 What one leg needs of the runner.
 */
export type CrateLegNeeds = {
  /**
   Whether a crate of the leg needs a lingering user manager.
   */
  readonly userManager: boolean;
  /**
   Whether a crate of the leg needs unprivileged user namespaces, which Ubuntu's AppArmor restricts.
   */
  readonly userNamespaces: boolean;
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
  return word.startsWith(CRATE_NEED_MARK,);
}

/**
 The other crates whose locked dependencies one crate's tests read.

 @param folder - the crate folder

 @param needs - the needs data

 @returns their folders, in the data's order

 @example
 ```ts
 otherCratesNeededBy({ folder: 'package/a/core-rust', needs: CRATE_TEST_RUNNER_NEEDS });
 ```
 */
export function otherCratesNeededBy({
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
    .flatMap(function wordsOf(need: PackageRunnerNeed,): readonly string[] {
      return need.needs;
    },)
    .filter(namesCrate,)
    .map(function folderOf(word: string,): string {
      return word.slice(CRATE_NEED_MARK.length,);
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
 crateLegNeedsOf({ folders: ['package/terminal/app'], needs: CRATE_TEST_RUNNER_NEEDS });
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
   What the crates' tests need beyond their compile.
   */
  const testNeeds = legNeedsOf({
    folders,
    // A crate to fetch is no need of the job's steps: the crate loop meets it.
    needs: needs.map(function withoutCrates(need: PackageRunnerNeed,): PackageRunnerNeed {
      return {
        ...need,
        needs: need.needs
          .filter(function isForTheJob(word: string,): boolean {
            return !namesCrate(word,);
          },),
      };
    },),
  },);
  // The job's steps meet a user manager, the namespace setting, repository tools, Ubuntu packages and the steps before a
  // crate's tests. A need of another kind would be passed over, so it is refused.
  /**
   Whether any need of the leg is one the job does not meet: the history, or a component of the Rust toolchain, which the
   job's toolchain step names itself.
   */
  const unmet = testNeeds.history || (testNeeds.rustComponents
    .length
    > 0);
  if (unmet) {
    throw new Error(`the Rust tests check meets no such runner need yet: ${JSON.stringify(testNeeds,)}`,);
  }
  return {
    userManager: testNeeds.userManager,
    userNamespaces: testNeeds.userNamespaces,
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
