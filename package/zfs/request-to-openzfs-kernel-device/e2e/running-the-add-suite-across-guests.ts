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
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  buildAddTestsOnRentedMachine,
  ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  hostCapture,
  machinesListedIn,
} from './host-commands.ts';
import type {
  GuestBackend,
} from './guest-backend.ts';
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
  addSuiteTestNamesFromListJson,
  DEFAULT_ADD_SUITE_GUESTS,
  mergeAddSuiteLogs,
  type AddSuitePartLog,
} from './the-add-suite-split-across-guests.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import {
  failureTextWithStandingMachines,
  type StandingMachine,
} from './the-add-suite-standing-machines.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  backendForShareOf,
} from './the-add-suite-guest-share-helpers.ts';
import {
  keepTheSuiteEndingItsMachines,
  SUITE_OWNER_PID_ENV,
  suiteMachines,
} from './the-suite-ends-its-machines-when-stopped.ts';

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

//region Archive and names

/**
 Build the archive and turn either answer into an outcome value.

 @param options - the run's options

 @param buildDirectory - folder the archive files are written into

 @returns success, or the failure that stopped the archive build
 */
async function archiveOutcomeOf({
  options,
  buildDirectory,
}: {
  readonly options: Options;
  readonly buildDirectory: string;
}): Promise<ArchiveOutcome> {
  try {
    await buildAddTestsOnRentedMachine({
      options,
      buildDirectory,
    },);
    return {
      ok: true,
      errorText: '',
    };
  }
  catch (error) {
    return {
      ok: false,
      errorText: String(error,),
    };
  }
}

/**
 The archive outcome and the test names it listed, or the fallback names when the archive failed.

 @param archivePromise - the shared archive build

 @param buildDirectory - folder the archive list JSON was written into

 @param fallbackNames - names to report when the archive build failed

 @returns the archive outcome and every test name to run
 */
async function archiveAndNamesOf({
  archivePromise,
  buildDirectory,
  fallbackNames,
}: {
  readonly archivePromise: Promise<ArchiveOutcome>;
  readonly buildDirectory: string;
  readonly fallbackNames: readonly string[];
}): Promise<{
  readonly outcome: ArchiveOutcome;
  readonly names: readonly string[];
}> {
  /**
   What the archive build answered.
   */
  const outcome = await archivePromise;
  if (!outcome.ok)
    return {
      outcome,
      names: fallbackNames,
    };
  /**
   The rented machine's own test list.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      'add-tests-list.json',
    ),
    'utf8',
  );
  return {
    outcome,
    names: addSuiteTestNamesFromListJson(listJson,),
  };
}

/**
 Read just the test names out of the archive and names pair.

 @param archiveAndNames - the shared archive outcome and names

 @returns every listed test name
 */
async function namesOf(archiveAndNames: Promise<{
  readonly outcome: ArchiveOutcome;
  readonly names: readonly string[];
}>): Promise<readonly string[]> {
  /**
   The awaited archive outcome and names.
   */
  const answer = await archiveAndNames;
  return answer.names;
}

//endregion Archive and names

//region Waiting for the archive machine

/**
 Milliseconds between two reads of the listing while the archive machine is being made.
 */
const ARCHIVE_MACHINE_POLL_MS = 3_000;

/**
 Milliseconds a read of the listing waits for its answer.
 */
const ARCHIVE_MACHINE_READ_MS = 60_000;

/**
 Whether one listing row names the archive machine.

 @param listed - name a listing row gives

 @param machineName - name the archive machine was asked for

 @returns whether the row is this machine
 */
function isArchiveMachineName({
  listed,
  machineName,
}: {
  readonly listed: string;
  readonly machineName: string;
},): boolean {
  return (listed === machineName) || (listed === `mvm-${machineName}`) || listed.endsWith(`-${machineName}`,);
}

/**
 Wait until the archive machine stands, or until the archive build ended, before any guest is made.

 Reads the listing of the backend the archive was asked on, bounded by the archive's own build bound; a listing that
 cannot be read yet is read again until the bound passes.

 @param options - the run's options

 @param machineName - the name the archive machine was asked for

 @param archivePromise - the archive build, which ends the wait when it finishes or fails

 @example
 ```ts
 await waitForArchiveMachine({ options, machineName: 'suite-archive', archivePromise });
 ```
 */
async function waitForArchiveMachine({
  options,
  machineName,
  archivePromise,
}: {
  readonly options: Options;
  readonly machineName: string;
  readonly archivePromise: Promise<ArchiveOutcome>;
},): Promise<void> {
  /**
   The backend the archive build was asked on.
   */
  const backend: GuestBackend = options.backend;
  /**
   When the wait stops, whatever the listing showed.
   */
  const deadline = Date.now() + ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS;
  /**
   Whether the archive build already ended, which ends the wait at once.
   */
  const ended = { yes: false, };
  void archivePromise.then(function archiveEnded() {
    ended.yes = true;
  },);
  while ((!ended.yes) && (Date.now() < deadline)) {
    try {
      /**
       The listing this read answered.
       */
      const listed = machinesListedIn(
        hostCapture({
          options,
          command: 'mvm',
          args: [
            ...backend.mvmArgumentWords,
            'list',
          ],
          log: 'zfs-suite-archive-machine.log',
          timeoutMs: ARCHIVE_MACHINE_READ_MS,
        },),
      );
      if (listed.some(function isIt(row: { readonly name: string },): boolean {
        return isArchiveMachineName({
          listed: row.name,
          machineName,
        },);
      },))
        return;
    }
    catch (error: unknown) {
      console.error(`zfs add suite: could not read the listing while waiting for the archive machine: ${String(error,)}`,);
    }
    await new Promise<void>(function pause(resolve) {
      setTimeout(
        resolve,
        ARCHIVE_MACHINE_POLL_MS,
      );
    },);
  }
}

//endregion Waiting for the archive machine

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
   The archive build, started before the guests so it overlaps their create and prepare.
   */
  const archivePromise = archiveOutcomeOf({
    options,
    buildDirectory,
  },);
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
  /**
   The archive outcome and the full test names, awaited by the guests after their prepare and by the summary.
   */
  const archiveAndNamesPromise = archiveAndNamesOf({
    archivePromise,
    buildDirectory,
    fallbackNames,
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
   Every machine this suite asks a provider for, so a signal ends them before the suite goes.
   */
  const machines = suiteMachines();
  for (const share of shares)
    machines.add({
      name: share.name,
      backendKind: backendForShareOf({
        options: {
          ...options,
          name: share.name,
        },
      },).kind,
    },);
  /**
   The suite's own process number, which every create names in `--end-with-process`, so a machine ends when this
   suite is gone even after a SIGKILL.
   */
  process.env[SUITE_OWNER_PID_ENV] = String(process.pid,);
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
    archivePromise,
  },);
  /**
   Every guest's share started once the archive's machine stands, so their prepare overlaps its build.
   */
  const resultsPromise = Promise.all(shares.map(function startShare(share: GuestShare,): Promise<GuestShareResult> {
    return runOneGuestShare({
      options,
      share,
      archivePromise,
      namesPromise,
      guestCount,
    },);
  },),);
  /**
   The archive outcome and the expected test names after the archive build ends.
   */
  const archiveAndNames = await archiveAndNamesPromise;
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
      machines.remove(result.log.label,);
  }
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
   Why the delegated account arm failed, or empty text when it passed.
   */
  const accountFailure = accountFailureOf((accountResult === undefined) ? {} : { accountResult, },);
  /**
   The combined log and its summary.
   */
  const merged = mergeAddSuiteLogs({
    parts: results.map(function logOf(result: GuestShareResult,): AddSuitePartLog {
      return result.log;
    },),
    expectedNames: archiveAndNames.names,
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
  /**
   Every machine the run's failed destroys left standing.
   */
  const standingMachines: readonly StandingMachine[] = results.flatMap(function standingOf(result: GuestShareResult,): readonly StandingMachine[] {
    return result.standingMachines ?? [];
  },);
  /**
   What the archive build answered.
   */
  const { outcome } = archiveAndNames;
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
