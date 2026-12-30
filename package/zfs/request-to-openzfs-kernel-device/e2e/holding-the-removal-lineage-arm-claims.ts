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
import { theWorkflowChoosesTheLibraryFor, } from './the-workflow-chooses-the-library-program.ts';
import { addSuitePlanOf, } from './the-add-suite-share-plan.ts';
import { mergeAddSuiteLogs, } from './the-add-suite-split-across-guests.ts';
import { resultNamesOfLog, } from './the-add-suite-result-rows.ts';
import {
  joinedModuleEnvironmentWords,
} from './the-step-10-arm-paths.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 The removal-lineage library arm names the archive list and the workflow select.
 */
const REMOVAL_LINEAGE_ARM_NAMES: readonly string[] = [
  'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_guest_arm_tests::the_removal_lineage_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume_guest_arm_tests::the_removal_resume_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction_guest_arm_tests::the_removal_destruction_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_guest_arm_tests::the_removal_completion_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancel_command_guest_arm_tests::the_cancel_command_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_guest_arm_tests::the_removal_finish_pass_guest_arms',
  'the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::guest_tests::the_propagation_guest_arm_tests',
  'the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::origin_verdict::live_tests::the_deferred_origin_guest_arms',
  'removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_test_modules_of_the_forced_removals_arm::the_forced_act_guest_arms::the_forced_act_guest_arm_tests',
  'removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_test_modules_of_the_forced_removals_arm::the_forced_act_guest_arms_release::the_forced_act_guest_arm_release_tests',
  'removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::snapshot_batch_arm_one_request_destroys_the_whole_set',
  'removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::snapshot_batch_arm_a_hold_names_one_and_leaves_the_others_unsettled',
  'removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::snapshot_batch_arm_a_budget_splits_the_set_across_requests',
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
  'CLI_GIT_ZFS_PROPAGATION_GUEST=a-guest',
  'CLI_GIT_ZFS_PROPAGATION_POOL=zfsstep18propagation',
  'CLI_GIT_ZFS_PROPAGATION_CHECKOUT=/var/lib/zfs-step-18-propagation-fixture/checkout',
  'CLI_GIT_ZFS_PROPAGATION_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_DEFERRED_ORIGIN_GUEST=a-guest',
  'CLI_GIT_ZFS_DEFERRED_ORIGIN_POOL=zfsstep18deferredorigin',
  'CLI_GIT_ZFS_DEFERRED_ORIGIN_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_DEFERRED_ORIGIN_ROOT=/var/lib/zfs-step-18-deferred-origin-fixture',
  'CLI_GIT_ZFS_FORCED_ACT_GUEST=a-guest',
  'CLI_GIT_ZFS_FORCED_ACT_POOL=zfsstep18forcedactmain',
  'CLI_GIT_ZFS_FORCED_ACT_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_FORCED_ACT_ROOT=/var/lib/zfs-step-18-forced-act-main-fixture',
  'CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=/run/systemd/journal/socket',
  'CLI_GIT_ZFS_FORCED_ACT_RELEASE_GUEST=a-guest',
  'CLI_GIT_ZFS_FORCED_ACT_RELEASE_POOL=zfsstep18forcedactrelease',
  'CLI_GIT_ZFS_FORCED_ACT_RELEASE_PREFIX=/opt/openzfs-2.4.4',
  'CLI_GIT_ZFS_FORCED_ACT_RELEASE_ROOT=/var/lib/zfs-step-18-forced-act-release-fixture',
  'MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_GUEST=a-guest',
  'MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_SBIN=/opt/openzfs-2.4.4/sbin',
  'MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_ONE_REQUEST_POOL=zfsstep16onerequest',
  'MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_ONE_REQUEST_ROOT=/var/lib/zfs-step-16-one-request-fixture',
  'MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_HOLD_POOL=zfsstep16ahold',
  'MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_HOLD_ROOT=/var/lib/zfs-step-16-a-hold-fixture',
  'MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_BUDGET_POOL=zfsstep16abudget',
  'MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_BUDGET_ROOT=/var/lib/zfs-step-16-a-budget-fixture',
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
 Whether a suite-only word naming any removal-lineage arm selects only that arm for its share.

 @returns whether the narrowed plan holds that one arm in one share

 @example
 ```ts
 suiteOnlyWordSelectsOneRemovalArm(); // true
 ```
 */
function suiteOnlyWordSelectsOneRemovalArm(): boolean {
  return REMOVAL_LINEAGE_ARM_NAMES.every(function eachArm(named: string,): boolean {
    /**
     The short function name the suite-only word spells.
     */
    const word = named.slice(named.lastIndexOf('::',) + 2,);
    /**
     The narrowed plan, with the joined switch the workflow sets for a non-empty word.
     */
    const plan = addSuitePlanOf({
      listJson: REMOVAL_LINEAGE_LIST,
      suiteOnly: word,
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
  },);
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
 Whether each removal-lineage arm gets a pool and a folder of its own.

 @returns whether the share names a distinct pool and folder for every arm

 @example
 ```ts
 eachArmHasItsOwnPoolAndFolder(); // true
 ```
 */
function eachArmHasItsOwnPoolAndFolder(): boolean {
  /**
   The environment assignments the removal-lineage share receives.
   */
  const words = joinedModuleEnvironmentWords({
    module: REMOVAL_LINEAGE_ARM_MODULE,
    hostname: 'a-guest',
    sbin: '/opt/openzfs-2.4.4/sbin',
  },);
  /**
   The pool and folder values keyed by their variable names.
   */
  const values = new Map<string, string>();
  for (const word of words) {
    /**
     Where the variable name ends and its value starts.
     */
    const equals = word.indexOf('=',);
    /**
     The variable name before the equals sign.
     */
    const name = word.slice(
      0,
      equals,
    );
    /**
     The assigned value after the equals sign.
     */
    const value = word.slice(
      equals + 1,
    );
    values.set(
      name,
      value,
    );
  }
  /**
   The pool values of every arm.
   */
  const pools: string[] = [];
  /**
   The folder values of every arm.
   */
  const folders: string[] = [];
  for (const [name, value,] of values) {
    if (name.endsWith('_POOL',))
      pools.push(value,);
    if (name.endsWith('_ROOT',) || name.endsWith('_CHECKOUT',))
      folders.push(value,);
  }
  return (pools.length === REMOVAL_LINEAGE_ARM_NAMES.length)
    && (folders.length === REMOVAL_LINEAGE_ARM_NAMES.length)
    && (new Set(pools,).size === pools.length)
    && (new Set(folders,).size === folders.length);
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
    claim: 'a suite-only word naming any removal-lineage arm selects only that arm for its share',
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
    claim: 'the workflow chooses the library program for a suite-only word that names any removal-lineage arm',
    holds: await theWorkflowChoosesTheLibraryFor(REMOVAL_LINEAGE_ARM_NAMES,),
  },);
  hold({
    claim: 'each removal-lineage arm gets a pool and a folder no other arm names',
    holds: eachArmHasItsOwnPoolAndFolder(),
  },);
  hold({
    claim: 'a library suite result row names its arm and an arm that printed SKIPPED is failed',
    holds: libraryRowAndSkipAreRead(),
  },);
  await holdTheAddSuiteLibraryCheckClaims({ folder, },);
}

//endregion The claims
