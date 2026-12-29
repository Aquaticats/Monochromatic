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
    modules: [
      'the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_reboot_guest_tests',
      'zfs_shutdown_stop_line_guest',
    ],
    driver: 'check_guest_checkout_boot',
    task: '//package/git-policy/cli:e2e.zfs-checkout-boot',
    need: 'the boot reboot module and the shutdown stop-line module run from the workflow restart job in a systemd container on the runner kernel; the manual driver stays for a person running either alone, and the stop-line arm gets a fresh randomized boot id file and a persistent journal volume across the container stop and start',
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
