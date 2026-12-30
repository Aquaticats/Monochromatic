// The native_binary guest test modules the ZFS add suite selects.
//
// What:  the module names, source files, test-name prefixes and the nextest list filterset every user of the add
//        suite reads.
// Why one place: the archive list, the plan, the narrowing word, the source list check, the rented archive script
//        and the measured-time keys must select the same modules or a test runs in none of them.

//region The selected modules

/**
 One selected guest test module of the add suite.
 */
export type AddSuiteModule = {
  readonly name: string;
  readonly sourceFile: string;
};

/**
 The guest test modules the add suite runs, in list order.
 */
export const ADD_SUITE_MODULES: readonly AddSuiteModule[] = [
  {
    name: 'zfs_add_guest',
    sourceFile: 'binary_zfs_add_guest_tests.rs',
  },
  {
    name: 'zfs_add_changed_kind_guest',
    sourceFile: 'binary_zfs_add_changed_kind_guest_tests.rs',
  },
  {
    name: 'zfs_add_large_files_guest',
    sourceFile: 'binary_zfs_add_large_files_guest_tests.rs',
  },
  {
    name: 'zfs_landed_untouched_ignored_file_guest',
    sourceFile: 'binary_zfs_landed_untouched_ignored_file_guest_tests.rs',
  },
  {
    name: 'zfs_adoption_guest',
    sourceFile: 'binary_zfs_adoption_guest_tests.rs',
  },
  {
    name: 'zfs_doctor_route_guest',
    sourceFile: 'binary_zfs_doctor_route_guest_tests.rs',
  },
  {
    name: 'zfs_enclosed_unit_guest',
    sourceFile: 'binary_zfs_enclosed_unit_guest_tests.rs',
  },
  {
    name: 'zfs_grammar_commands_guest',
    sourceFile: 'binary_zfs_grammar_commands_guest_tests.rs',
  },
  {
    name: 'zfs_holder_scan_guest',
    sourceFile: 'binary_zfs_holder_scan_guest_tests.rs',
  },
  {
    name: 'zfs_managed_lock_guest',
    sourceFile: 'binary_zfs_managed_lock_guest_tests.rs',
  },
  {
    name: 'zfs_momentary_holder_guest',
    sourceFile: 'binary_zfs_momentary_holder_guest_tests.rs',
  },
  {
    name: 'zfs_refused_removal_guest',
    sourceFile: 'binary_zfs_refused_removal_guest_tests.rs',
  },
  {
    name: 'zfs_removal_force_guest_arms',
    sourceFile: 'binary_zfs_removal_force_guest_arms_tests.rs',
  },
  {
    name: 'zfs_removal_force_guest_holders',
    sourceFile: 'binary_zfs_removal_force_guest_holders_tests.rs',
  },
  {
    name: 'zfs_removal_force_guest_lock_and_changes',
    sourceFile: 'binary_zfs_removal_force_guest_lock_and_changes_tests.rs',
  },
  {
    name: 'zfs_removal_force_guest_plan',
    sourceFile: 'binary_zfs_removal_force_guest_plan_tests.rs',
  },
  {
    name: 'zfs_removal_refusal_guest',
    sourceFile: 'binary_zfs_removal_refusal_guest_tests.rs',
  },
  {
    name: 'zfs_removal_slot_unmount_guest',
    sourceFile: 'binary_zfs_removal_slot_unmount_guest_tests.rs',
  },
  {
    name: 'zfs_shutdown_unmount_guest',
    sourceFile: 'binary_zfs_shutdown_unmount_guest_tests.rs',
  },
  {
    name: 'zfs_slot_state_guest',
    sourceFile: 'binary_zfs_slot_state_guest_tests.rs',
  },
  {
    name: 'zfs_sweep_guest',
    sourceFile: 'binary_zfs_sweep_guest_tests.rs',
  },
  {
    name: 'zfs_unmount_guest',
    sourceFile: 'binary_zfs_unmount_guest_tests.rs',
  },
  {
    name: 'zfs_lost_event_triggers_guest',
    sourceFile: 'binary_zfs_lost_event_triggers_guest_tests.rs',
  },
  {
    name: 'zfs_sanoid_coverage_guest',
    sourceFile: 'binary_zfs_sanoid_coverage_guest_tests.rs',
  },
  {
    name: 'mount_protocol_arm_tests',
    sourceFile: 'binary_zfs_mount_protocol_guest_tests.rs',
  },
  {
    name: 'clone_facts_guest_arm_tests',
    sourceFile: 'binary_zfs_clone_facts_guest_tests.rs',
  },
  {
    name: 'clone_lines_guest_arm_tests',
    sourceFile: 'binary_zfs_clone_lines_guest_tests.rs',
  },
  {
    name: 'zfs_step_21_guest',
    sourceFile: 'binary_zfs_step_21_guest_tests.rs',
  },
  {
    name: 'underlay_entry_immutable_guest_tests',
    sourceFile: 'binary_zfs_underlay_entry_immutable_guest_tests.rs',
  },
  {
    name: 'boot_unit_guest_tests',
    sourceFile: 'binary_zfs_boot_unit_guest_tests.rs',
  },
  {
    name: 'zfs_step_22_measurement',
    sourceFile: 'binary_zfs_step_22_measurement_guest_tests.rs',
  },
] as const;

/**
 The module label the removal-lineage library arms share carries.
 */
export const REMOVAL_LINEAGE_ARM_MODULE_NAME: string = 'removal_lineage_arms';

/**
 The share log folder and artifact name the removal-lineage library arms share carries.
 */
export const REMOVAL_LINEAGE_ARM_SHARE_LOG_FOLDER: string = `suite-share-${REMOVAL_LINEAGE_ARM_MODULE_NAME}`;

/**
 The full nextest names of the removal-lineage library arms, which run in the library test binary.
 */
export const REMOVAL_LINEAGE_ARM_TEST_NAMES: readonly string[] = [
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
 Whether a full nextest name belongs to the removal-lineage library arms.

 @param name - full nextest test name

 @returns whether the name is one of the removal-lineage library arms

 @example
 ```ts
 isRemovalLineageArmTestName('removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_guest_arm_tests::the_removal_lineage_guest_arms');
 ```
 */
export function isRemovalLineageArmTestName(name: string,): boolean {
  return REMOVAL_LINEAGE_ARM_TEST_NAMES.includes(name,);
}

/**
 Whether a suite-only word selects the library removal arms program, as the workflow job condition does.

 @param suiteOnly - the suite-only word, empty for the whole suite

 @returns whether the library program is built and shared for this run

 @example
 ```ts
 suiteOnlySelectsLibraryProgram('the_removal_lineage_guest_arms'); // true
 ```
 */
export function suiteOnlySelectsLibraryProgram(suiteOnly: string,): boolean {
  if (suiteOnly === '')
    return true;
  return REMOVAL_LINEAGE_ARM_TEST_NAMES.some(function namesArm(fullName: string,): boolean {
    return suiteOnly.includes(fullName.slice(fullName.lastIndexOf('::',) + 2),);
  },);
}

/**
 Whether a suite-only word selects the present native_binary program, as the workflow job condition does.

 @param suiteOnly - the suite-only word, empty for the whole suite

 @returns whether the present program is built and shared for this run

 @example
 ```ts
 suiteOnlySelectsPresentProgram('zfs_add_guest'); // true
 ```
 */
export function suiteOnlySelectsPresentProgram(suiteOnly: string,): boolean {
  return (suiteOnly === '') || (!suiteOnlySelectsLibraryProgram(suiteOnly,));
}

/**
 The guest modules selected only when a suite-only word names them, never by the ordinary or joined plan.
 */
export const MEASUREMENT_ONLY_MODULE_NAMES: readonly string[] = [
  'zfs_step_22_measurement',
];

/**
 Whether a full nextest name belongs to a measurement-only module.

 @param name - a full nextest test name

 @returns whether the name belongs to a measurement-only module

 @example
 ```ts
 isMeasurementOnlyTestName('zfs_step_22_measurement::the_step_22_guest_measurements');
 ```
 */
export function isMeasurementOnlyTestName(name: string,): boolean {
  return MEASUREMENT_ONLY_MODULE_NAMES.some(function namesModule(module: string,): boolean {
    return name.startsWith(`${module}::`,);
  },);
}

/**
 The guest modules whose join waits on a program fault, with what a person meets.
 */
export const NOT_YET_JOINED_GUEST_MODULES: readonly {
  readonly name: string;
  readonly reason: string;
}[] = [];

/**
 The add family's module names, whose tests share the add-family shares as before.
 */
export const ADD_FAMILY_MODULE_NAMES: readonly string[] = [
  'zfs_add_guest',
  'zfs_add_changed_kind_guest',
  'zfs_add_large_files_guest',
  'zfs_landed_untouched_ignored_file_guest',
];

/**
 The module holding the ordinary add tests and the delegated account test.
 */
export const ADD_SUITE_MAIN_MODULE: string = (function mainModule(): string {
  /**
   The first selected module's name.
   */
  const [first,] = ADD_SUITE_MODULES;
  if (first === undefined)
    throw new Error('the add suite selection names no module',);
  return first.name;
})();

/**
 The `test(<module>::)` terms that list the selected present modules with nextest.

 @returns the nextest filterset expression selecting every selected present module

 @example
 ```ts
 addSuiteListFilterset();
 ```
 */
export function addSuiteListFilterset(): string {
  return ADD_SUITE_MODULES
    .map(function moduleTerm({ name, }: AddSuiteModule,): string {
      return `test(${name}::)`;
    },)
    .join(' | ',);
}

/**
 The `test(=<name>)` terms that list the removal-lineage library arms with nextest.

 @returns the nextest filterset expression selecting every removal-lineage library arm

 @example
 ```ts
 addSuiteLibraryListFilterset();
 ```
 */
export function addSuiteLibraryListFilterset(): string {
  return REMOVAL_LINEAGE_ARM_TEST_NAMES
    .map(function removalArmTerm(name: string,): string {
      return `test(=${name})`;
    },)
    .join(' | ',);
}

/**
 The nextest list filterset selecting the present modules and the removal-lineage library arms.

 @returns both filtersets joined as one expression

 @example
 ```ts
 addSuiteAllListFilterset();
 ```
 */
export function addSuiteAllListFilterset(): string {
  return [
    addSuiteListFilterset(),
    addSuiteLibraryListFilterset(),
  ].join(' | ',);
}

/**
 Whether a full nextest name belongs to a selected module.

 @param name - a full nextest test name

 @returns whether the add suite selects the name

 @example
 ```ts
 isAddSuiteTestName('zfs_add_guest::a_test');
 ```
 */
export function isAddSuiteTestName(name: string,): boolean {
  if (isRemovalLineageArmTestName(name,))
    return true;
  for (const { name: module, } of ADD_SUITE_MODULES) {
    if (name.startsWith(`${module}::`,))
      return true;
  }
  return false;
}

/**
 The measured-time key of a full nextest name, without its selected module prefix.

 @param name - a full nextest test name

 @returns the name below its module prefix, unchanged when no selected module owns it

 @example
 ```ts
 addSuiteMeasuredKeyOf('zfs_add_guest::a_test');
 ```
 */
export function addSuiteMeasuredKeyOf(name: string,): string {
  if (isRemovalLineageArmTestName(name,))
    return name.slice(name.lastIndexOf('::',) + 2,);
  for (const { name: module, } of ADD_SUITE_MODULES) {
    if (name.startsWith(`${module}::`,))
      return name.slice(module.length + 2,);
  }
  return name;
}

//endregion The selected modules
