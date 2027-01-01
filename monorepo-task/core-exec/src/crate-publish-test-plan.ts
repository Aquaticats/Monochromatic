/**
 Which Pants task the publish workflow runs to test one crate before it is uploaded or released.

 It comes from the tables of the Rust tests check of the push checks, so a crate is tested before its release the way it
 is tested after its push. `ci-push-checks-rust-tests-exemptions.data.ts` says which crates that check leaves out: one
 another check covers is tested here through that check's task, and one no hosted runner can test is published with its
 reason said out loud. What the runner needs before the tests comes from the step of that check,
 `ci-push-checks-rust-tests-prepare-runner.ts`, which the test job runs for its one crate.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.data.ts';
import { CRATE_TEST_EXEMPTIONS, } from './ci-push-checks-rust-tests-exemptions.data.ts';
import {
  crateTestTaskOf,
  type CrateTestExemption,
} from './ci-push-checks-rust-tests-targets.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';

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
