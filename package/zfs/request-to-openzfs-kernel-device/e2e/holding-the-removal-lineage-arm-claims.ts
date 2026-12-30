// Holding the removal-lineage library arm claims: the archive list, plan, share, variables, result rows and skips.

import {
  addSuiteTestNamesFromListJson,
} from './reading-the-add-suite-test-names-from-a-list.ts';
import {
  addSuiteAllListFilterset,
  addSuiteLibraryListFilterset,
  addSuiteListFilterset,
  addSuiteMeasuredKeyOf,
  isAddSuiteTestName,
  suiteOnlySelectsLibraryProgram,
  suiteOnlySelectsPresentProgram,
} from './the-add-suite-selected-modules.ts';
import {
  holdTheAddSuiteLibraryCheckClaims,
} from './holding-the-add-suite-library-check-claims.ts';
import {
  addSuitePlanOf,
} from './the-add-suite-share-plan.ts';
import {
  mergeAddSuiteLogs,
} from './the-add-suite-split-across-guests.ts';
import {
  resultNamesOfLog,
} from './the-add-suite-result-rows.ts';
import {
  joinedModuleEnvironmentWords,
} from './the-step-10-arm-paths.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 The removal-lineage library arm names, copied from `package/git-policy/cli.e2e/fixtures/guest-removal-lineage/arms.json`, `table` (captureRevision `6e6ed82e785153f75c33eebc1f583f51b9fa46b2`).
 */
const REMOVAL_LINEAGE_ARM_NAMES: readonly string[] = [
  'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_guest_arm_tests::the_removal_lineage_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume_guest_arm_tests::the_removal_resume_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction_guest_arm_tests::the_removal_destruction_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_guest_arm_tests::the_removal_completion_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancel_command_guest_arm_tests::the_cancel_command_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_guest_arm_tests::the_removal_finish_pass_guest_arms',
];

/**
 The module label the removal-lineage arm share carries.
 */
const REMOVAL_LINEAGE_ARM_MODULE = 'removal_lineage_arms';

/**
 One add-family test that shares the sample archive list with the removal-lineage arms.
 */
const SAMPLE_ADD_TEST = 'zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts';

/**
 The archive list JSON holding one add-family suite and the removal-lineage library suite.
 */
const REMOVAL_LINEAGE_LIST = JSON.stringify({
  'rust-suites': {
    'monochromatic-git-policy-cli::native_binary': {
      testcases: {
        [SAMPLE_ADD_TEST]: {},
      },
    },
    'monochromatic-git-policy-cli': {
      testcases: Object.fromEntries(REMOVAL_LINEAGE_ARM_NAMES.map(function oneCase(name: string,): readonly [
        string,
        object
      ] {
        return [
          name,
          {},
        ];
      },),),
    },
  },
},);

/**
 The summary time the merge claims report.
 */
const SAMPLE_ELAPSED_SECONDS = 3;

/**
 The nextest PASS row of the removal lineage arm, copied from `package/git-policy/cli.e2e/fixtures/guest-removal-lineage/arms.json`, `armOutcomes` case `passed-status` (captureRevision `6e6ed82e785153f75c33eebc1f583f51b9fa46b2`).
 */
const CAPTURED_LIBRARY_PASS_ROW = `        PASS [   0.003s] (2/3) monochromatic-git-policy-cli ${REMOVAL_LINEAGE_ARM_NAMES[0] ?? ''}`;

/**
 The SKIPPED line the lineage fixture prints when its guest variable is unset, built from `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_live_fixtures_tests.rs:139`.
 */
const LINEAGE_SKIPPED_LINE = 'SKIPPED the_removal_lineage_guest_arms: CLI_GIT_ZFS_REMOVAL_LINEAGE_GUEST is not set, so this machine has no guest fixture and no live arm ran';

/**
 The environment words every removal-lineage arm reads, from the cli.e2e driver's arm script and the tests' defaults.
 */
const REMOVAL_LINEAGE_ENVIRONMENT_WORDS: readonly string[] = [
  'CLI_GIT_ZFS_REMOVAL_LINEAGE_GUEST=a-guest',
  'CLI_GIT_ZFS_REMOVAL_LINEAGE_POOL=zfsstep14',
  'CLI_GIT_ZFS_REMOVAL_LINEAGE_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_REMOVAL_LINEAGE_ROOT=/var/lib/zfs-step-14-fixture',
  'CLI_GIT_ZFS_REMOVAL_RESUME_GUEST=a-guest',
  'CLI_GIT_ZFS_REMOVAL_RESUME_POOL=zfsstep14resume',
  'CLI_GIT_ZFS_REMOVAL_RESUME_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_REMOVAL_RESUME_ROOT=/var/lib/zfs-step-14-resume-fixture',
  'CLI_GIT_ZFS_REMOVAL_DESTRUCTION_GUEST=a-guest',
  'CLI_GIT_ZFS_REMOVAL_DESTRUCTION_POOL=zfsstep15destruction',
  'CLI_GIT_ZFS_REMOVAL_DESTRUCTION_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_REMOVAL_DESTRUCTION_ROOT=/var/lib/zfs-step-15-destruction-fixture',
  'CLI_GIT_ZFS_REMOVAL_COMPLETION_GUEST=a-guest',
  'CLI_GIT_ZFS_REMOVAL_COMPLETION_POOL=zfsstep16completion',
  'CLI_GIT_ZFS_REMOVAL_COMPLETION_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_REMOVAL_COMPLETION_ROOT=/var/lib/zfs-step-16-completion-fixture',
  'CLI_GIT_ZFS_CANCEL_GUEST=a-guest',
  'CLI_GIT_ZFS_CANCEL_POOL=zfsstep17cancel',
  'CLI_GIT_ZFS_CANCEL_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_CANCEL_ROOT=/var/lib/zfs-step-17-cancel-fixture',
  'CLI_GIT_ZFS_REMOVAL_FINISH_GUEST=a-guest',
  'CLI_GIT_ZFS_REMOVAL_FINISH_POOL=zfsstep16finish',
  'CLI_GIT_ZFS_REMOVAL_FINISH_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_REMOVAL_FINISH_ROOT=/var/lib/zfs-step-16-finish-fixture',
];

//endregion Constants

//region The claims

/**
 Whether every removal-lineage test name is in the list and the plan of the ordinary manual run.

 @returns whether the list, plan and share take in every removal-lineage name

 @example
 ```ts
 ordinaryPlanHoldsRemovalArms(); // true
 ```
 */
function ordinaryPlanHoldsRemovalArms(): boolean {
  /**
   The names the archive list reader answers.
   */
  const listed = addSuiteTestNamesFromListJson(REMOVAL_LINEAGE_LIST,);
  if (!REMOVAL_LINEAGE_ARM_NAMES.every(function listedName(name: string,): boolean {
    return listed.includes(name,);
  },))
    return false;
  /**
   The ordinary manual plan, which runs without joined modules.
   */
  const plan = addSuitePlanOf({ listJson: REMOVAL_LINEAGE_LIST, },);
  /**
   The plan's one removal-lineage share, when present.
   */
  const share = plan.shares
    .find(function named(entry: { readonly module: string },): boolean {
      return entry.module === REMOVAL_LINEAGE_ARM_MODULE;
    },);
  if (share === undefined)
    return false;
  return REMOVAL_LINEAGE_ARM_NAMES.every(function plannedName(name: string,): boolean {
    if (!plan.names
      .includes(name,))
      return false;
    return share.names
      .includes(name,);
  },);
}

/**
 Whether a suite-only word naming one removal-lineage arm selects only that arm for its share.

 @returns whether the narrowed plan holds one arm in one share

 @example
 ```ts
 suiteOnlyWordSelectsOneRemovalArm(); // true
 ```
 */
function suiteOnlyWordSelectsOneRemovalArm(): boolean {
  /**
   The one removal-lineage arm the word names.
   */
  const named = REMOVAL_LINEAGE_ARM_NAMES.find(function resumeArm(name: string,): boolean {
    return name.endsWith('::the_removal_resume_guest_arms',);
  },);
  if (named === undefined)
    return false;
  /**
   The narrowed plan, with the joined switch the workflow sets for a non-empty word.
   */
  const plan = addSuitePlanOf({
    listJson: REMOVAL_LINEAGE_LIST,
    suiteOnly: 'the_removal_resume_guest_arms',
    includeJoined: true,
  },);
  /**
   The one share of the narrowed plan.
   */
  const [share,] = plan.shares;
  if (share === undefined)
    return false;
  if (plan.names
    .length
    !== 1)
    return false;
  if (plan.names[0] !== named)
    return false;
  if (share.module !== REMOVAL_LINEAGE_ARM_MODULE)
    return false;
  if (share.names
    .length
    !== 1)
    return false;
  return share.names[0] === named;
}

/**
 Whether the shared selection names and filterset take in every removal-lineage arm.

 @returns whether names, filterset and measured keys cover every removal-lineage arm

 @example
 ```ts
 selectionTakesRemovalArms(); // true
 ```
 */
function selectionTakesRemovalArms(): boolean {
  /**
   The library nextest list filterset.
   */
  const filterset = addSuiteLibraryListFilterset();
  /**
   The combined nextest list filterset the rented and container archives use.
   */
  const combined = addSuiteAllListFilterset();
  /**
   The present nextest list filterset, which names no library arm.
   */
  const present = addSuiteListFilterset();
  return REMOVAL_LINEAGE_ARM_NAMES.every(function selected(name: string,): boolean {
    /**
     The function name below the module path, which the measured-time map keys.
     */
    const measuredKey = name.slice(name.lastIndexOf('::',) + 2,);
    return isAddSuiteTestName(name,)
      && filterset.includes(`test(=${name})`,)
      && combined.includes(`test(=${name})`,)
      && (!present.includes(`test(=${name})`,))
      && (addSuiteMeasuredKeyOf(name,) === measuredKey);
  },);
}

/**
 Whether a suite-only word picks the library program only for an arm name and the present program for another word.

 @returns whether the word selects each program as the workflow jobs do

 @example
 ```ts
 aSuiteOnlyWordPicksItsProgram(); // true
 ```
 */
function aSuiteOnlyWordPicksItsProgram(): boolean {
  return REMOVAL_LINEAGE_ARM_NAMES.every(function armWordPicksTheLibrary(name: string,): boolean {
    /**
     The short function name of one removal-lineage library arm.
     */
    const armName = name.slice(name.lastIndexOf('::',) + 2,);
    return suiteOnlySelectsLibraryProgram(armName,)
      && (!suiteOnlySelectsPresentProgram(armName,));
  },)
    && suiteOnlySelectsLibraryProgram('',)
    && suiteOnlySelectsPresentProgram('',)
    && (!suiteOnlySelectsLibraryProgram('joined-modules',))
    && suiteOnlySelectsPresentProgram('joined-modules',);
}

/**
 Whether the joined-module environment carries every removal-lineage arm variable.

 @returns whether every variable word is assigned to the share

 @example
 ```ts
 environmentCarriesRemovalArms(); // true
 ```
 */
function environmentCarriesRemovalArms(): boolean {
  /**
   The environment assignments the removal-lineage share receives.
   */
  const words = joinedModuleEnvironmentWords({
    module: REMOVAL_LINEAGE_ARM_MODULE,
    hostname: 'a-guest',
    sbin: '/opt/openzfs-2.4.4/sbin',
  },);
  return REMOVAL_LINEAGE_ENVIRONMENT_WORDS.every(function present(word: string,): boolean {
    return words.includes(word,);
  },);
}

/**
 Whether the log reader and merge read a library suite row and fail an arm that printed SKIPPED.

 @returns whether the library row names its arm and a skipped arm fails

 @example
 ```ts
 libraryRowAndSkipAreRead(); // true
 ```
 */
function libraryRowAndSkipAreRead(): boolean {
  /**
   The full name of the library arm whose captured row the reader reads.
   */
  const [lineageName] = REMOVAL_LINEAGE_ARM_NAMES;
  if (lineageName === undefined)
    return false;
  /**
   The names the result row reader finds in the captured row.
   */
  const ranNames = resultNamesOfLog(`${CAPTURED_LIBRARY_PASS_ROW}\n`,);
  /**
   The combined log of a library arm that printed SKIPPED and still got a PASS row.
   */
  const skippedMerge = mergeAddSuiteLogs({
    parts: [
      {
        label: 'removal-lineage-arms',
        assignedNames: [lineageName,],
        text: `${LINEAGE_SKIPPED_LINE}\n${CAPTURED_LIBRARY_PASS_ROW}\n`,
      },
    ],
    expectedNames: [lineageName,],
    splitArmNames: [],
    elapsedSeconds: SAMPLE_ELAPSED_SECONDS,
  },);
  if (ranNames.length !== 1)
    return false;
  if (ranNames[0] !== lineageName)
    return false;
  if (!skippedMerge.failedNames
    .includes(lineageName,))
    return false;
  return !skippedMerge.passedNames
    .includes(lineageName,);
}

/**
 Hold the removal-lineage library arm claims and the last check's library controls.

 @param folder - the check's own home folder, under which the last check's fixtures work

 @example
 ```ts
 await holdTheRemovalLineageArmClaims({ folder });
 ```
 */
export async function holdTheRemovalLineageArmClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  hold({
    claim: 'the archive list, ordinary plan and one share take in every removal-lineage library arm',
    holds: ordinaryPlanHoldsRemovalArms(),
  },);
  hold({
    claim: 'a suite-only word naming one removal-lineage arm selects only that arm for its share',
    holds: suiteOnlyWordSelectsOneRemovalArm(),
  },);
  hold({
    claim: 'the selection name, library and combined list filtersets and measured key take in every removal-lineage arm',
    holds: selectionTakesRemovalArms(),
  },);
  hold({
    claim: 'a suite-only word naming a removal arm picks only the library program and another word picks only the present one',
    holds: aSuiteOnlyWordPicksItsProgram(),
  },);
  hold({
    claim: 'the removal-lineage share is given the guest, pool, prefix and root of every removal-lineage arm',
    holds: environmentCarriesRemovalArms(),
  },);
  hold({
    claim: 'a library suite result row names its arm and an arm that printed SKIPPED is failed',
    holds: libraryRowAndSkipAreRead(),
  },);
  await holdTheAddSuiteLibraryCheckClaims({ folder, },);
}

//endregion The claims
