// Running the ZFS add suite on this throwaway GitHub runner, one matrix share per job.

import {
  appendFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  PULLED_LIST_JSON,
} from './moving-the-fetched-add-tests-files.ts';
import {
  guest,
  guestCapture,
} from './running-a-command-on-the-guest.ts';
import {
  runAccountArm,
  runSuiteShare,
} from './pulling-an-add-suite-guest-log.ts';
import {
  accountFailureOf,
} from './the-add-suite-account-result.ts';
import {
  ACCOUNT_TEST_NAME,
  addSuitePlanOf,
  type AddSuiteShare,
  suiteOnlyWordOf,
} from './the-add-suite-share-plan.ts';
import {
  ADD_SUITE_MAIN_MODULE,
} from './the-add-suite-selected-modules.ts';
import {
  addSuiteFiltersetOf,
  mergeAddSuiteLogs,
} from './the-add-suite-split-across-guests.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import {
  step10Teardown,
} from './the-step-10-teardown-and-record.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  installZfsAddTestsBuild,
} from './what-the-add-tests-build-installs.ts';
import {
  preparePoolOnThisMachine,
  prepareThisMachineAsGuest,
} from './preparing-this-machine-as-the-add-suite-guest.ts';
import {
  prepareJoinedModuleOnThisMachine,
  primeJoinedModuleOnThisMachine,
} from './preparing-a-joined-module-on-this-machine.ts';
import {
  joinedModuleEnvironmentWords,
  STEP10_OPENZFS,
} from './the-step-10-arm-paths.ts';
import {
  OPENZFS_PREFIX,
} from './the-guest-and-openzfs-paths.ts';

//region Constants

/**
 How many trailing lines of a share or combined log are printed.
 */
const LOG_TAIL_LINES = 100;

/**
 The mode every log file this module writes is given.
 */
const LOG_FILE_MODE = 0o600;

/**
 Whether the workflow's schedule, release call or manual joined-modules input asked for the joined modules.

 @returns whether this run includes the joined modules outside the add family
 */
function joinedModulesRequested(): boolean {
  /**
   The workflow's joined-module switch as text.
   */
  const included = process.env
    .INCLUDE_JOINED;
  return included === '1';
}

/**
 The plan file this run's build step writes into its build folder for the later jobs.
 */
export const SUITE_PLAN_FILE = 'suite-plan.json';

/**
 One saved plan written beside the archive.
 */
export type SavedSuitePlan = {
  readonly shareCount: number;
  readonly accountSelected: boolean;
  readonly suiteRepeats: number;
  readonly testNames: readonly string[];
  readonly names: readonly string[];
  readonly wholeNames: readonly string[];
  readonly shares: readonly AddSuiteShare[];
};

//endregion Constants

//region Shared helpers

/**
 Print the timing lines and the tail of one log.

 @param timings - timing lines to print
 
 @param logText - the log whose tail is printed

 @example
 ```ts
 printEndLines({ timings, logText });
 ```
 */
export function printEndLines({
  timings,
  logText,
}: {
  readonly timings: readonly string[];
  readonly logText: string;
},): void {
  for (const line of timings)
    console.log(`zfs add suite: ${line}`,);
  /**
   The log already split, so the tail can be printed without re-reading the file.
   */
  const lines = logText.split('\n',);
  console.log(lines.slice(-LOG_TAIL_LINES,)
    .join('\n',),);
}

/**
 The build folder this run uses.

 @param options - run options

 @returns the build folder

 @example
 ```ts
 buildDirectoryOf(options);
 ```
 */
export function buildDirectoryOf(options: Options,): string {
  return options.addTestsBuildDir ?? join(
    options.logDir,
    'add-tests-build',
  );
}

//endregion Shared helpers



//region The plan job

/**
 Write this run's matrix and plan file from the archive's list.

 @param options - run options holding the build folder and optional suite-only word

 @example
 ```ts
 await runThisMachineAddSuitePlan(options);
 ```
 */
export async function runThisMachineAddSuitePlan(options: Options,): Promise<void> {
  /**
   Where the archive, its list and the local nextest copy are written by this GitHub job.
   */
  const buildDirectory = buildDirectoryOf(options,);
  await mkdir(
    options.logDir,
    { recursive: true, },
  );
  /**
   The archive’s test list, the only record of which tests the archive actually contains.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      PULLED_LIST_JSON,
    ),
    'utf8',
  );
  /**
   The narrowing word from the option or environment, resolved once so the plan and this share agree.
   */
  const suiteOnly = suiteOnlyWordOf(((options.suiteOnly === undefined) ? {} : { explicit: options.suiteOnly, }),);
  /**
   The plan recomputed from the archive list, because the share must not trust a plan another job wrote.
   */
  const plan = addSuitePlanOf({
    listJson,
    includeJoined: joinedModulesRequested(),
    ...((suiteOnly === '') ? {} : { suiteOnly, }),
  },);
  /**
   The plan the build job wrote, read back because the check job has only the downloaded folder.
   */
  const saved: SavedSuitePlan = {
    shareCount: plan.shareCount,
    accountSelected: plan.accountSelected,
    suiteRepeats: options.suiteRepeats ?? 1,
    testNames: plan.testNames,
    names: plan.names,
    wholeNames: plan.wholeNames,
    shares: plan.shares,
  };
  await writeFile(
    join(
      buildDirectory,
      SUITE_PLAN_FILE,
    ),
    `${JSON.stringify(saved,)}\n`,
    { mode: LOG_FILE_MODE, },
  );
  /**
   The matrix in the one-line form the workflow output takes, so the job expands it without re-planning.
   */
  const matrixJson = JSON.stringify(plan.matrix,);
  /**
   The workflow’s output file, absent outside a runner and therefore only appended when present.
   */
  const outputPath = process.env
    .GITHUB_OUTPUT;
  if ((outputPath !== undefined) && (outputPath !== ''))
    await appendFile(
      outputPath,
      `matrix=${matrixJson}\n`,
      'utf8',
    );
  console.log(`zfs add suite: ${String(plan.matrix
    .length,)} shares, ${String(plan.names
      .length,)} of ${String(plan.wholeNames
        .length,)} tests selected`,);
  console.log(matrixJson,);
}

//endregion The plan job

//region One share job

/**
 Run one share of the add suite on this machine and print its end lines.

 @param options - run options naming this share index and build folder

 @example
 ```ts
 await runThisMachineAddSuiteShare(options);
 ```
 */
export async function runThisMachineAddSuiteShare(options: Options,): Promise<void> {
  if (options.suiteShareIndex === undefined)
    throw new Error('a this-machine suite share needs --suite-share-index <n>',);
  if (options.addTestsBuildDir === undefined)
    throw new Error('a this-machine suite share needs --add-tests-build-dir <directory>',);
  await mkdir(
    options.logDir,
    { recursive: true, },
  );
  /**
   Where the archive, its list and the local nextest copy are written by this GitHub job.
   */
  const buildDirectory = buildDirectoryOf(options,);
  /**
   The archive’s test list, the only record of which tests the archive actually contains.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      PULLED_LIST_JSON,
    ),
    'utf8',
  );
  /**
   The narrowing word from the option or environment, resolved once so the plan and this share agree.
   */
  const suiteOnly = suiteOnlyWordOf(((options.suiteOnly === undefined) ? {} : { explicit: options.suiteOnly, }),);
  /**
   The plan recomputed from the archive list, because the share must not trust a plan another job wrote.
   */
  const plan = addSuitePlanOf({
    listJson,
    includeJoined: joinedModulesRequested(),
    ...((suiteOnly === '') ? {} : { suiteOnly, }),
  },);
  /**
   Which share this job runs, named by its module.
   */
  const shareIndex = options.suiteShareIndex;
  /**
   This share's plan entry.
   */
  const share = plan.shares
    .find(function atIndex(entry: AddSuiteShare,): boolean {
      return entry.index === shareIndex;
    },);
  if (share === undefined)
    throw new Error(`share index ${String(shareIndex,)} names no share of this plan`,);
  /**
   Whether this share is the add-family delegated-account share.
   */
  const accountShare = share.module === 'add-account';
  /**
   Whether this share is one joined module alone on a fresh runner.
   */
  const joinedShare = (share.module !== 'add-family')
    && (!accountShare);
  /**
   Exactly the tests this share must run, so a missing row is this share’s fault and no other’s.
   */
  const assignedNames = share.names;
  /**
   When this share began, so its timing line covers preparation and tests together.
   */
  const started = Date.now();
  /**
   The step timings as they happen, written beside the logs because a share’s cost is judged from them.
   */
  const timings: string[] = [];
  if (joinedShare) {
    await prepareJoinedModuleOnThisMachine({
      options,
      module: share.module,
    },);
  }
  else {
    await prepareThisMachineAsGuest(options,);
    await preparePoolOnThisMachine(options,);
  }
  /**
   The environment this share's tests read: only the joined module's own names, or the add family's names.
   */
  const environment = joinedShare
    ? joinedModuleEnvironmentWords({
      module: share.module,
      hostname: options.backend
        .hostnameOf(options.name,),
      sbin: `${OPENZFS_PREFIX}/sbin`,
    },)
      .join(' ',)
    : undefined;
  await installZfsAddTestsBuild({
    options,
    guest,
    guestCapture,
  },);
  if (joinedShare)
    await primeJoinedModuleOnThisMachine({
      options,
      module: share.module,
    },);
  /**
   The suite log this share produced, kept whole because the end lines and the verdict both read it.
   */
  const logText = accountShare
    ? await runAccountArm({
      guestOptions: options,
      timings,
    },)
    : (await runSuiteShare({
      guestOptions: options,
      filterset: addSuiteFiltersetOf(assignedNames,),
      assignedNames,
      ...((environment === undefined) ? {} : { environment, }),
      timings,
    },)).text;
  await step10Teardown({
    options,
    guest,
  },);
  timings.push(`share ${String(shareIndex,)} ${String(secondsSince(started,),)} s`,);
  await writeFile(
    join(
      options.logDir,
      'step10-suite-timing.log',
    ),
    `${timings.join('\n',)}\n`,
    { mode: LOG_FILE_MODE, },
  );
  printEndLines({
    timings,
    logText,
  },);
  if (accountShare) {
    /**
     Why the delegated account arm failed, empty only when that arm may pass.
     */
    const failure = accountFailureOf({
      accountResult: { accountText: logText, },
    },);
    if (failure !== '')
      throw new Error(`the delegated account arm failed: ${failure}`,);
    return;
  }
  /**
   The merged log and its failed and never-ran names, the words the check job prints and judges.
   */
  const merged = mergeAddSuiteLogs({
    parts: [
      {
        label: `${share.module} (share-${String(shareIndex,)})`,
        assignedNames,
        text: logText,
      },
    ],
    expectedNames: assignedNames,
    splitArmNames: splitArms
      .map(function fullName(arm: { readonly name: string },): string {
        return `${ADD_SUITE_MAIN_MODULE}::${arm.name}`;
      },)
      .filter(function selected(name: string,): boolean {
        return assignedNames.includes(name,);
      },),
    elapsedSeconds: secondsSince(started,),
  },);
  if (merged.neverRanNames
    .length
    > 0)
    throw new Error(`share ${String(shareIndex,)} was cut off and ${String(merged.neverRanNames
      .length,)} tests never ran: ${merged.neverRanNames
        .join(', ',)}`,);
  if (merged.failedNames
    .length
    > 0)
    throw new Error(`share ${String(shareIndex,)} failed ${String(merged.failedNames
      .length,)} tests: ${merged.failedNames
        .join(', ',)}`,);
}

//endregion One share job
