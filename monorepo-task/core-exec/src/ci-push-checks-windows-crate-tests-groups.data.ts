/**
 The crates each Windows crate-test check runs, and the words its plan decisions use for them.

 Two checks run crates on `windows-latest`: the firewall crates, whose step switches the runner's firewall on and lets
 the tests add and remove its rules, and the other crates whose tests need a Windows machine alone. They share one
 selection and one test step, and this list decides which crates each job tests and whether that step touches the
 runner's firewall. Another crate is one line in one list.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region The checks and their crates

/**
 The id of the Windows firewall tests check in the catalogue.
 */
export const WINDOWS_FIREWALL_CHECK_ID = 'windows-firewall-tests';

/**
 The id of the Windows crate tests check in the catalogue.
 */
export const WINDOWS_CRATE_TESTS_CHECK_ID = 'windows-crate-tests';

/**
 The folder whose crates the Windows firewall tests check runs.
 */
export const WINDOWS_FIREWALL_FOLDER = 'package/windows-firewall/';

/**
 The crates of `package/windows-firewall` whose tests run on Windows.
 */
export const WINDOWS_FIREWALL_CRATES: readonly string[] = [
  'package/windows-firewall/command-app',
  'package/windows-firewall/pop-up-app',
  'package/windows-firewall/rule-core-rust',
  'package/windows-firewall/service-app',
  'package/windows-firewall/service-messages-rust',
  'package/windows-firewall/windows-access-rust',
];

/**
 The other crates whose tests run on Windows, in the job that leaves the runner's firewall as it is.
 */
export const WINDOWS_CRATE_TEST_CRATES: readonly string[] = [
  'package/async-prompt/cli',
  // Its reader of volume prefixes and its answer to a file another program holds locked exist on Windows alone, and its
  // releases ship Windows files.
  'package/forbidden-strings/cli',
  'package/putting-a-hook-into-every-shell/core-rust',
];

/**
 The words one Windows crate-test check's reason lines use for itself.
 */
export type WindowsCrateTestWords = {
  /**
   What the check does with a crate: `tests`.
   */
  readonly does: string;
  /**
   What of a crate a change must reach: `tests on Windows read`.
   */
  readonly reads: string;
  /**
   What the check looks at, in its reason lines.
   */
  readonly subjects: string;
};

/**
 One check that runs the tests of a list of crates on a Windows runner.
 */
export type WindowsCrateTestGroup = {
  /**
   The check's id in the catalogue, and its job's id in the workflow.
   */
  readonly id: string;
  /**
   Plain words for a reason line.
   */
  readonly title: string;
  /**
   The crate folders the check runs.
   */
  readonly crates: readonly string[];
  /**
   The patterns of the catalogue's coverage for this check.
   */
  readonly reads: readonly string[];
  /**
   Whether the job's step switches the runner's firewall on and prints its state.
   */
  readonly switchesFirewallOn: boolean;
  /**
   The words its reason lines use.
   */
  readonly words: WindowsCrateTestWords;
};

/**
 Every check that runs crates' tests on a Windows runner.
 */
export const WINDOWS_CRATE_TEST_GROUPS: readonly WindowsCrateTestGroup[] = [
  {
    id: WINDOWS_FIREWALL_CHECK_ID,
    title: 'run the tests of the changed Windows firewall crates on Windows',
    crates: WINDOWS_FIREWALL_CRATES,
    reads: [
      WINDOWS_FIREWALL_FOLDER,
    ],
    switchesFirewallOn: true,
    words: {
      does: 'tests',
      reads: 'tests on Windows read',
      subjects: 'Windows firewall crates',
    },
  },
  {
    id: WINDOWS_CRATE_TESTS_CHECK_ID,
    title: 'run the tests of the changed Windows crates on Windows',
    crates: WINDOWS_CRATE_TEST_CRATES,
    reads: WINDOWS_CRATE_TEST_CRATES.map(function readFolderOf(crate: string,): string {
      return `${crate}/`;
    },),
    switchesFirewallOn: false,
    words: {
      does: 'tests',
      reads: 'tests on Windows read',
      subjects: 'Windows crates',
    },
  },
];

//endregion The checks and their crates

//region Looking one up

/**
 The Windows crate-test check with one id, or nothing when no such check exists.

 @param id - the check's id

 @returns the check, or {@link NOTHING_FOUND}

 @example
 ```ts
 windowsCrateTestGroupOf({ id: 'windows-firewall-tests' });
 ```
 */
export function windowsCrateTestGroupOf({ id, }: { readonly id: string; },): Absence<WindowsCrateTestGroup> {
  /**
   The group with this id, when the table names one.
   */
  const group = WINDOWS_CRATE_TEST_GROUPS.find(function isNamed(candidate: WindowsCrateTestGroup,): boolean {
    return candidate.id === id;
  },);
  return group === undefined ? NOTHING_FOUND : present(group,);
}

//endregion Looking one up
