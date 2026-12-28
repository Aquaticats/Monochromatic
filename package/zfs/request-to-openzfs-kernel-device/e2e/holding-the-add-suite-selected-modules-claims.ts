// Holding the add-suite selection claims: list reader, plan, narrowing word, filterset and measured key.

import {
  addSuiteTestNamesFromListJson,
} from './reading-the-add-suite-test-names-from-a-list.ts';
import {
  addSuiteListFilterset,
  addSuiteMeasuredKeyOf,
  isAddSuiteTestName,
} from './the-add-suite-selected-modules.ts';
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
}
