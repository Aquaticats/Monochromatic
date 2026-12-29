// Holding the last check job's verdicts on the library build, share and tests.
//
// What:  runs the add-suite check against disposable plan and log folders with a complete run,
//        then with the library build plan missing.
// Why:   the last job is the one result, so a missing library build must turn it red.

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  REMOVAL_LINEAGE_ARM_SHARE_LOG_FOLDER,
  REMOVAL_LINEAGE_ARM_TEST_NAMES,
} from './the-add-suite-selected-modules.ts';
import {
  runThisMachineAddSuiteCheck,
} from './the-add-suite-on-this-machine-check.ts';
import {
  SUITE_PLAN_FILE,
} from './the-add-suite-on-this-machine.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 The present share's test name in the green fixture logs, taken from the measured add suite.
 */
const PRESENT_TEST_NAME = 'zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts';

/**
 The present share's log folder in the check's downloaded logs folder.
 */
const PRESENT_SHARE_LOG_FOLDER = 'suite-share-0';

/**
 The module label the present share carries.
 */
const PRESENT_SHARE_MODULE = 'add-family';

/**
 The module label the library share carries.
 */
const LIBRARY_SHARE_MODULE = 'removal_lineage_arms';

/**
 The subject named by a failed control.
 */
const SUBJECT = 'the add-suite check';

//endregion Constants

//region The fixture

/**
 One run's check folders and what the fixture leaves out.
 */
type LibraryCheckFixture = {
  readonly folder: string;
  readonly omitLibraryBuild?: boolean;
  readonly omitLibraryShare?: boolean;
  readonly omitLibraryTest?: boolean;
};

/**
 The saved plan text for one share with the given tests.

 @param names - the test names the share holds

 @param module - the share's module label

 @returns the saved suite plan JSON text

 @example
 ```ts
 savedPlanText({ names: ['zfs_add_guest::a'], module: 'add-family' });
 ```
 */
function savedPlanText({
  names,
  module,
}: {
  readonly names: readonly string[];
  readonly module: string;
},): string {
  return `${JSON.stringify({
    shareCount: (module === PRESENT_SHARE_MODULE) ? 1 : 0,
    accountSelected: false,
    suiteRepeats: 1,
    testNames: (module === PRESENT_SHARE_MODULE) ? [...names,] : [],
    names,
    wholeNames: names,
    shares: [
      {
        index: 0,
        module,
        names,
      },
    ],
  },)}\n`;
}

/**
 Write one check fixture under a folder of its own.

 @param fixture - the fixture folder and what it leaves out

 @returns the options the check reads, and no verdict

 @example
 ```ts
 await writeLibraryCheckFixture({ folder: '/work/green' });
 ```
 */
async function writeLibraryCheckFixture({
  folder,
  omitLibraryBuild = false,
  omitLibraryShare = false,
  omitLibraryTest = false,
}: LibraryCheckFixture,): Promise<{
  readonly addTestsBuildDir: string;
  readonly libraryTestsBuildDir: string;
  readonly suiteLogsDir: string;
  readonly suiteOnly: string;
}> {
  /**
   The present build folder holding its saved plan.
   */
  const addTestsBuildDir = join(folder, 'add-tests-build',);
  /**
   The library build folder holding its saved plan.
   */
  const libraryTestsBuildDir = join(folder, 'library-tests-build',);
  /**
   The downloaded share logs folder.
   */
  const suiteLogsDir = join(folder, 'suite-logs',);
  /**
   The present share's log folder.
   */
  const presentLogFolder = join(suiteLogsDir, PRESENT_SHARE_LOG_FOLDER,);
  /**
   The library share's log folder.
   */
  const libraryLogFolder = join(suiteLogsDir, REMOVAL_LINEAGE_ARM_SHARE_LOG_FOLDER,);
  await Promise.all([
    mkdir(addTestsBuildDir, { recursive: true, },),
    mkdir(libraryTestsBuildDir, { recursive: true, },),
    mkdir(presentLogFolder, { recursive: true, },),
    mkdir(libraryLogFolder, { recursive: true, },),
  ],);
  await writeFile(
    join(addTestsBuildDir, SUITE_PLAN_FILE,),
    savedPlanText({
      names: [PRESENT_TEST_NAME,],
      module: PRESENT_SHARE_MODULE,
    },),
  );
  await writeFile(
    join(presentLogFolder, 'step10-suite.log',),
    `        PASS [   1.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${PRESENT_TEST_NAME}\n`,
  );
  if (!omitLibraryBuild) {
    await writeFile(
      join(libraryTestsBuildDir, SUITE_PLAN_FILE,),
      savedPlanText({
        names: REMOVAL_LINEAGE_ARM_TEST_NAMES,
        module: LIBRARY_SHARE_MODULE,
      },),
    );
  }
  if (!omitLibraryShare) {
    /**
     The library arm names the fixture log prints as passing.
     */
    const printed = omitLibraryTest
      ? REMOVAL_LINEAGE_ARM_TEST_NAMES.slice(1,)
      : REMOVAL_LINEAGE_ARM_TEST_NAMES;
    await writeFile(
      join(libraryLogFolder, 'step10-suite.log',),
      `${printed.map(function passRow(name: string,): string {
        return `        PASS [   1.000s] (  1/1) monochromatic-git-policy-cli ${name}`;
      },).join('\n',)}\n`,
    );
  }
  return {
    addTestsBuildDir,
    libraryTestsBuildDir,
    suiteLogsDir,
    suiteOnly: '',
  };
}

/**
 Run the last check against one fixture and answer whether it refused and what it said.

 @param fixture - the fixture folder and what it leaves out

 @returns whether the check threw and its message

 @example
 ```ts
 await verdictOf({ folder: '/work/missing-library-build', omitLibraryBuild: true });
 ```
 */
async function verdictOf(fixture: LibraryCheckFixture,): Promise<{
  readonly refused: boolean;
  readonly said: string;
}> {
  /**
   The options the check reads for this fixture.
   */
  const options = await writeLibraryCheckFixture(fixture,);
  try {
    await runThisMachineAddSuiteCheck(options,);
    return { refused: false, said: '', };
  }
  catch (caught: unknown) {
    return { refused: true, said: String(caught,), };
  }
}

//endregion The fixture

//region The controls

/**
 Hold the last check's library controls.

 @param folder - the check's own home folder, under which each fixture works

 @example
 ```ts
 await holdTheAddSuiteLibraryCheckClaims({ folder });
 ```
 */
export async function holdTheAddSuiteLibraryCheckClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   How many fixtures this call has made, so each gets its own folder.
   */
  let sequence = 0;
  /**
   Make one fixture folder of its own under this check's home.

   @param name - the fixture's name
   @returns the fixture folder
   */
  async function fixtureFolder(name: string,): Promise<string> {
    sequence += 1;
    /**
     The fixture's folder, unique in this check's home.
     */
    const made = join(folder, 'library-check', `${String(sequence,)}-${name}`,);
    await mkdir(made, { recursive: true, },);
    return made;
  }
  /**
   The complete run's verdict.
   */
  const complete = await verdictOf({ folder: await fixtureFolder('complete',), },);
  hold({
    claim: 'a complete present and library run passes the last check',
    holds: !complete.refused,
    subject: SUBJECT,
  },);
  /**
   The missing-library-build verdict.
   */
  const missingBuild = await verdictOf({
    folder: await fixtureFolder('missing-library-build',),
    omitLibraryBuild: true,
  },);
  hold({
    claim: 'a missing library build plan turns the last check red and names the library tests build',
    holds: missingBuild.refused
      && missingBuild.said.includes('library tests build',)
      && missingBuild.said.includes(SUITE_PLAN_FILE,),
    subject: SUBJECT,
  },);
  /**
   The missing-library-share verdict.
   */
  const missingShare = await verdictOf({
    folder: await fixtureFolder('missing-library-share',),
    omitLibraryShare: true,
  },);
  hold({
    claim: 'a missing library share log turns the last check red and names the library share',
    holds: missingShare.refused
      && missingShare.said.includes('library share',)
      && missingShare.said.includes(REMOVAL_LINEAGE_ARM_SHARE_LOG_FOLDER,),
    subject: SUBJECT,
  },);
  /**
   The missing-library-test verdict.
   */
  const missingTest = await verdictOf({
    folder: await fixtureFolder('missing-library-test',),
    omitLibraryTest: true,
  },);
  /**
   The library arm whose PASS row the fixture Leaves out.
   */
  const omittedArm = REMOVAL_LINEAGE_ARM_TEST_NAMES[0] ?? '';
  hold({
    claim: 'a library arm with no PASS row turns the last check red and names that arm',
    holds: missingTest.refused && missingTest.said.includes(omittedArm,),
    subject: SUBJECT,
  },);
}

//endregion The controls
