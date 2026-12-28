// Running the whole ZFS add suite from one command across several rented guests.
//
// What:  starts the add tests archive build on a rented machine, waits until the archive's machine stands before any
//        guest is made, then starts the test guests' create, prepare and pool beside the archive build, gives each
//        guest one measured-time share of the archive, runs the delegated account arm on a guest of its own, destroys
//        each guest as soon as its share is done (also when another failed), replaces a guest the provider took back
//        by running that guest's share again, and gathers every guest's log into one log with one `Summary [` line
//        and any `FAIL` lines.
// Why side by side: create and prepare cost about 4.5 to 6 minutes while the archive build costs about 10 minutes on a
//        rented machine, so overlapping them and sharing the suite over two guests brings the whole to a quarter hour.

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  waitForArchiveMachine,
} from './waiting-for-the-archive-machine.ts';
import {
  asAccount,
  asRoot,
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  runOneGuestShare,
  type ArchiveOutcome,
  type GuestShare,
  type GuestShareResult,
} from './one-add-suite-guest-share.ts';
import {
  accountFailureOf,
} from './the-add-suite-account-result.ts';
import {
  DEFAULT_ADD_SUITE_GUESTS,
  mergeAddSuiteLogs,
  type AddSuitePartLog,
} from './the-add-suite-split-across-guests.ts';
import {
  archiveAndNamesOf,
  namesOf,
} from './the-add-suite-archive-names.ts';
import {
  narrowAddSuiteTests,
} from './the-add-suite-narrowing.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import {
  failureTextWithStandingMachines,
  standingMachineWordsOf,
  type StandingMachine,
} from './the-add-suite-standing-machines.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  backendForShareOf,
} from './the-add-suite-guest-share-helpers.ts';
import {
  archiveOutcomeOf,
  destroyRemainingMachinesOnce,
} from './reading-the-add-suite-archive-and-ending-its-machines.ts';
import {
  keepTheSuiteEndingItsMachines,
  killTrackedChildren,
  SUITE_OWNER_PID_ENV,
  suiteMachines,
} from './the-suite-ends-its-machines-when-stopped.ts';
import {
  runThisMachineAddSuiteShare,
} from './the-add-suite-on-this-machine.ts';

//region Constants

/**
 How many trailing lines of the combined log the run prints.
 */
const LOG_TAIL_LINES = 100;

/**
 Milliseconds in one second, for the reported whole-suite seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The mode every summary log this module writes is given.
 */
const LOG_FILE_MODE = 0o600;

//endregion Constants

//region The whole suite

/**
 Build the archive on a rented machine and run the add suite across several guests side by side.

 @param options - run options, including backend, name, guest count and log directory

 @throws Error when the archive build or any test failed, after every guest was destroyed and the combined log written

 @example
 ```ts
 await runAddSuiteAcrossGuests(options);
 ```
 */
export async function runAddSuiteAcrossGuests(options: Options,): Promise<void> {
  if (options.backend
    .local
    === true) {
    await runThisMachineAddSuiteShare(options,);
    return;
  }
  /**
   Absolute start of the whole step, for the summary and timing log.
   */
  const suiteStarted = Date.now();
  /**
   The folder the archive build writes its pulled files into.
   */
  const buildDirectory = options.addTestsBuildDir ?? join(
    options.logDir,
    'add-tests-build',
  );
  await mkdir(
    options.logDir,
    { recursive: true, },
  );
  /**
   Every machine this suite asks a provider for, so a signal ends them before the suite goes.
   */
  const machines = suiteMachines();
  /**
   The archive machine's name, remembered until its destroy is confirmed.
   */
  const archiveMachineName = `${options.name}-archive`;
  /**
   The backend kind the suite asks machines on.
   */
  const { kind: suiteBackendKind, } = options.backend;
  machines.add({
    name: archiveMachineName,
    backendKind: suiteBackendKind,
  },);
  /**
   The signal that stops every guest step when the archive can no longer come.
   */
  const archiveAbort = new AbortController();
  /**
   What the archive build has settled with, kept beside its promise so the suite can stop before guests.
   */
  const archiveState: { outcome?: ArchiveOutcome; } = {};
  /**
   The archive build, started before the guests so it overlaps their create and prepare.
   */
  const archivePromise = (async function archiveOutcomeWithAbort(): Promise<ArchiveOutcome> {
    /**
     What the archive build answered.
     */
    const outcome = await archiveOutcomeOf({
      options,
      buildDirectory,
    },);
    archiveState.outcome = outcome;
    if (!outcome.ok) {
      archiveAbort.abort(outcome.errorText,);
      killTrackedChildren();
    }
    if (outcome.mayStillStandMachine !== undefined)
      console.error(`zfs add suite: ${standingMachineWordsOf([outcome.mayStillStandMachine,],)}`,);
    if (outcome.mayStillStandMachine === undefined)
      machines.remove(archiveMachineName,);
    return outcome;
  })();
  /**
   How many suite guests the tests are shared over, beside the account guest.
   */
  const guestCount = options.suiteGuests ?? DEFAULT_ADD_SUITE_GUESTS;
  /**
   The full test names the suite covers, used only when the archive list cannot be read.
   */
  const fallbackNames = [
    ...asRoot.map(function fullName(name: string,): string {
      return `zfs_add_guest::${name}`;
    },),
    ...splitArms.map(function fullName(arm: { readonly name: string },): string {
      return `zfs_add_guest::${arm.name}`;
    },),
    `zfs_add_guest::${asAccount}`,
  ];
  narrowAddSuiteTests({
    allNames: fallbackNames,
    ...((options.suiteOnly === undefined) ? {} : { only: options.suiteOnly, }),
  },);
  /**
   The archive outcome and the full test names, awaited by the guests after their prepare and by the summary.
   */
  const archiveAndNamesPromise = archiveAndNamesOf({
    archivePromise,
    buildDirectory,
    fallbackNames,
    ...((options.suiteOnly === undefined) ? {} : { suiteOnly: options.suiteOnly, }),
  },);
  /**
   Every listed test name, or the fallback list when the archive build failed.
   */
  const namesPromise = namesOf(archiveAndNamesPromise,);
  /**
   The guest shares with their names and roles; the last one only runs the delegated account arm.
   */
  const shares: readonly GuestShare[] = [
    ...Array.from(
      { length: guestCount, },
      function shareOf(
        _unused: unknown,
        index: number,
      ): GuestShare {
        return {
          name: `${options.name}-part-${String(index + 1,)}`,
          index,
          runsAccount: false,
          accountOnly: false,
        };
      },
    ),
    {
      name: `${options.name}-account`,
      index: guestCount,
      runsAccount: true,
      accountOnly: true,
    },
  ];
  /**
   The suite's own process number, which every create names in `--end-with-process`, so a machine ends when this
   suite is gone even after a SIGKILL.
   */
  process.env[SUITE_OWNER_PID_ENV] = String(process.pid,);
  /**
   The signal listening that ends every remembered machine before this suite goes.
   */
  using stopping = keepTheSuiteEndingItsMachines({
    logDir: options.logDir,
    machines,
  },);
  /**
   The timing lines one per step, kept in a log file as evidence.
   */
  const timings: string[] = [];
  /**
   Wait until the archive's machine stands, so a suite that waits for its archive holds no guest.
   */
  await waitForArchiveMachine({
    options,
    machineName: `${options.name}-archive`,
    archiveBuild: archivePromise,
    buildBoundMs: ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS,
  },);
  /**
   What the archive build has settled with so far, when it settled before the guests were started.
   */
  const { outcome: settledArchiveOutcome } = archiveState;
  /**
   Whether the archive already failed before any guest was made.
   */
  const archiveFailedBeforeGuests = settledArchiveOutcome?.ok === false;
  /**
   Every guest's share started once the archive's machine stands, so their prepare overlaps its build.
   */
  const resultsPromise = archiveFailedBeforeGuests
    ? Promise.resolve([] as readonly GuestShareResult[])
    : (function startAllShares(): Promise<readonly GuestShareResult[]> {
      for (const share of shares)
        machines.add({
          name: share.name,
          backendKind: backendForShareOf({
            options: {
              ...options,
              name: share.name,
            },
          },)
            .kind,
        },);
      return Promise.all(shares.map(function startShare(share: GuestShare,): Promise<GuestShareResult> {
        return runOneGuestShare({
          options,
          share,
          archivePromise,
          namesPromise,
          guestCount,
          abortSignal: archiveAbort.signal,
        },);
      },),);
    })();
  /**
   The archive outcome and the expected test names after the archive build ends.
   */
  const archiveAndNames = await archiveAndNamesPromise;
  /**
   What the archive build answered.
   */
  const { outcome } = archiveAndNames;
  /**
   Seconds the archive build took, from the step start.
   */
  timings.push(`archive run-commit ${String(secondsSince(suiteStarted,),)} s`,);
  /**
   Every guest's result.
   */
  const results = await resultsPromise;
  for (const result of results) {
    timings.push(...result.timings,);
    if ((result.standingMachines ?? []).length === 0)
      machines.remove(result.log
        .label,);
  }
  /**
   The machines whose ending the run tries once more at the end.
   */
  const standingMachines: readonly StandingMachine[] = destroyRemainingMachinesOnce({
    machines,
    logDir: options.logDir,
  },);
  /**
   Whether the suite ends because its archive failed.
   */
  const archiveFailed = !outcome.ok;
  /**
   The index of the guest that ran the delegated account arm.
   */
  const accountShareIndex = shares.findIndex(function isAccount(share: GuestShare,): boolean {
    return share.runsAccount;
  },);
  /**
   The guest that ran the delegated account arm, whose log says whether it passed.
   */
  const accountResult = results[accountShareIndex];
  /**
   Why the delegated account arm failed, or empty text when it passed and an archive came.
   */
  const accountFailure = archiveFailed
    ? ''
    : accountFailureOf((accountResult === undefined) ? {} : { accountResult, },);
  /**
   The combined log and its summary.
   */
  const merged = mergeAddSuiteLogs(archiveFailed
    ? {
      parts: [],
      expectedNames: [],
      splitArmNames: [],
      elapsedSeconds: (Date.now() - suiteStarted) / MILLISECONDS_PER_SECOND,
      noTestRan: true,
    }
    : {
      parts: results.map(function logOf(result: GuestShareResult,): AddSuitePartLog {
        return result.log;
      },),
      expectedNames: archiveAndNames.names,
      wholeTestCount: archiveAndNames.wholeNames
        .length,
      splitArmNames: splitArms.map(function armName(arm: { readonly name: string },): string {
        return arm.name;
      },),
      elapsedSeconds: (Date.now() - suiteStarted) / MILLISECONDS_PER_SECOND,
      ...((accountFailure === '') ? {} : { accountFailure, }),
      accountName: `zfs_add_guest::${asAccount}`,
    },);
  await writeFile(
    join(
      options.logDir,
      'step10-suite.log',
    ),
    merged.text,
    { mode: LOG_FILE_MODE, },
  );
  if (accountResult?.accountText !== undefined)
    await writeFile(
      join(
        options.logDir,
        'step10-account.log',
      ),
      accountResult.accountText,
      { mode: LOG_FILE_MODE, },
    );
  timings.push(`whole add suite ${String(secondsSince(suiteStarted,),)} s`,);
  await writeFile(
    join(
      options.logDir,
      'step10-suite-timing.log',
    ),
    `${timings.join('\n',)}\n`,
    { mode: LOG_FILE_MODE, },
  );
  for (const line of timings)
    console.log(`zfs add suite: ${line}`,);
  /**
   The combined log text.
   */
  const {
    text: mergedText,
    neverRanNames,
    failedNames,
  } = merged;
  /**
   Every line of the combined log.
   */
  const combinedLines = mergedText.split('\n',);
  /**
   The last lines of the combined log that are printed.
   */
  const tailLines = combinedLines.slice(-LOG_TAIL_LINES,);
  /**
   The printed tail text.
   */
  const tailText = tailLines.join('\n',);
  console.log(tailText,);
  /**
   Where the combined log was written, named in every failure.
   */
  const combinedLogPath = join(
    options.logDir,
    'step10-suite.log',
  );
  if (!outcome.ok) {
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
}

//endregion The whole suite
