/**
 How the publish workflow tests one crate before it is uploaded or released: the Pants task that runs its tests on a
 hosted runner and what the runner needs before it.

 Both come from the tables of the Rust tests check of the push checks, so a crate is tested before its release the way it
 is tested after its push. `ci-push-checks-rust-tests-exemptions.data.ts` says which crates that check leaves out: one
 another check covers is tested here through that check's task, and one no hosted runner can test is published with its
 reason said out loud. `ci-push-checks-rust-tests-runner-needs.data.ts` and `rust-ubuntu-packages.ts` say what each
 crate needs of the runner.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.data.ts';
import {
  legNeedsOf,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import { CRATE_TEST_EXEMPTIONS, } from './ci-push-checks-rust-tests-exemptions.data.ts';
import { CRATE_TEST_RUNNER_NEEDS, } from './ci-push-checks-rust-tests-runner-needs.data.ts';
import {
  crateTestTaskOf,
  type CrateTestExemption,
} from './ci-push-checks-rust-tests-targets.ts';
import { systemLibrariesFor, } from './ci-push-checks-system-libraries.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';

/**
 The tool every crate's tests are run with.
 */
const TEST_RUNNER_TOOL = 'nextest';

/**
 Whether a crate's tests run before its release, and through which task, or why they cannot.
 */
export type CratePublishTest = TestedByTask | NotTestable;

/**
 A crate whose tests run before its release.
 */
type TestedByTask = {
  readonly runs: true;
  /**
   The Pants task reference that runs the crate's tests on a hosted runner.
   */
  readonly task: string;
};

/**
 A crate no hosted runner can test.
 */
type NotTestable = {
  readonly runs: false;
  /**
   Why no hosted runner can run its tests.
   */
  readonly reason: string;
};

/**
 What the runner needs before one crate's tests start.
 */
export type CratePublishRunnerNeeds = {
  /**
   Whether the tests need a lingering systemd user manager.
   */
  readonly userManager: boolean;
  /**
   Whether the tests need unprivileged user namespaces.
   */
  readonly userNamespaces: boolean;
  /**
   The repository tools to install, the test runner among them.
   */
  readonly tools: readonly string[];
  /**
   The Ubuntu packages to install.
   */
  readonly libraries: readonly string[];
};

/**
 Which task tests a crate before its release, read from the Rust tests check's exemptions.

 @param folder - the crate folder

 @param exemptions - the crate test tasks the Rust tests check leaves out

 @param checks - the push checks, one of which covers an exempted task that names it

 @returns the task, or why no hosted runner can test the crate

 @throws When an exemption names a check that does not exist or runs no task

 @example
 ```ts
 cratePublishTestOf({ folder: 'package/jsonc-edit/core-rust' }); // { runs: true, task: '//package/jsonc-edit/core-rust:test' }
 ```
 */
export function cratePublishTestOf({
  folder,
  exemptions = CRATE_TEST_EXEMPTIONS,
  checks = CHECK_CATALOGUE,
}: {
  readonly folder: string;
  readonly exemptions?: readonly CrateTestExemption[];
  readonly checks?: readonly PushCheck[];
},): CratePublishTest {
  /**
   The crate's own test task.
   */
  const task = crateTestTaskOf({ folder, },);
  /**
   The entry that leaves the task out of the Rust tests check, when one does.
   */
  const exemption = exemptions.find(function isOfTask(entry,) {
    return entry.task === task;
  },);
  if (exemption === undefined) return {
    runs: true,
    task,
  };
  if (exemption.coveredBy === undefined) return {
    runs: false,
    reason: exemption.reason,
  };
  /**
   The check that runs the same tests under another task name.
   */
  const covering = checks.find(function isNamed(check,) {
    return check.id === exemption.coveredBy;
  },);
  if (covering?.task === undefined) throw new Error(
    `the exemption of ${task} says the check ${exemption.coveredBy} runs its tests, and no check of that name runs a task`,
  );
  return {
    runs: true,
    task: covering.task,
  };
}

/**
 What the runner needs before one crate's tests start: what its compile needs, what the crate's entry of the publish
 registry compiles against, and what its tests need beyond both.

 @param folder - the crate folder

 @param systemPackages - the Ubuntu packages the crate's registry entry names for its publish compile

 @param needs - what tests need beyond the compile

 @returns the needs, each once

 @throws When a need is one the publish workflow's test job does not meet

 @example
 ```ts
 cratePublishRunnerNeedsOf({ folder: 'package/cargo-shadow/cli', systemPackages: [] });
 ```
 */
export function cratePublishRunnerNeedsOf({
  folder,
  systemPackages,
  needs = CRATE_TEST_RUNNER_NEEDS,
}: {
  readonly folder: string;
  readonly systemPackages: readonly string[];
  readonly needs?: readonly PackageRunnerNeed[];
},): CratePublishRunnerNeeds {
  /**
   What the crate's tests need beyond their compile.
   */
  const testNeeds = legNeedsOf({
    folders: [folder,],
    needs,
  },);
  // A need the job's steps do not meet would be passed over, and the tests would fail for a reason nothing names.
  /**
   The tools of the lock and the Rust components the needs name, neither of which the job installs.
   */
  const unmetNames = [
    ...testNeeds.lockedTools,
    ...testNeeds.rustComponents,
  ];
  if (testNeeds.history || (unmetNames.length
    > 0)) throw new Error(`the publish workflow's test job meets no such runner need yet: ${JSON.stringify(testNeeds,)}`,);
  return {
    userManager: testNeeds.userManager,
    userNamespaces: testNeeds.userNamespaces,
    tools: [...new Set([
      TEST_RUNNER_TOOL,
      ...testNeeds.tools,
    ],),],
    libraries: [...new Set([
      ...systemLibrariesFor({ packages: [folder,], },),
      ...systemPackages,
      ...testNeeds.aptPackages,
    ],),],
  };
}
