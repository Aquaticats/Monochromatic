// Holding the claims that a rented whole suite gives every plan share its own guest and its own plan-index log.
//
// What:  runs the suite against the stand-in `mvm` for the whole manual plan, the joined-modules word, the
//        include-joined flag, a repeat count, a missing result row and a short repeat, and reads its calls and logs.
// Why a stand-in: a real guest costs a rented machine and minutes; no claim about real `mvm` rests on this file.

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  ADD_ONLY_LIST_JSON,
  ADD_TEST,
  guestCreateNamesOf,
  JOINED_TEST,
  LIBRARY_TEST,
  resultNamesOfShareLog,
  runSuiteInStandIn,
  SAMPLE_LIST_JSON,
  type SuiteWorldAnswer,
} from './fixture.the-rented-add-suite-world.ts';
import {
  ACCOUNT_TEST_NAME,
} from './the-add-suite-share-plan.ts';
import {
  REMOVAL_LINEAGE_ARM_SHARE_LOG_FOLDER,
} from './the-add-suite-selected-modules.ts';
import {
  shareLogFolderOf,
} from './the-add-suite-rented-shares.ts';
import {
  resultNamesOfLog,
} from './the-add-suite-result-rows.ts';
import type {
  GuestShare,
} from './one-add-suite-guest-share.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 The number of shares the whole sample plan has with the joined modules turned on.
 */
const WHOLE_JOINED_PLAN_SHARE_COUNT = 4;

/**
 Milliseconds the stand-in archive build sleeps, longer than the three-second listing poll in
 `waiting-for-the-archive-machine.ts`, so the suite sees the archive machine while its build still runs and takes
 the prewarmed path on an idle machine as it does on a busy one.
 */
const HELD_ARCHIVE_BUILD_MS = 10_000;

//endregion Constants

//region Reading one share's log

/**
 Whether every assigned test of one share has a result row in the share's own log.

 @param answer - the stand-in suite run

 @param share - the share whose log is read

 @returns whether every assigned test produced a row
 */
async function shareLogHasAssignedRows({
  answer,
  share,
}: {
  readonly answer: SuiteWorldAnswer;
  readonly share: GuestShare;
},): Promise<boolean> {
  /**
   The test names this share's plan-index log produced rows for.
   */
  const logNames = await resultNamesOfShareLog({
    answer,
    share,
  },);
  /**
   This share's assigned tests, the account share's own test being its one test.
   */
  const assigned = share.accountOnly ? [ACCOUNT_TEST_NAME,] : share.names;
  return assigned.every(function namesTest(name: string,): boolean {
    return logNames.includes(name,);
  },);
}

/**
 Whether every share of one run left its own log in its plan-index folder, its account log or its library copy.

 @param answer - the stand-in suite run

 @returns whether every share's log holds its assigned tests
 */
async function allShareLogsHeld(answer: SuiteWorldAnswer,): Promise<boolean> {
  return (await Promise.all(answer.shares
    .map(async function logOf(share: GuestShare,): Promise<boolean> {
    /**
     Whether this share's plan-index log has its assigned tests.
     */
      const hasRows = await shareLogHasAssignedRows({
        answer,
        share,
      },);
      if (share.accountOnly) {
      /**
       The account log beside its suite log.
       */
        const accountText = await readFile(
          join(
            answer.logs,
            shareLogFolderOf(share,),
            'step10-account.log',
          ),
          'utf8',
        );
        return hasRows
          && resultNamesOfLog(accountText,)
            .includes(ACCOUNT_TEST_NAME,);
      }
      if (share.libraryShare) {
      /**
       The library artifact folder's copy of the log.
       */
        const moduleText = await readFile(
          join(
            answer.logs,
            REMOVAL_LINEAGE_ARM_SHARE_LOG_FOLDER,
            'step10-suite.log',
          ),
          'utf8',
        );
        return hasRows
          && resultNamesOfLog(moduleText,)
            .includes(LIBRARY_TEST,);
      }
      return hasRows;
    },),)
  ).every(Boolean,);
}

//endregion Reading one share's log

//region Counting the plan shares' guests

/**
 The guest create names of one run that are plan shares, leaving out prewarmed guests the plan did not use.

 @param run - the stand-in suite run

 @returns one create name per create of a plan share's guest
 */
function planShareCreatesOf(run: SuiteWorldAnswer,): readonly string[] {
  /**
   The names the plan's shares asked for.
   */
  const shareNames = new Set(
    run
      .shares
      .map(function nameOf(share: GuestShare,): string {
        return share.name;
      },),
  );
  return guestCreateNamesOf(run.calls,)
    .filter(function isPlanShare(name: string,): boolean {
      return shareNames.has(name,);
    },);
}

//endregion Counting the plan shares' guests

//region The suite claims

/**
 Hold the claims that the rented whole suite runs every plan share on its own guest and logs it at its plan index.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteRentedSuiteClaims({ folder });
 ```
 */
export async function holdTheAddSuiteRentedSuiteClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The full manual suite run against the stand-in.
   */
  const manualRun = await runSuiteInStandIn({
    folder,
    name: 'suite-manual-world',
    listJson: SAMPLE_LIST_JSON,
    controls: {
      'run-commit-sleep-ms': String(HELD_ARCHIVE_BUILD_MS,),
    },
  },);
  /**
   The guest names the manual run asked for that are its plan shares.
   */
  const manualGuestNames = planShareCreatesOf(manualRun,);
  /**
   Every guest create name the manual run's stand-in answered.
   */
  const manualCreates = guestCreateNamesOf(manualRun.calls,);
  /**
   How many plan shares the manual run has.
   */
  const manualShareCount = manualRun
    .shares
    .length;
  /**
   Whether every part of the manual run claim held.
   */
  const manualHolds = (manualRun.status === '0')
    && (manualGuestNames.length
      === manualRun.shares
        .length)
    && (new Set(manualGuestNames,).size
      === manualRun.shares
        .length)
    && manualRun.shares
      .every(function created(share: GuestShare,): boolean {
        return manualGuestNames.includes(share.name,);
      },)
    && await allShareLogsHeld(manualRun,);
  hold({
    claim: manualHolds
      ? 'the rented whole suite creates one guest per plan share, no two shares on one guest, and leaves every share log at suite-share-<index>/step10-suite.log'
      : `the rented whole suite creates one guest per plan share, no two shares on one guest, and leaves every share log at suite-share-<index>/step10-suite.log: status=${manualRun.status}, shares=${String(manualShareCount,)}, planCreates=${JSON.stringify(manualGuestNames,)}, creates=${JSON.stringify(manualCreates,)}, said=${JSON.stringify(manualRun.said,)}`,
    holds: manualHolds,
  },);
  /**
   The joined-modules suite run against the stand-in.
   */
  const joinedRun = await runSuiteInStandIn({
    folder,
    name: 'suite-joined-world',
    listJson: SAMPLE_LIST_JSON,
    suiteOnly: 'joined-modules',
  },);
  /**
   The joined run's one joined share.
   */
  const [joinedShare,] = joinedRun.shares;
  hold({
    claim: 'the rented joined-modules word runs its plan on one guest of its own and writes suite-share-0/step10-suite.log',
    holds: (joinedRun.status === '0')
      && (guestCreateNamesOf(joinedRun.calls,)
        .join(',',)
        === joinedShare?.name)
      && (joinedShare !== undefined)
      && (await resultNamesOfShareLog({
        answer: joinedRun,
        share: joinedShare,
      },))
        .includes(JOINED_TEST,),
  },);
  /**
   The whole-suite run with joined modules turned on by the flag, its archive build held past the prewarm grace.
   */
  const joinedFlagRun = await runSuiteInStandIn({
    folder,
    name: 'suite-joined-flag-world',
    listJson: SAMPLE_LIST_JSON,
    includeJoinedFlag: true,
    controls: {
      'run-commit-sleep-ms': String(HELD_ARCHIVE_BUILD_MS,),
    },
  },);
  /**
   The joined module's share and the library share in the flag run.
   */
  const flagJoinedShare = joinedFlagRun.shares
    .find(function joined(share: GuestShare,): boolean {
      return share.module === 'zfs_adoption_guest';
    },);
  /**
   The last share of the flag run, the library share.
   */
  const flagLibraryShare = joinedFlagRun.shares
    .at(-1,);
  /**
   The result rows the joined share's log holds, empty when the run did not end with status 0.
   */
  const flagJoinedNames = (joinedFlagRun.status === '0') && (flagJoinedShare !== undefined)
    ? await resultNamesOfShareLog({
      answer: joinedFlagRun,
      share: flagJoinedShare,
    },)
    : [];
  /**
   The result rows the library share's log holds, empty when the run did not end with status 0.
   */
  const flagLibraryNames = (joinedFlagRun.status === '0') && (flagLibraryShare !== undefined)
    ? await resultNamesOfShareLog({
      answer: joinedFlagRun,
      share: flagLibraryShare,
    },)
    : [];
  /**
   Every guest create name the include-joined flag run's stand-in answered.
   */
  const flagCreates = guestCreateNamesOf(joinedFlagRun.calls,);
  /**
   How many plan shares the include-joined flag run has.
   */
  const flagShareCount = joinedFlagRun
    .shares
    .length;
  /**
   Whether every part of the include-joined flag claim held.
   */
  const joinedFlagHolds = (joinedFlagRun.status === '0')
    && (joinedFlagRun.shares
      .length
      === WHOLE_JOINED_PLAN_SHARE_COUNT)
    && (new Set(planShareCreatesOf(joinedFlagRun,),).size === WHOLE_JOINED_PLAN_SHARE_COUNT)
    && (flagJoinedShare !== undefined)
    && flagJoinedNames
      .includes(JOINED_TEST,)
    && (flagLibraryShare !== undefined)
    && flagLibraryNames
      .includes(LIBRARY_TEST,);
  hold({
    claim: joinedFlagHolds
      ? 'the include-joined flag runs the joined module beside the add family, account and library shares, each on a guest of its own'
      : `the include-joined flag runs the joined module beside the add family, account and library shares, each on a guest of its own: status=${joinedFlagRun.status}, shares=${String(flagShareCount,)}, creates=${JSON.stringify(flagCreates,)}, joinedRows=${JSON.stringify(flagJoinedNames,)} (has=${String(flagJoinedNames.includes(JOINED_TEST,),)}), libraryRows=${JSON.stringify(flagLibraryNames,)} (has=${String(flagLibraryNames.includes(LIBRARY_TEST,),)}), said=${JSON.stringify(joinedFlagRun.said,)}`,
    holds: joinedFlagHolds,
  },);
  /**
   The repeat suite run against the stand-in with two PASS rows per test.
   */
  const repeatRun = await runSuiteInStandIn({
    folder,
    name: 'suite-repeat-world',
    listJson: ADD_ONLY_LIST_JSON,
    repeats: 2,
  },);
  /**
   The repeat run's one share.
   */
  const [repeatShare,] = repeatRun.shares;
  hold({
    claim: 'the suite-repeat count runs each share that many times and passes when every test carries that many rows',
    holds: (repeatRun.status === '0')
      && (repeatShare !== undefined)
      && ((await resultNamesOfShareLog({
        answer: repeatRun,
        share: repeatShare,
      },))
        .filter(function isAdd(name: string,): boolean {
          return name === ADD_TEST;
        },)
        .length
        === 2),
  },);
  /**
   The suite run whose planned test produced no result row.
   */
  const missingRowRun = await runSuiteInStandIn({
    folder,
    name: 'suite-missing-row-world',
    listJson: ADD_ONLY_LIST_JSON,
    emptyLogs: true,
  },);
  hold({
    claim: 'a planned test that produced no result row turns the suite red and names that test',
    holds: (missingRowRun.status !== '0')
      && missingRowRun.said
        .includes(ADD_TEST,)
      && missingRowRun.said
        .includes('failed 1 tests',),
  },);
  /**
   The repeat run whose test produced one row fewer than the repeat count.
   */
  const shortRepeatRun = await runSuiteInStandIn({
    folder,
    name: 'suite-short-repeat-world',
    listJson: ADD_ONLY_LIST_JSON,
    repeats: 1,
    runRepeats: 2,
  },);
  hold({
    claim: 'a test with fewer result rows than the suite-repeat count turns the suite red and names that test',
    holds: (shortRepeatRun.status !== '0')
      && shortRepeatRun.said
        .includes(`ran 1 times: ${ADD_TEST}`,),
  },);
}

//endregion The suite claims
