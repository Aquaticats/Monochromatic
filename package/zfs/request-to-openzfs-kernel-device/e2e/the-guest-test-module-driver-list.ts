// The guest test modules another driver runs, and the check that every such module is listed.

import {
  isAddSuiteTestName,
} from './the-add-suite-selected-modules.ts';

//region Every guest test module is selected or has another driver

/**
 The source markers of a test module that asks whether this run is inside its guest.
 */
export const GUEST_TEST_GUARD_MARKERS: readonly string[] = [
  '!guest()',
  '!in_the_guest()',
  '!in_this_guest()',
  '!in_guest()',
  'std::env::var(GUEST_VARIABLE)',
  'std::env::var_os(GUEST_VARIABLE)',
];

/**
 The guest test modules whose tests another driver runs instead of the add suite.
 Every cli.e2e driver in this list is manual: no workflow or task starts one by itself.
 */
const GUEST_MODULES_RUN_ELSEWHERE: readonly {
  readonly modules: readonly string[];
  readonly driver: string;
  readonly task: string;
  readonly need?: string;
}[] = [
  {
    modules: ['zfs_step_22_measurement',],
    driver: 'measure_guest_zfs_step_22',
    task: '//package/git-policy/cli:e2e.zfs-step-22-measurements',
  },
  {
    modules: ['zfs_step_21_guest',],
    driver: 'check_guest_zfs_step_21',
    task: '//package/git-policy/cli:e2e.zfs-step-21-arms',
  },
  {
    modules: ['the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_guest_tests',],
    driver: 'check_guest_checkout_boot',
    task: '//package/git-policy/cli:e2e.zfs-checkout-boot',
    need: 'needs no restart: a systemd manager reading the fixture mount unit, but the module is a library unit test the native_binary archive does not compile; joining it needs its module compiled into the runner tests and a pool with the checkout mounted before the manager reads the plan',
  },
  {
    modules: ['the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_reboot_guest_tests',],
    driver: 'check_guest_checkout_boot',
    task: '//package/git-policy/cli:e2e.zfs-checkout-boot',
    need: 'started from the workflow by the restart job on the runner: a systemd container on the same kernel and OpenZFS module, the layout of the step 19 pool inside it, and a container stop and start with a fresh systemd and a pool export and import between the phases',
  },
  {
    modules: ['the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_immutable_guest_tests',],
    driver: 'check_guest_checkout_boot',
    task: '//package/git-policy/cli:e2e.zfs-checkout-boot',
    need: 'needs no restart: only a ZFS dataset reporting the immutable attribute, a real mount over the entry and the chattr calls, but the module is a library unit test the native_binary archive does not compile; joining it needs its module compiled into the binary archive and a prepared fixture pool',
  },
  {
    modules: ['zfs_shutdown_stop_line_guest',],
    driver: 'check_guest_checkout_boot',
    task: '//package/git-policy/cli:e2e.zfs-checkout-boot',
    need: 'needs a second boot identifier and a persistent journal listing a previous boot the scene ran in, which a container on the runner kernel cannot give because the kernel boot id stays the same; it is left on a virtual machine that boots its own kernel with OpenZFS built for it',
  },
  {
    modules: [
      'the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_guest_arm_tests',
      'the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_lines_guest_arm_tests',
    ],
    driver: 'check_guest_doctor',
    task: '//package/git-policy/cli:e2e.doctor-zfs-route',
    need: 'both modules are library unit tests the native_binary archive does not compile; joining them needs them and removal_live_fixtures compiled into the binary archive and their CLI_GIT_ZFS_CLONE_FACTS_* and CLI_GIT_ZFS_DOCTOR_REMOVAL_* environment on the runner',
  },
];

/**
 The guest test modules neither selected by the add suite nor named with another driver.

 @param modules - every guest test module path the sources hold

 @returns one sentence per module with no selection or driver entry

 @example
 ```ts
 unselectedGuestModuleProblems({ modules: ['zfs_new_guest'] });
 ```
 */
export function unselectedGuestModuleProblems({
  modules,
}: {
  readonly modules: readonly string[];
},): readonly string[] {
  /**
   Every module path another driver runs.
   */
  const elsewhere = new Set(GUEST_MODULES_RUN_ELSEWHERE.flatMap(function modulesOf(entry: { readonly modules: readonly string[] },): readonly string[] {
    return entry.modules;
  },),);
  /**
   One sentence per unlisted module.
   */
  const problems: string[] = [];
  for (const module of modules) {
    if (isAddSuiteTestName(`${module}::`,))
      continue;
    if (elsewhere.has(module,))
      continue;
    problems.push(`guest test module ${module} is neither in the add suite selection nor in the list naming the driver that runs it`,);
  }
  return problems;
}

//endregion Every guest test module is selected or has another driver
