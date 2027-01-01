// Running the whole ZFS add suite from one command across several rented guests.
//
// What:  builds the add tests archive on a rented machine, reads the archive's test list and the share plan the
//        workflow uses, starts one guest per share of the plan with its own log folder, runs the delegated account and
//        joined modules' shares, destroys each guest as soon as its share is done (also when another failed), replaces
//        a guest the provider took back by running that guest's share again, and gathers every guest's log into one
//        log with one `Summary [` line and any `FAIL` lines.
// Why one guest per share: the tests use fixed places that exist once on a system, and the workflow runs each share of
//        the plan as its own job, so the rented way gives each share its own guest.

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  storedModuleFoldersForSuite,
} from './stored-module-folders-for-a-rented-add-suite.ts';
import {
  waitForArchiveMachine,
} from './waiting-for-the-archive-machine.ts';
import {
  asAccount,
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  runOneGuestShare,
  type ArchiveOutcome,
  type GuestShareResult,
} from './one-add-suite-guest-share.ts';
import {
  accountFailureOf,
} from './the-add-suite-account-result.ts';
import {
  includeJoinedModulesOf,
  suiteOnlyWordOf,
} from './the-add-suite-share-plan.ts';
import {
  mergeAddSuiteLogs,
} from './the-add-suite-split-across-guests.ts';
import {
  ADD_SUITE_MAIN_MODULE,
} from './the-add-suite-selected-modules.ts';
import {
  coverageProblemsOfRentedRun,
  partsOfRentedShares,
  rentedPlanOfArchive,
} from './the-add-suite-rented-run-results.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import {
  throwIfTheAddSuiteRunFailed,
} from './throwing-when-the-add-suite-run-failed.ts';
import {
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
  SUITE_OWNER_PID_ENV,
  suiteMachines,
} from './the-suite-ends-its-machines-when-stopped.ts';
import {
  killChildrenThatEndWithTheArchive,
} from './tracked-child-programs.ts';
import {
  runThisMachineAddSuiteShare,
} from './the-add-suite-on-this-machine.ts';
import {
  rentedSharesOfPlan,
} from './the-add-suite-rented-shares.ts';
import {
  destroyPrecreatedGuests,
  PREWARM_GRACE_MS,
  startPrewarmedGuests,
  type PrecreatedGuest,
} from './prewarming-add-suite-guests.ts';
import {
  ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  setTimeout as delay,
} from 'node:timers/promises';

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
 Build the archive on a rented machine and run every share of the workflow's plan on a guest of its own.

 @param options - run options, including backend, name, suite-only word, joined modules and log directory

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
   The narrowing word the option or the workflow's environment names, resolved once so the plan and the shares agree.
   */
  const suiteOnly = suiteOnlyWordOf(((options.suiteOnly === undefined) ? {} : { explicit: options.suiteOnly, }),);
  /**
   Whether joined modules outside the add family run, as the flag, `INCLUDE_JOINED` or a suite-only word says.
   */
  const includeJoined = includeJoinedModulesOf({
    ...((options.includeJoined === undefined) ? {} : { explicit: options.includeJoined, }),
    suiteOnly,
  },);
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
   The archive build, started before any guest so the machine is asked for first.
   */
  const archivePromise = (async function archiveOutcomeWithAbort(): Promise<ArchiveOutcome> {
    /**
     What the archive build answered.
     */
    const outcome = await archiveOutcomeOf({
      options,
      buildDirectory,
    },);
    if (!outcome.ok) {
      archiveAbort.abort(outcome.errorText,);
      killChildrenThatEndWithTheArchive();
    }
    if (outcome.mayStillStandMachine !== undefined)
      console.error(`zfs add suite: ${standingMachineWordsOf([outcome.mayStillStandMachine,],)}`,);
    if (outcome.mayStillStandMachine === undefined)
      machines.remove(archiveMachineName,);
    return outcome;
  })();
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
    machineName: archiveMachineName,
    archiveBuild: archivePromise,
    buildBoundMs: ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS,
  },);
  /**
   The archive's whole answer, started before the short grace so a finished archive wakes it at once.
   */
  const outcomePromise = archivePromise;
  /**
   Whether the archive already ended within the short grace before guest starts; a complete or stand-in archive that
   ends at once starts no guest, while a real archive build is still running after it.
   */
  const endedInGrace = await (async function waitGrace(): Promise<boolean> {
    /**
     Whether the archive ended while the grace passed.
     */
    const marker = { ended: false, };
    void outcomePromise.then(function ended(): void {
      marker.ended = true;
    },);
    await Promise.race([
      delay(PREWARM_GRACE_MS,),
      outcomePromise,
    ],);
    return marker.ended;
  })();
  /**
   One precreated guest per share of the measured plan, empty when the archive ended before their start.
   */
  const precreated: readonly PrecreatedGuest[] = ((!endedInGrace) && (!archiveAbort.signal.aborted))
    ? await startPrewarmedGuests({
      options,
      suiteOnly,
      machines,
    },)
    : [];
  /**
   What the archive build answered.
   */
  const outcome = await outcomePromise;
  /**
   The folders whose stored OpenZFS module a guest may use, the caller's cache before the archive build folder.
   */
  const storedModuleDirectories = await storedModuleFoldersForSuite({
    archiveOk: outcome.ok,
    buildDirectory,
  },);
  /**
   The plan the archive list and the narrowing word make, empty when the archive failed.
   */
  const plan = await rentedPlanOfArchive({
    outcome,
    buildDirectory,
    suiteOnly,
    includeJoined,
  },);
  /**
   Every share of the plan on a guest of its own, none when the archive failed.
   */
  const shares = rentedSharesOfPlan({
    options,
    plan,
  },);
  /**
   The precreated guest for each share name, so a share whose name is in both plans reuses its create.
   */
  const precreatedByName = new Map(precreated.map(function pairOf(guest: PrecreatedGuest,): readonly [string, PrecreatedGuest] {
    return [
      guest.name,
      guest,
    ];
  },),);
  /**
   Each precreated guest whose name this plan does not use, to destroy once its create settles.
   */
  const unusedPrecreated = precreated.filter(function unused(guest: PrecreatedGuest,): boolean {
    return (outcome.ok) && (!shares.some(function sameName(share: { readonly name: string },): boolean {
      return share.name === guest.name;
    },));
  },);
  /**
   Start every share's guest side by side, each with its own name, reusing a precreated create whose name matches.
   */
  const resultsPromise = (outcome.ok && (shares.length > 0))
    ? (function startAllShares(): Promise<readonly GuestShareResult[]> {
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
      return Promise.all(shares.map(function startShare(share,): Promise<GuestShareResult> {
        return runOneGuestShare({
          options,
          share,
          archivePromise,
          abortSignal: archiveAbort.signal,
          storedModuleDirectories,
          ...((precreatedByName.get(share.name,) === undefined) ? {} : { precreated: precreatedByName.get(share.name,), }),
        },);
      },),);
    })()
    : Promise.resolve([] as readonly GuestShareResult[]);
  /**
   The prewarmed machines the plan did not use or that the archive failed to make useful, ended now.
   */
  const destroyUnusedPromise = destroyPrecreatedGuests({
    precreated: (outcome.ok) ? unusedPrecreated : precreated,
    machines,
  },);
  timings.push(`archive run-commit ${String(secondsSince(suiteStarted,),)} s`,);
  /**
   Every guest's result.
   */
  const results = await resultsPromise;
  /**
   The prewarmed machines whose ending did not confirm them gone.
   */
  const precreatedStanding = await destroyUnusedPromise;
  for (const result of results) {
    timings.push(...result.timings,);
    if ((result.standingMachines ?? []).length === 0)
      machines.remove(result.log
        .label,);
  }
  /**
   The machines whose ending the run tries once more at the end.
   */
  const remainingStanding: readonly StandingMachine[] = await destroyRemainingMachinesOnce({
    machines,
    logDir: options.logDir,
  },);
  const standingMachines: readonly StandingMachine[] = [
    ...remainingStanding,
    ...precreatedStanding.filter(function notAlready(machine: StandingMachine,): boolean {
      return !remainingStanding.some(function same(each: { readonly name: string },): boolean {
        return each.name === machine.name;
      },);
    },),
  ];
  /**
   Whether the suite ends because its archive failed.
   */
  const archiveFailed = !outcome.ok;
  /**
   The index of the share that ran the delegated account arm.
   */
  const accountShareIndex = shares.findIndex(function isAccount(share,): boolean {
    return share.runsAccount;
  },);
  /**
   The guest that ran the delegated account arm, whose log says whether it passed.
   */
  const accountResult = (accountShareIndex === (-1)) ? undefined : results[accountShareIndex];
  /**
   Why the delegated account arm failed, or empty text when it passed, was not selected, or the archive failed.
   */
  const accountFailure = (archiveFailed || (!plan.accountSelected))
    ? ''
    : accountFailureOf((accountResult === undefined) ? {} : { accountResult, },);
  /**
   Every share's log part in share order, so the merged summary follows the plan.
   */
  const parts = archiveFailed
    ? []
    : partsOfRentedShares({
      shares,
      results,
    },);
  /**
   Mismatches between result rows and the plan's tests, empty when every planned test has its result rows.
   */
  const coverageProblems = archiveFailed
    ? []
    : coverageProblemsOfRentedRun({
      plan,
      parts,
      suiteRepeats: options.suiteRepeats ?? 1,
    },);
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
      parts,
      expectedNames: plan.names,
      wholeTestCount: plan.wholeNames
        .length,
      splitArmNames: splitArms
        .map(function armName(arm: { readonly name: string },): string {
          return `${ADD_SUITE_MAIN_MODULE}::${arm.name}`;
        },)
        .filter(function selected(name: string,): boolean {
          return plan.names
            .includes(name,);
        },),
      elapsedSeconds: (Date.now() - suiteStarted) / MILLISECONDS_PER_SECOND,
      ...((accountFailure === '') ? {} : { accountFailure, }),
      accountName: `${ADD_SUITE_MAIN_MODULE}::${asAccount}`,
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
  throwIfTheAddSuiteRunFailed({
    outcome,
    neverRanNames,
    failedNames,
    coverageProblems,
    standingMachines,
    combinedLogPath,
  },);
}

//endregion The whole suite
