// Checking the this-machine suite share logs against the archive's names and failing when a test is missing or red.

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  asAccount,
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  accountFailureOf,
} from './the-add-suite-account-result.ts';
import {
  ACCOUNT_TEST_NAME,
  type AddSuiteShare,
  suiteOnlyWordOf,
} from './the-add-suite-share-plan.ts';
import {
  addSuiteCoverageProblemsOf,
} from './the-add-suite-ran-name-coverage.ts';
import {
  ADD_SUITE_MAIN_MODULE,
  REMOVAL_LINEAGE_ARM_SHARE_LOG_FOLDER,
  suiteOnlySelectsLibraryProgram,
  suiteOnlySelectsPresentProgram,
} from './the-add-suite-selected-modules.ts';
import {
  mergeAddSuiteLogs,
  type AddSuitePartLog,
} from './the-add-suite-split-across-guests.ts';
import {
  resultNamesOfLog,
} from './the-add-suite-result-rows.ts';
import {
  printEndLines,
  SUITE_PLAN_FILE,
  type SavedSuitePlan,
} from './the-add-suite-on-this-machine.ts';

/**
 The text a missing log file leaves, a symbol so no real log can equal it.

 Used where a share's log artifact is absent: the check job must name that share missing instead of reading empty text.
 */
const NO_LOG_TEXT: unique symbol = Symbol('missing share log file text');

//region The last check job

/**
 Whether one parsed JSON value is a saved suite plan.

 @param value - the parsed JSON value

 @returns whether it carries the plan fields this checker reads
 */
function isSavedSuitePlan(value: unknown,): value is SavedSuitePlan {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  return ('shareCount' in value)
    && ((typeof value.shareCount) === 'number')
    && ('accountSelected' in value)
    && ((typeof value.accountSelected) === 'boolean')
    && ('suiteRepeats' in value)
    && ((typeof value.suiteRepeats) === 'number')
    && ('testNames' in value)
    && Array.isArray(value.testNames)
    && ('names' in value)
    && Array.isArray(value.names)
    && ('wholeNames' in value)
    && Array.isArray(value.wholeNames)
    && ('shares' in value)
    && Array.isArray(value.shares);
}

/**
 Parse the saved plan text this run wrote into its build folder.

 @param text - the saved plan's JSON text

 @returns the plan, with the fields the checker reads

 @throws Error when the text is not a saved plan
 */
function suitePlanOfJson(text: string,): SavedSuitePlan {
  /**
   The parsed JSON value, checked before it is trusted as a plan.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isSavedSuitePlan(parsed,))
    throw new Error('the build folder holds no saved suite plan this checker can read',);
  return parsed;
}

/**
 Read the saved plan a build job wrote, naming the library build when its plan is absent or unreadable.

 @param buildDirectory - the library build job's downloaded folder

 @returns the saved library plan

 @throws Error when the library build folder holds no readable saved plan
 */
async function librarySavedPlanOf(buildDirectory: string,): Promise<SavedSuitePlan> {
  try {
    return suitePlanOfJson(
      await readFile(
        join(
          buildDirectory,
          SUITE_PLAN_FILE,
        ),
        'utf8',
      ),
    );
  }
  catch (caught: unknown) {
    throw new Error(
      `the library tests build in '${buildDirectory}' holds no readable ${SUITE_PLAN_FILE}: ${String(caught,)}`,
    );
  }
}

/**
 Read one share's log, or a missing share's reason.

 @param path - the log file path
 
 @returns the log text, or no text when absent
 */
async function optionalLogOf(path: string,): Promise<string | typeof NO_LOG_TEXT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    console.log(`zfs add suite: no log at ${path}: ${String(error,)}`);
    return NO_LOG_TEXT;
  }
}

/**
 The account share’s log part and the arm’s failure words, read from the account log when selected.

 @param suiteLogsDir - the downloaded suite logs folder

 @param saved - the saved plan that names whether the account share exists

 @returns the account part when the arm was selected and the failure words when it failed

 @example
 ```ts
 await accountShareOutcomeOf({ options, saved });
 ```
 */
async function accountShareOutcomeOf({
  suiteLogsDir,
  saved,
}: {
  readonly suiteLogsDir: string;
  readonly saved: SavedSuitePlan;
},): Promise<{
  readonly part?: AddSuitePartLog;
  readonly accountFailure: string;
}> {
  if (!saved.accountSelected)
    return { accountFailure: '', };
  /**
   The account arm’s own log, read because its result is not in the root suite log.
   */
  const accountText = await optionalLogOf(join(
    suiteLogsDir,
    `suite-share-${String(saved.shareCount,)}`,
    'step10-account.log',
  ),);
  /**
   Exactly the tests this share must run, so a missing row is this share’s fault and no other’s.
   */
  const assignedNames = [ACCOUNT_TEST_NAME,];
  if (accountText === NO_LOG_TEXT)
    return {
      part: {
        label: `share-${String(saved.shareCount,)}`,
        assignedNames,
        failureReason: 'its log artifact is missing',
      },
      accountFailure: 'the guest carrying the account arm returned no account log',
    };
  return {
    part: {
      label: `share-${String(saved.shareCount,)}`,
      assignedNames,
      text: accountText,
    },
    accountFailure: accountFailureOf({
      accountResult: { accountText, },
    },),
  };
}

/**
 The options the last check reads: the downloaded build plan folders, share logs and narrowing word.
 */
export type AddSuiteCheckOptions = {
  readonly addTestsBuildDir?: string;
  readonly libraryTestsBuildDir?: string;
  readonly suiteLogsDir?: string;
  readonly suiteOnly?: string;
};

/**
 Check every share's log and fail when a share is missing, a test did not run, or a test is red.

 @param options - run options naming the build folders and the downloaded share logs folder

 @example
 ```ts
 await runThisMachineAddSuiteCheck(options);
 ```
 */
export async function runThisMachineAddSuiteCheck(options: AddSuiteCheckOptions,): Promise<void> {
  /**
   The downloaded share logs folder, read once so the async helpers see a present path.
   */
  const {suiteLogsDir} = options;
  if (suiteLogsDir === undefined)
    throw new Error('the suite check needs --suite-logs-dir <directory>',);
  if (options.addTestsBuildDir === undefined)
    throw new Error('the suite check needs --add-tests-build-dir <directory>',);
  /**
   The present build folder holding its saved plan.
   */
  const buildDirectory = options.addTestsBuildDir;
  /**
   The narrowing word from the option or environment, so the check knows which builder ran.
   */
  const suiteOnly = suiteOnlyWordOf(((options.suiteOnly === undefined) ? {} : { explicit: options.suiteOnly, }),);
  /**
   Whether this run built and shared the present native_binary program.
   */
  const presentSelected = suiteOnlySelectsPresentProgram(suiteOnly,);
  /**
   Whether this run built and shared the library removal arms program.
   */
  const librarySelected = suiteOnlySelectsLibraryProgram(suiteOnly,);
  /**
   The library build folder holding its saved plan when the library program ran.
   */
  const libraryBuildDirectory = options.libraryTestsBuildDir;
  if (librarySelected && ((libraryBuildDirectory === undefined) || (libraryBuildDirectory === '')))
    throw new Error('the suite check needs --library-tests-build-dir <directory> when the library arms are selected',);
  /**
   The plan the present build job wrote, or the empty plan when the library word skipped that job.
   */
  const saved: SavedSuitePlan = presentSelected
    ? suitePlanOfJson(
      await readFile(
        join(
          buildDirectory,
          SUITE_PLAN_FILE,
        ),
        'utf8',
      ),
    )
    : {
      shareCount: 0,
      accountSelected: false,
      suiteRepeats: 1,
      testNames: [],
      names: [],
      wholeNames: [],
      shares: [],
    };
  /**
   The plan the library build job wrote, when the library program ran.
   */
  const librarySaved = librarySelected
    ? await librarySavedPlanOf(libraryBuildDirectory ?? '',)
    : undefined;
  /**
   Every test share’s part log in share order, so the merged summary follows the matrix.
   */
  const parts: AddSuitePartLog[] = await Promise.all(saved.shares
    .filter(function notAccount(share: AddSuiteShare,): boolean {
      return share.module !== 'add-account';
    },)
    .map(async function partOf(share: AddSuiteShare,): Promise<AddSuitePartLog> {
      /**
       One share log’s text, read from its artifact folder because missing means that share never finished.
       */
      const text = await optionalLogOf(join(
        suiteLogsDir,
        `suite-share-${String(share.index,)}`,
        'step10-suite.log',
      ),);
      return text === NO_LOG_TEXT
        ? {
          label: `${share.module} (share-${String(share.index,)})`,
          assignedNames: share.names,
          failureReason: 'its log artifact is missing',
        }
        : {
          label: `${share.module} (share-${String(share.index,)})`,
          assignedNames: share.names,
          text,
        };
    },),);
  /**
   The delegated-account share’s part and failure when the account test is selected.
   */
  const accountShare = await accountShareOutcomeOf({
    suiteLogsDir,
    saved,
  },);
  if (accountShare.part !== undefined)
    parts.push(accountShare.part,);
  /**
   Why the account arm failed, carried separately because the account test has no ordinary row.
   */
  const {accountFailure} = accountShare;
  if (librarySaved !== undefined) {
    /**
     The library share's nextest log path in the downloaded share logs folder.
     */
    const libraryLogPath = join(
      suiteLogsDir,
      REMOVAL_LINEAGE_ARM_SHARE_LOG_FOLDER,
      'step10-suite.log',
    );
    /**
     The library share's draft or final nextest log text, or the missing marker.
     */
    const libraryText = await optionalLogOf(libraryLogPath,);
    if (libraryText === NO_LOG_TEXT)
      throw new Error(`the library share's log artifact is missing at '${libraryLogPath}'`,);
    /**
     The library plan's one removal-lineage share.
     */
    const [libraryShare] = librarySaved.shares;
    if (libraryShare === undefined)
      throw new Error('the library tests build plan names no share for the library arms',);
    parts.push({
      label: `${libraryShare.module} (share-${String(libraryShare.index,)})`,
      assignedNames: libraryShare.names,
      text: libraryText,
    },);
  }
  /**
   Every test the present and library plans name, so a missing or red library arm is judged with the rest.
   */
  const expectedNames: readonly string[] = [
    ...saved.names,
    ...((librarySaved === undefined) ? [] : librarySaved.names),
  ];
  /**
   The number of times each selected test ran, from the plan that ran this check's selected program.
   */
  const suiteRepeats = (presentSelected ? saved.suiteRepeats : (librarySaved?.suiteRepeats ?? 1));
  /**
   The reboot and power-cut tests, named as not run because a cloud runner cannot cycle its guest.
   */
  const splitArmNames = splitArms
    .map(function fullName(arm: { readonly name: string }): string {
      return `${ADD_SUITE_MAIN_MODULE}::${arm.name}`;
    },)
    .filter(function selected(name: string,): boolean {
      return saved.names
        .includes(name,);
    },);
  /**
   Every test name a result row named, in log order, so the archive comparison sees repeats and gaps.
   */
  const ranNames: string[] = [];
  for (const part of parts) {
    if (part.text === undefined)
      continue;
    ranNames.push(...resultNamesOfLog(part.text,),);
  }
  /**
   Mismatches between rows and archive, thrown because a silent gap would read as a pass.
   */
  const coverageProblems = addSuiteCoverageProblemsOf({
    expectedNames,
    ranNames,
    expectedRuns: suiteRepeats,
  },);
  /**
   The merged log and its failed and never-ran names, the words the check job prints and judges.
   */
  const merged = mergeAddSuiteLogs({
    parts,
    expectedNames,
    wholeTestCount: saved.wholeNames
      .length + (librarySaved?.wholeNames
        .length ?? 0),
    splitArmNames,
    elapsedSeconds: 0,
    ...((accountFailure === '') ? {} : {
      accountFailure,
      accountName: ACCOUNT_TEST_NAME,
    }),
  },);
  printEndLines({
    timings: [],
    logText: merged.text,
  },);
  if (coverageProblems.length > 0)
    throw new Error(`the add suite's ran names do not match the archive's names: ${coverageProblems.join('; ',)}`,);
  if ((accountFailure !== '') && (!merged.failedNames
    .includes(ACCOUNT_TEST_NAME,)))
    throw new Error(`the delegated account arm failed: ${accountFailure}`,);
  if (merged.neverRanNames
    .length
    > 0)
    throw new Error(`the add suite was cut off and ${String(merged.neverRanNames
      .length,)} tests never ran: ${merged.neverRanNames
        .join(', ',)}`,);
  if (merged.failedNames
    .length
    > 0)
    throw new Error(`the add suite failed ${String(merged.failedNames
      .length,)} tests: ${merged.failedNames
        .join(', ',)}`,);
}

//endregion The last check job
