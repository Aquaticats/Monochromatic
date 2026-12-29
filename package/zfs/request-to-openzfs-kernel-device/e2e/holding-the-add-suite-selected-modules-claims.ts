// Holding the add-suite selection claims: list reader, plan, narrowing word, filterset and measured key.

import {
  addSuiteTestNamesFromListJson,
} from './reading-the-add-suite-test-names-from-a-list.ts';
import {
  ADD_SUITE_MODULES,
  NOT_YET_JOINED_GUEST_MODULES,
  addSuiteListFilterset,
  addSuiteMeasuredKeyOf,
  isAddSuiteTestName,
} from './the-add-suite-selected-modules.ts';
import {
  otherGuestEnvironmentWords,
} from './the-step-10-arm-paths.ts';
import {
  narrowAddSuiteTests,
} from './the-add-suite-narrowing.ts';
import {
  addSuitePlanOf,
} from './the-add-suite-share-plan.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

/**
 The guest test modules whose tests need only a throwaway runner with a real pool and root.
 */
const POOL_AND_ROOT_GUEST_MODULES: readonly string[] = [
  'zfs_adoption_guest',
  'zfs_doctor_route_guest',
  'zfs_enclosed_unit_guest',
  'zfs_grammar_commands_guest',
  'zfs_holder_scan_guest',
  'zfs_managed_lock_guest',
  'zfs_momentary_holder_guest',
  'zfs_refused_removal_guest',
  'zfs_removal_force_guest_arms',
  'zfs_removal_force_guest_holders',
  'zfs_removal_force_guest_lock_and_changes',
  'zfs_removal_force_guest_plan',
  'zfs_removal_refusal_guest',
  'zfs_removal_slot_unmount_guest',
  'zfs_shutdown_unmount_guest',
  'zfs_slot_state_guest',
  'zfs_step_21_guest',
  'zfs_step_22_measurement',
  'zfs_sweep_guest',
  'zfs_unmount_guest',
  'underlay_entry_immutable_guest_tests',
  'boot_unit_guest_tests',
];
/**
 The environment words every joined guest module reads.
 */
const POOL_AND_ROOT_GUEST_ENVIRONMENT: readonly string[] = [
  'CLI_GIT_ZFS_ADOPTION_GUEST=',
  'CLI_GIT_ZFS_DOCTOR_GUEST=',
  'CLI_GIT_ZFS_DOCTOR_POOL=',
  'CLI_GIT_ZFS_ENCLOSED_UNIT_GUEST=',
  'CLI_GIT_ZFS_GRAMMAR_GUEST=',
  'CLI_GIT_ZFS_GRAMMAR_POOL=',
  'CLI_GIT_ZFS_GRAMMAR_SBIN=',
  'CLI_GIT_ZFS_GRAMMAR_CHECKOUT=',
  'CLI_GIT_ZFS_LOCK_GUEST=',
  'CLI_GIT_ZFS_LOST_EVENTS_GUEST=',
  'CLI_GIT_ZFS_SANOID_GUEST=',
  'MONOCHROMATIC_ZFS_STEP7_GUEST=',
  'MONOCHROMATIC_ZFS_FIXTURE_SBIN=',
  'MONOCHROMATIC_ZFS_STEP7_POOL=',
  'MONOCHROMATIC_ZFS_STEP7_PARENT=',
  'MONOCHROMATIC_ZFS_STEP7_CLONE=',
  'MONOCHROMATIC_ZFS_STEP7_ACCOUNT=',
  'MONOCHROMATIC_ZFS_STEP7_ZEDLET_LOG=',
  'CLI_GIT_ZFS_REMOVAL_FORCE_GUEST=',
  'CLI_GIT_ZFS_REMOVAL_REFUSAL_GUEST=',
  'CLI_GIT_ZFS_REMOVAL_SLOT_UNMOUNT_GUEST=',
  'CLI_GIT_ZFS_SCAN_GUEST=',
  'CLI_GIT_ZFS_SCAN_POOL=',
  'CLI_GIT_ZFS_SCAN_SBIN=',
  'CLI_GIT_ZFS_SCAN_CHECKOUT=',
  'CLI_GIT_ZFS_SHUTDOWN_UNMOUNT_GUEST=',
  'CLI_GIT_ZFS_SLOT_STATE_GUEST=',
  'CLI_GIT_ZFS_STEP21_GUEST=',
  'CLI_GIT_ZFS_STEP21_POOL=',
  'CLI_GIT_ZFS_STEP21_SBIN=',
  'CLI_GIT_ZFS_STEP21_ROOT=',
  'CLI_GIT_ZFS_STEP22_GUEST=',
  'CLI_GIT_ZFS_STEP22_POOL=',
  'CLI_GIT_ZFS_STEP22_SBIN=',
  'CLI_GIT_ZFS_STEP22_ROOT=',
  'CLI_GIT_ZFS_STEP22_WORKLOAD=',
  'CLI_GIT_ZFS_SWEEP_GUEST=',
  'CLI_GIT_ZFS_SWEEP_POOL=',
  'CLI_GIT_ZFS_SWEEP_SBIN=',
  'CLI_GIT_ZFS_SWEEP_CHECKOUT=',
  'CLI_GIT_ZFS_UNMOUNT_GUEST=',
  'CLI_GIT_ZFS_STEP19_GUEST=',
  'CLI_GIT_ZFS_STEP19_UNDERLAY=',
  'CLI_GIT_ZFS_STEP19_CHECKOUT=',
  'CLI_GIT_ZFS_STEP19_NESTED=',
  'CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT=',
  'CLI_GIT_ZFS_STEP19_NESTED_SLUG=',
  'CLI_GIT_ZFS_STEP19_KEY_UNIT=',
];
/**
 The tests of the other add-suite modules, each in its own selected module.
 */
const OTHER_SELECTED_TEST_NAMES: readonly string[] = [
  'zfs_add_changed_kind_guest::a_changed_kind_test',
  'zfs_add_large_files_guest::a_large_files_test',
  'zfs_landed_untouched_ignored_file_guest::a_landed_test',
];

/**
 A fake archive list JSON naming every selected module and one unrelated test.
 */
const SAMPLE_ALL_MODULES_LIST = JSON.stringify({
  'rust-suites': {
    'pkg::native_binary': {
      testcases: {
        'zfs_add_guest::the_add_makes_a_verified_clone_and_a_second_add_refuses': {},
        ...Object.fromEntries(OTHER_SELECTED_TEST_NAMES.map(function oneCase(name: string,): readonly [
          string,
          object
        ] {
          return [
            name,
            {},
          ];
        },),),
        'other::x': {},
      },
    },
  },
},);

/**
 Whether the narrowing word matches a test in another selected module.

 @returns whether the narrowed list holds the landed test
 */
function narrowsAfterTheNewModule(): boolean {
  try {
    return narrowAddSuiteTests({
      allNames: addSuiteTestNamesFromListJson(SAMPLE_ALL_MODULES_LIST,),
      only: 'landed_untouched_ignored_file',
    },)
      .includes('zfs_landed_untouched_ignored_file_guest::a_landed_test',);
  }
  catch (error) {
    console.log(String(error,),);
    return false;
  }
}

/**
 Whether every joined guest module's environment variable is assigned.

 @returns whether every word is present
 */
function environmentCoversEveryWord(): boolean {
  /**
   The environment assignments the joined modules receive.
   */
  const words = otherGuestEnvironmentWords({
    hostname: 'a-guest',
    sbin: '/opt/openzfs-2.4.4/sbin',
  },);
  return POOL_AND_ROOT_GUEST_ENVIRONMENT.every(function present(word: string,): boolean {
    return words.some(function assignment(line: string,): boolean {
      return line.startsWith(word,);
    },);
  },);
}

/**
 Hold the add-suite selection claims.

 @example
 ```ts
 holdTheAddSuiteSelectedModulesClaims();
 ```
 */
export function holdTheAddSuiteSelectedModulesClaims(): void {
  hold({
    claim: 'the archive list reader takes in every selected module and refuses an unrelated one',
    holds: (function readsEveryModule(): boolean {
      /**
       The names the list reader answers.
       */
      const names = addSuiteTestNamesFromListJson(SAMPLE_ALL_MODULES_LIST,);
      return (OTHER_SELECTED_TEST_NAMES
        .every(function named(name: string,): boolean {
          return names.includes(name,);
        },))
        && names.includes('zfs_add_guest::the_add_makes_a_verified_clone_and_a_second_add_refuses',)
        && (!names.includes('other::x',));
    })(),
  },);
  hold({
    claim: 'the plan takes in the tests of every selected module',
    holds: (function plansEveryModule(): boolean {
      try {
        /**
         The plan the fake archive list makes.
         */
        const plan = addSuitePlanOf({ listJson: SAMPLE_ALL_MODULES_LIST, },);
        return OTHER_SELECTED_TEST_NAMES.every(function named(name: string,): boolean {
          return plan.names
            .includes(name,);
        },);
      }
      catch (error) {
        console.log(String(error,),);
        return false;
      }
    })(),
  },);
  hold({
    claim: 'the narrowing word matches a test in any selected module',
    holds: narrowsAfterTheNewModule(),
  },);
  hold({
    claim: 'the narrowing refusal names every selected module',
    holds: (function refusalNamesModules(): boolean {
      try {
        narrowAddSuiteTests({
          allNames: ['zfs_add_guest::a',],
          only: 'no-such-test',
        },);
        return false;
      }
      catch (caught) {
        /**
         The refusal text the check reads.
         */
        const text = String(caught,);
        return OTHER_SELECTED_TEST_NAMES.every(function moduleOf(name: string,): boolean {
          return text.includes(name.split('::',)[0] ?? '',);
        },);
      }
    })(),
  },);
  hold({
    claim: 'the shared list filterset selects every selected module',
    holds: OTHER_SELECTED_TEST_NAMES.every(function moduleOf(name: string,): boolean {
      return addSuiteListFilterset()
        .includes(`test(${name.split('::',)[0] ?? ''}::)`,);
    },)
      && addSuiteListFilterset()
        .includes('test(zfs_add_guest::)',),
  },);
  hold({
    claim: 'the measured-time key drops every selected module prefix',
    holds: OTHER_SELECTED_TEST_NAMES.every(function keyOf(name: string,): boolean {
      return addSuiteMeasuredKeyOf(name,) === (name.split('::',)[1] ?? '');
    },),
  },);
  hold({
    claim: 'every selected module test name is taken in by the selection',
    holds: OTHER_SELECTED_TEST_NAMES.every(function selected(name: string,): boolean {
      return isAddSuiteTestName(name,);
    },),
  },);
  hold({
    claim: 'every guest module that needs only a real pool and root is selected or listed as not yet joined',
    holds: POOL_AND_ROOT_GUEST_MODULES.every(function selected(module: string,): boolean {
      return ADD_SUITE_MODULES.some(function named(entry: { readonly name: string },): boolean {
        return entry.name === module;
      },)
        || NOT_YET_JOINED_GUEST_MODULES.some(function joined(entry: { readonly name: string },): boolean {
          return entry.name === module;
        },);
    },),
  },);
  hold({
    claim: 'the add suite environment names the guest and fixtures every joined module reads',
    holds: environmentCoversEveryWord(),
  },);
}
