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
] as const;

/**
 The guest modules whose join waits on a program fault, with what a person meets.
 */
export const NOT_YET_JOINED_GUEST_MODULES: readonly {
  readonly name: string;
  readonly reason: string;
}[] = [
  {
    name: 'zfs_grammar_commands_guest',
    reason: 'cancel-worktree-removal on a slot no removal touched returned status 0 and said the removal was already cancelled; the test expects status 2 and the sentence that the slot is not being removed',
  },
  {
    name: 'zfs_step9_m_arms',
    reason: 'm3_private_bind, m4_unbind_and_rmdir and m6_interruption_and_cleanup fail with move_clone errno 22 Invalid argument, and m7_two_removals refuses with no staging claim and no destruction plan instead of unmounting',
  },
  {
    name: 'zfs_enclosed_unit_guest',
    reason: 'on a GitHub runner the enclosed systemd unit started by systemd-run reports its main process working folder as / instead of the other worktree, so the arm fails before the removal runs',
  },
  {
    name: 'zfs_removal_slot_unmount_guest',
    reason: 'after the handler answers a cut removal unmount, the forced retry refuses with another command still owns the staging claim naming the test process, so the retry the test expects to finish does not',
  },
  {
    name: 'zfs_holder_scan_guest',
    reason: 'the cached OpenZFS userspace on the GitHub runner has no /sbin/mount.zfs helper, so the holder scan python task fails with FileNotFoundError before the scan runs',
  },
];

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
 The `test(<module>::)` terms that list the selected modules with nextest.

 @returns the nextest filterset expression selecting every selected module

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
 Whether a full nextest name belongs to a selected module.

 @param name - a full nextest test name

 @returns whether the add suite selects the name

 @example
 ```ts
 isAddSuiteTestName('zfs_add_guest::a_test');
 ```
 */
export function isAddSuiteTestName(name: string,): boolean {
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
  for (const { name: module, } of ADD_SUITE_MODULES) {
    if (name.startsWith(`${module}::`,))
      return name.slice(module.length + 2,);
  }
  return name;
}

//endregion The selected modules
