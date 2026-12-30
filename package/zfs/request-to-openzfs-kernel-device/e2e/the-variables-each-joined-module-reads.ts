// The environment variables each joined guest module reads in the share that runs it alone.

import {
  REMOVAL_LINEAGE_ARM_MODULE_NAME,
} from './the-add-suite-selected-modules.ts';
import {
  STEP19_JOINED_MODULE_VARIABLE_NAMES,
} from './the-step-19-joined-module-paths.ts';

/**
 The environment variables each joined module reads, by module name.
 */
export const JOINED_MODULE_VARIABLE_NAMES: Readonly<Record<string, readonly string[]>> = {
  ...STEP19_JOINED_MODULE_VARIABLE_NAMES,
  zfs_adoption_guest: [
    'CLI_GIT_ZFS_ADOPTION_GUEST',
  ],
  zfs_doctor_route_guest: [
    'CLI_GIT_ZFS_DOCTOR_GUEST',
    'CLI_GIT_ZFS_DOCTOR_POOL',
  ],
  zfs_enclosed_unit_guest: [
    'CLI_GIT_ZFS_ENCLOSED_UNIT_GUEST',
    'CLI_GIT_ZFS_SWEEP_SBIN',
  ],
  zfs_grammar_commands_guest: [
    'CLI_GIT_ZFS_GRAMMAR_GUEST',
    'CLI_GIT_ZFS_GRAMMAR_POOL',
    'CLI_GIT_ZFS_GRAMMAR_SBIN',
    'CLI_GIT_ZFS_GRAMMAR_CHECKOUT',
  ],
  zfs_holder_scan_guest: [
    'CLI_GIT_ZFS_SCAN_GUEST',
    'CLI_GIT_ZFS_SCAN_POOL',
    'CLI_GIT_ZFS_SCAN_SBIN',
    'CLI_GIT_ZFS_SCAN_CHECKOUT',
  ],
  zfs_managed_lock_guest: [
    'CLI_GIT_ZFS_LOCK_GUEST',
    'CLI_GIT_ZFS_SWEEP_GUEST',
    'CLI_GIT_ZFS_SWEEP_POOL',
    'CLI_GIT_ZFS_SWEEP_SBIN',
    'CLI_GIT_ZFS_SWEEP_CHECKOUT',
  ],
  zfs_lost_event_triggers_guest: [
    'CLI_GIT_ZFS_LOST_EVENTS_GUEST',
  ],
  zfs_sanoid_coverage_guest: [
    'CLI_GIT_ZFS_SANOID_GUEST',
  ],
  clone_facts_guest_arm_tests: [
    'CLI_GIT_ZFS_CLONE_FACTS_GUEST',
    'CLI_GIT_ZFS_CLONE_FACTS_POOL',
    'CLI_GIT_ZFS_CLONE_FACTS_PREFIX',
    'CLI_GIT_ZFS_CLONE_FACTS_ROOT',
  ],
  clone_lines_guest_arm_tests: [
    'CLI_GIT_ZFS_DOCTOR_REMOVAL_GUEST',
    'CLI_GIT_ZFS_DOCTOR_REMOVAL_POOL',
    'CLI_GIT_ZFS_DOCTOR_REMOVAL_PREFIX',
    'CLI_GIT_ZFS_DOCTOR_REMOVAL_ROOT',
  ],
  [REMOVAL_LINEAGE_ARM_MODULE_NAME]: [
    'CLI_GIT_ZFS_REMOVAL_LINEAGE_GUEST',
    'CLI_GIT_ZFS_REMOVAL_LINEAGE_POOL',
    'CLI_GIT_ZFS_REMOVAL_LINEAGE_PREFIX',
    'CLI_GIT_ZFS_REMOVAL_LINEAGE_ROOT',
    'CLI_GIT_ZFS_REMOVAL_RESUME_GUEST',
    'CLI_GIT_ZFS_REMOVAL_RESUME_POOL',
    'CLI_GIT_ZFS_REMOVAL_RESUME_PREFIX',
    'CLI_GIT_ZFS_REMOVAL_RESUME_ROOT',
    'CLI_GIT_ZFS_REMOVAL_DESTRUCTION_GUEST',
    'CLI_GIT_ZFS_REMOVAL_DESTRUCTION_POOL',
    'CLI_GIT_ZFS_REMOVAL_DESTRUCTION_PREFIX',
    'CLI_GIT_ZFS_REMOVAL_DESTRUCTION_ROOT',
    'CLI_GIT_ZFS_REMOVAL_COMPLETION_GUEST',
    'CLI_GIT_ZFS_REMOVAL_COMPLETION_POOL',
    'CLI_GIT_ZFS_REMOVAL_COMPLETION_PREFIX',
    'CLI_GIT_ZFS_REMOVAL_COMPLETION_ROOT',
    'CLI_GIT_ZFS_CANCEL_GUEST',
    'CLI_GIT_ZFS_CANCEL_POOL',
    'CLI_GIT_ZFS_CANCEL_PREFIX',
    'CLI_GIT_ZFS_CANCEL_ROOT',
    'CLI_GIT_ZFS_REMOVAL_FINISH_GUEST',
    'CLI_GIT_ZFS_REMOVAL_FINISH_POOL',
    'CLI_GIT_ZFS_REMOVAL_FINISH_PREFIX',
    'CLI_GIT_ZFS_REMOVAL_FINISH_ROOT',
  ],
  mount_protocol_arm_tests: [
    'MONOCHROMATIC_ZFS_STEP7_GUEST',
    'MONOCHROMATIC_ZFS_FIXTURE_SBIN',
    'MONOCHROMATIC_ZFS_STEP7_POOL',
    'MONOCHROMATIC_ZFS_STEP7_PARENT',
    'MONOCHROMATIC_ZFS_STEP7_CLONE',
    'MONOCHROMATIC_ZFS_STEP7_ACCOUNT',
    'MONOCHROMATIC_ZFS_STEP7_ZEDLET_LOG',
  ],
  zfs_momentary_holder_guest: [
    'CLI_GIT_ZFS_REMOVAL_FORCE_GUEST',
    'CLI_GIT_ZFS_SWEEP_SBIN',
  ],
  zfs_refused_removal_guest: [
    'CLI_GIT_ZFS_REMOVAL_FORCE_GUEST',
    'CLI_GIT_ZFS_SWEEP_POOL',
    'CLI_GIT_ZFS_SWEEP_SBIN',
    'CLI_GIT_ZFS_SWEEP_CHECKOUT',
  ],
  zfs_removal_force_guest_arms: [
    'CLI_GIT_ZFS_REMOVAL_FORCE_GUEST',
    'CLI_GIT_ZFS_SWEEP_SBIN',
  ],
  zfs_removal_force_guest_holders: [
    'CLI_GIT_ZFS_REMOVAL_FORCE_GUEST',
    'CLI_GIT_ZFS_SWEEP_SBIN',
  ],
  zfs_removal_force_guest_lock_and_changes: [
    'CLI_GIT_ZFS_REMOVAL_FORCE_GUEST',
    'CLI_GIT_ZFS_SWEEP_SBIN',
  ],
  zfs_removal_force_guest_plan: [
    'CLI_GIT_ZFS_REMOVAL_FORCE_GUEST',
    'CLI_GIT_ZFS_SWEEP_SBIN',
  ],
  zfs_removal_refusal_guest: [
    'CLI_GIT_ZFS_REMOVAL_REFUSAL_GUEST',
    'CLI_GIT_ZFS_SWEEP_POOL',
    'CLI_GIT_ZFS_SWEEP_SBIN',
    'CLI_GIT_ZFS_SWEEP_CHECKOUT',
  ],
  zfs_removal_slot_unmount_guest: [
    'CLI_GIT_ZFS_REMOVAL_SLOT_UNMOUNT_GUEST',
    'CLI_GIT_ZFS_SWEEP_SBIN',
  ],
  zfs_shutdown_unmount_guest: [
    'CLI_GIT_ZFS_SHUTDOWN_UNMOUNT_GUEST',
    'CLI_GIT_ZFS_SWEEP_POOL',
    'CLI_GIT_ZFS_SWEEP_SBIN',
    'CLI_GIT_ZFS_SWEEP_CHECKOUT',
  ],
  zfs_slot_state_guest: [
    'CLI_GIT_ZFS_SLOT_STATE_GUEST',
    'CLI_GIT_ZFS_SWEEP_POOL',
    'CLI_GIT_ZFS_SWEEP_SBIN',
    'CLI_GIT_ZFS_SWEEP_CHECKOUT',
  ],
  zfs_step_21_guest: [
    'CLI_GIT_ZFS_STEP21_GUEST',
    'CLI_GIT_ZFS_STEP21_POOL',
    'CLI_GIT_ZFS_STEP21_SBIN',
    'CLI_GIT_ZFS_STEP21_ROOT',
  ],
  zfs_step_22_measurement: [
    'CLI_GIT_ZFS_STEP22_GUEST',
    'CLI_GIT_ZFS_STEP22_POOL',
    'CLI_GIT_ZFS_STEP22_SBIN',
    'CLI_GIT_ZFS_STEP22_ROOT',
    'CLI_GIT_ZFS_STEP22_WORKLOAD',
  ],
  zfs_sweep_guest: [
    'CLI_GIT_ZFS_SWEEP_GUEST',
    'CLI_GIT_ZFS_SWEEP_POOL',
    'CLI_GIT_ZFS_SWEEP_SBIN',
    'CLI_GIT_ZFS_SWEEP_CHECKOUT',
  ],
  zfs_unmount_guest: [
    'CLI_GIT_ZFS_UNMOUNT_GUEST',
    'CLI_GIT_ZFS_SWEEP_POOL',
    'CLI_GIT_ZFS_SWEEP_SBIN',
    'CLI_GIT_ZFS_SWEEP_CHECKOUT',
  ],
};
