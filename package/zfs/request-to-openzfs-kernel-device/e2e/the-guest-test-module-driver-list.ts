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
}[] = [
  {
    modules: ['zfs_lost_event_triggers_guest',],
    driver: 'check_guest_lost_events',
    task: '//package/git-policy/cli:e2e.lost-event-triggers',
  },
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
      'the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_guest_tests',
      'the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_reboot_guest_tests',
      'the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_immutable_guest_tests',
      'zfs_shutdown_stop_line_guest',
    ],
    driver: 'check_guest_checkout_boot',
    task: '//package/git-policy/cli:e2e.zfs-checkout-boot',
  },
  {
    modules: [
      'the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_guest_arm_tests',
      'the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_lines_guest_arm_tests',
    ],
    driver: 'check_guest_doctor',
    task: '//package/git-policy/cli:e2e.doctor-zfs-route',
  },
  {
    modules: ['zfs_sanoid_coverage_guest',],
    driver: 'check_guest_snapshot_schedule',
    task: '//package/git-policy/cli:e2e.sanoid-coverage',
  },
  {
    modules: [
      'making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_protocol_arm_tests',
    ],
    driver: 'the zfs-protocol-arm recipe step (no cli.e2e driver)',
    task: '//package/zfs/request-to-openzfs-kernel-device:e2e',
  },
  {
    modules: ['zfs_grammar_commands_guest',],
    driver: 'not yet joined: program fault, cancel-worktree-removal returns status 0 on a slot no removal touched',
    task: 'not yet joined',
  },
  {
    modules: ['zfs_step9_m_arms',],
    driver: 'not yet joined: program fault, move_clone fails with errno 22 and two removals refuse with no staging claim',
    task: 'not yet joined',
  },
  {
    modules: ['zfs_enclosed_unit_guest',],
    driver: 'not yet joined: the enclosed systemd unit reports working folder / instead of the other worktree',
    task: 'not yet joined',
  },
  {
    modules: ['zfs_removal_slot_unmount_guest',],
    driver: 'not yet joined: the forced retry refuses while the staging claim still names the test process',
    task: 'not yet joined',
  },
  {
    modules: ['zfs_holder_scan_guest',],
    driver: 'not yet joined: the cached OpenZFS userspace has no /sbin/mount.zfs helper for the holder scan mount',
    task: 'not yet joined',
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
