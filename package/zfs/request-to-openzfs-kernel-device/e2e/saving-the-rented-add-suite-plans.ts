// Writing the split suite plans the last check reads from the one list the rented suite built.
//
// What:  reads the combined add-suite list the rented archive machine pulled into the build folder and writes the
//        present plan into `--add-tests-build-dir` and the library plan into `--library-tests-build-dir`, in the same
//        saved-plan shape the GitHub build jobs write, so the same last check judges a rented run's logs.
// Why separate plans: the rented suite builds one archive for both test programs, while the last check reads one plan
//        per program; the two selections are the plan the workflow's job selection makes.

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  PULLED_LIST_JSON,
} from './moving-the-fetched-add-tests-files.ts';
import {
  addSuitePlanOf,
  includeJoinedModulesOf,
  type AddSuitePlan,
  suiteOnlyWordOf,
} from './the-add-suite-share-plan.ts';
import {
  suiteOnlySelectsLibraryProgram,
  suiteOnlySelectsPresentProgram,
} from './the-add-suite-selected-modules.ts';
import {
  SUITE_PLAN_FILE,
  type SavedSuitePlan,
} from './the-add-suite-on-this-machine.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

//region Constants

/**
 The mode every plan file this step writes is given.
 */
const LOG_FILE_MODE = 0o600;

/**
 The archive build folder held no test list.
 */
const NO_TEST_LIST: unique symbol = Symbol('the archive build folder held no test list');

//endregion Constants

//region Writing the plans

/**
 Form the saved plan shape from one plan and its repeat count.

 @param plan - the plan from the one archive list

 @param suiteRepeats - how many times each selected test runs

 @returns the saved plan written for the last check
 */
function savedPlanOf({
  plan,
  suiteRepeats,
}: {
  readonly plan: AddSuitePlan;
  readonly suiteRepeats: number;
},): SavedSuitePlan {
  return {
    shareCount: plan.shareCount,
    accountSelected: plan.accountSelected,
    suiteRepeats,
    testNames: plan.testNames,
    names: plan.names,
    wholeNames: plan.wholeNames,
    shares: plan.shares,
  };
}

/**
 Write one saved plan into its build folder.

 @param buildDirectory - folder the last check downloads the plan from

 @param saved - the saved plan text

 @returns the written path
 */
async function writeSavedPlan({
  buildDirectory,
  saved,
}: {
  readonly buildDirectory: string;
  readonly saved: SavedSuitePlan;
},): Promise<string> {
  await mkdir(
    buildDirectory,
    { recursive: true, },
  );
  /**
   Path of the saved plan under its build folder.
   */
  const path = join(
    buildDirectory,
    SUITE_PLAN_FILE,
  );
  await writeFile(
    path,
    `${JSON.stringify(saved,)}\n`,
    { mode: LOG_FILE_MODE, },
  );
  return path;
}

/**
 Read the archive list text, or the absence marker when the build folder holds no list.

 @param path - path of the list JSON in the build folder

 @returns the list text, or {@link NO_TEST_LIST} when the file is absent

 @throws Error when the file could not be read for another reason

 @example
 ```ts
 await readListOrNothing('/work/add-tests-list.json');
 ```
 */
async function readListOrNothing(path: string,): Promise<string | typeof NO_TEST_LIST> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    if (!('code' in error))
      throw error;
    if (error.code !== 'ENOENT')
      throw error;
    return NO_TEST_LIST;
  }
}

/**
 Write the present and library saved plans from the combined rented archive list.

 @param options - the run's options, naming the build folders, narrowing word and repeat count

 @throws Error when a build folder the selected plan needs is absent

 @example
 ```ts
 await saveRentedSuiteSplitPlans(options);
 ```
 */
export async function saveRentedSuiteSplitPlans(options: Options,): Promise<void> {
  if (options.addTestsBuildDir === undefined)
    throw new Error('saving the rented suite plans needs --add-tests-build-dir <directory>',);
  /**
   The combined archive list the rented machine pulled back, or the absence marker.
   */
  const list = await readListOrNothing(
    join(
      options.addTestsBuildDir,
      PULLED_LIST_JSON,
    ),
  );
  if (list === NO_TEST_LIST) {
    console.log(`zfs add suite: no ${PULLED_LIST_JSON} in '${options.addTestsBuildDir}', so the archive build pulled no test list and no split plan is written`,);
    return;
  }
  /**
   The combined archive list text.
   */
  const listJson = list;
  /**
   The narrowing word the plan and the shares used.
   */
  const suiteOnly = suiteOnlyWordOf(((options.suiteOnly === undefined) ? {} : { explicit: options.suiteOnly, }),);
  /**
   Whether joined modules outside the add family are part of the plan.
   */
  const includeJoined = includeJoinedModulesOf({
    ...((options.includeJoined === undefined) ? {} : { explicit: options.includeJoined, }),
    suiteOnly,
  },);
  /**
   How many times each selected test runs.
   */
  const suiteRepeats = options.suiteRepeats ?? 1;
  if (suiteOnlySelectsPresentProgram(suiteOnly,)) {
    /**
     The present program's plan from the combined list.
     */
    const presentPlan = addSuitePlanOf({
      listJson,
      includeJoined,
      includePresentProgram: true,
      includeLibraryProgram: false,
      ...((suiteOnly === '') ? {} : { suiteOnly, }),
    },);
    await writeSavedPlan({
      buildDirectory: options.addTestsBuildDir,
      saved: savedPlanOf({
        plan: presentPlan,
        suiteRepeats,
      },),
    },);
  }
  if (suiteOnlySelectsLibraryProgram(suiteOnly,)) {
    if ((options.libraryTestsBuildDir === undefined) || (options.libraryTestsBuildDir === ''))
      throw new Error('saving the rented suite plans needs --library-tests-build-dir <directory> when the library arms are selected',);
    /**
     The removal-lineage library program's plan from the combined list.
     */
    const libraryPlan = addSuitePlanOf({
      listJson,
      includeJoined,
      includePresentProgram: false,
      includeLibraryProgram: true,
      ...((suiteOnly === '') ? {} : { suiteOnly, }),
    },);
    await writeSavedPlan({
      buildDirectory: options.libraryTestsBuildDir,
      saved: savedPlanOf({
        plan: libraryPlan,
        suiteRepeats,
      },),
    },);
  }
  console.log(`zfs add suite: wrote the split suite plans from '${options.addTestsBuildDir}'`,);
}

//endregion Writing the plans
