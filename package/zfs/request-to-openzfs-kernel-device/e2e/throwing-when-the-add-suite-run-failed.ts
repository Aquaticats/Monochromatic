// Turning an add-suite run's failed shares and missing tests into the refusal the caller reads.

import {
  failureTextWithStandingMachines,
  standingMachineWordsOf,
  type StandingMachine,
} from './the-add-suite-standing-machines.ts';
import type {
  ArchiveOutcome,
} from './one-add-suite-guest-share.ts';
import {
  NoMachineToRentError,
} from './the-suite-could-not-rent-a-machine.ts';

/**
 The run facts the final refusal is built from: the archive outcome and the names the summary found.
 */
export type AddSuiteRunFailure = {
  /**
   The archive build's answer, carrying its error words when it failed.
   */
  readonly outcome: ArchiveOutcome;
  /**
   Tests a cut-off share never ran.
   */
  readonly neverRanNames: readonly string[];
  /**
   Tests that failed in a share or the account arm.
   */
  readonly failedNames: readonly string[];
  /**
   Mismatches between the planned tests and the result rows the logs hold, empty when every plan test has its rows.
   */
  readonly coverageProblems?: readonly string[];
  /**
   Machines the provider has not yet removed.
   */
  readonly standingMachines: readonly StandingMachine[];
  /**
   Where the combined log was written, named in every refusal.
   */
  readonly combinedLogPath: string;
};

/**
 Throw the run's refusal when a share failed or a test never ran, after naming standing machines.

 @param outcome - the archive build's answer

 @param neverRanNames - tests a cut-off share never ran

 @param failedNames - tests that failed

 @param coverageProblems - planned tests whose result rows do not match the plan

 @param standingMachines - machines the provider has not yet removed

 @param combinedLogPath - where the combined log was written

 @throws Error naming what failed, the standing machines and the combined log

 @example
 ```ts
 throwIfTheAddSuiteRunFailed({ outcome: { ok: true }, neverRanNames: [], failedNames: [], standingMachines: [], combinedLogPath: 'log' });
 ```
 */
export function throwIfTheAddSuiteRunFailed({
  outcome,
  neverRanNames,
  failedNames,
  coverageProblems,
  standingMachines,
  combinedLogPath,
}: AddSuiteRunFailure,): void {
  if (!outcome.ok) {
    if (outcome.noMachine === true)
      throw new NoMachineToRentError(`the add suite could not rent a machine for its archive: ${outcome.errorText}`,);
    /**
     The archive failure's words before standing machines are appended.
     */
    const archiveFailure = `the add suite archive build failed: ${outcome.errorText}; combined log in ${combinedLogPath}`;
    throw new Error(failureTextWithStandingMachines({
      message: archiveFailure,
      machines: standingMachines,
    },),);
  }
  if (
    (standingMachines.length > 0)
      && (neverRanNames.length === 0)
      && (failedNames.length === 0)
  ) {
    for (const machine of standingMachines)
      console.error(`zfs add suite: ${standingMachineWordsOf([machine,],)}`,);
  }
  if (neverRanNames.length > 0) {
    /**
     The never-ran names joined for the error message.
     */
    const neverRanList = neverRanNames.join(', ',);
    /**
     The cut-off failure's words before standing machines are appended.
     */
    const cutOffFailure = `the add suite was cut off by the limit and ${neverRanNames.length} tests never ran: ${neverRanList}; combined log in ${combinedLogPath}`;
    throw new Error(failureTextWithStandingMachines({
      message: cutOffFailure,
      machines: standingMachines,
    },),);
  }
  if (failedNames.length > 0) {
    /**
     The failed names joined for the error message.
     */
    const failedList = failedNames.join(', ',);
    /**
     The failed-suite error's words before standing machines are appended.
     */
    const suiteFailure = `the add suite failed ${failedNames.length} tests: ${failedList}; combined log in ${combinedLogPath}`;
    throw new Error(failureTextWithStandingMachines({
      message: suiteFailure,
      machines: standingMachines,
    },),);
  }
  if ((coverageProblems !== undefined) && (coverageProblems.length > 0)) {
    /**
     The planned-test coverage error's words before standing machines are appended.
     */
    const coverageFailure = `the add suite's ran names do not match the archive's names: ${coverageProblems.join('; ',)}; combined log in ${combinedLogPath}`;
    throw new Error(failureTextWithStandingMachines({
      message: coverageFailure,
      machines: standingMachines,
    },),);
  }
}
