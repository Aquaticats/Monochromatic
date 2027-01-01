// The stand-in `mvm` world and log rows the rented add-suite claims read.
//
// What:  builds one archive list of add, account, joined and library tests, writes each plan share's stand-in pull log,
//        runs the rented suite child in a world of its own, and reads its calls and per-share logs.
// Why a stand-in: a real guest costs a rented machine and minutes; no claim about real `mvm` rests on this file.

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  makeWorld,
  runRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  addSuitePlanOf,
  ACCOUNT_TEST_NAME,
  includeJoinedModulesOf,
  type AddSuitePlan,
// oxlint-disable-next-line test-import/require-eventual-artifact -- why: this fixture runs the recipe's own source with node as the recipe does, not an artifact test; the recipe module is shared source
} from './the-add-suite-share-plan.ts';
import {
  isRemovalLineageArmTestName,
  REMOVAL_LINEAGE_ARM_TEST_NAMES,
  suiteOnlySelectsLibraryProgram,
  suiteOnlySelectsPresentProgram,
// oxlint-disable-next-line test-import/require-eventual-artifact -- why: this fixture runs the recipe's own source with node as the recipe does, not an artifact test; the recipe module is shared source
} from './the-add-suite-selected-modules.ts';
import {
  rentedSharesOfPlan,
  shareLogFolderOf,
// oxlint-disable-next-line test-import/require-eventual-artifact -- why: this fixture runs the recipe's own source with node as the recipe does, not an artifact test; the recipe module is shared source
} from './the-add-suite-rented-shares.ts';
import {
  resultNamesOfLog,
// oxlint-disable-next-line test-import/require-eventual-artifact -- why: this fixture runs the recipe's own source with node as the recipe does, not an artifact test; the recipe module is shared source
} from './the-add-suite-result-rows.ts';
import type {
  GuestShare,
// oxlint-disable-next-line test-import/require-eventual-artifact -- why: this fixture runs the recipe's own source with node as the recipe does, not an artifact test; the recipe module is shared source
} from './one-add-suite-guest-share.ts';

//region Constants

/**
 The add-family test the sample archive lists.
 */
export const ADD_TEST: string = 'zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts';

/**
 The joined module test the sample archive lists.
 */
export const JOINED_TEST: string = 'zfs_adoption_guest::a_joined_test';

/**
 One removal-lineage library arm the sample archive lists.
 */
export const LIBRARY_TEST: string = REMOVAL_LINEAGE_ARM_TEST_NAMES[0] ?? '';

/**
 The sample archive's list of every selected test program's one test.
 */
export const SAMPLE_LIST_JSON: string = JSON.stringify({
  'rust-suites': {
    'pkg::native_binary': {
      testcases: {
        [ADD_TEST]: {},
        [ACCOUNT_TEST_NAME]: {},
        [JOINED_TEST]: {},
      },
    },
    pkg: {
      testcases: {
        [LIBRARY_TEST]: {},
      },
    },
  },
},);

/**
 The sample archive list holding only one add-family test.
 */
export const ADD_ONLY_LIST_JSON: string = JSON.stringify({
  'rust-suites': {
    'pkg::native_binary': {
      testcases: {
        [ADD_TEST]: {},
      },
    },
  },
},);

/**
 The guest output the stand-in answers when `uname --kernel-release` is asked.
 */
const STAND_IN_KERNEL_RELEASE = '6.8.0-147-generic';

/**
 The words a nextest log prints when no test produced a row.
 */
const EMPTY_NEXTEST_LOG = '    Starting 0 tests across 0 binaries';

//endregion Constants

//region The plan and pull logs

/**
 The plan the rented suite makes for one stand-in run.

 @param listJson - the archive list JSON

 @param suiteOnly - the narrowing word, empty for the whole suite

 @param includeJoinedFlag - whether `--include-joined` was given

 @returns the plan

 @example
 ```ts
 rentedPlanOf({ listJson: SAMPLE_LIST_JSON, suiteOnly: '' });
 ```
 */
export function rentedPlanOf({
  listJson,
  suiteOnly,
  includeJoinedFlag = false,
}: {
  readonly listJson: string;
  readonly suiteOnly: string;
  readonly includeJoinedFlag?: boolean;
},): AddSuitePlan {
  return addSuitePlanOf({
    listJson,
    includeJoined: includeJoinedModulesOf({
      ...((includeJoinedFlag) ? { explicit: true, } : {}),
      suiteOnly,
      env: {},
    },),
    includePresentProgram: suiteOnlySelectsPresentProgram(suiteOnly,),
    includeLibraryProgram: suiteOnlySelectsLibraryProgram(suiteOnly,),
    ...((suiteOnly === '') ? {} : { suiteOnly, }),
  },);
}

/**
 The PASS row one test prints in the stand-in log of its share.

 @param name - full nextest test name

 @returns one nextest PASS row line

 @example
 ```ts
 passRowOf(ADD_TEST);
 ```
 */
export function passRowOf(name: string,): string {
  /**
   The binary marker the library test binary prints, or the native binary's.
   */
  const marker = isRemovalLineageArmTestName(name,)
    ? 'monochromatic-git-policy-cli'
    : 'monochromatic-git-policy-cli::native_binary';
  return `        PASS [   1.000s] (  1/1) ${marker} ${name}\n`;
}

/**
 Write the per-guest stand-in logs one plan's shares read on pull.

 @param state - the stand-in's state folder

 @param shares - the plan's rented shares

 @param repeats - how many PASS rows each non-account test gets

 @param empty - whether the non-account logs carry no result rows

 @example
 ```ts
 await writePullLogs({ state, shares });
 ```
 */
export async function writePullLogs({
  state,
  shares,
  repeats = 1,
  empty = false,
}: {
  readonly state: string;
  readonly shares: readonly GuestShare[];
  readonly repeats?: number;
  readonly empty?: boolean;
},): Promise<void> {
  await Promise.all(shares.map(async function writeOne(share: GuestShare,): Promise<void> {
    if (share.accountOnly) {
      await writeFile(
        join(
          state,
          `pull-account-log-${share.name}`,
        ),
        passRowOf(ACCOUNT_TEST_NAME,),
      );
      return;
    }
    /**
     Every result row this share's log prints.
     */
    const rows = empty
      ? EMPTY_NEXTEST_LOG
      : share.names
        .flatMap(function rowsOfTest(name: string,): readonly string[] {
          return Array.from(
            { length: repeats, },
            function oneRow(): string {
              return passRowOf(name,);
            },
          );
        },)
        .join('',);
    await writeFile(
      join(
        state,
        `pull-log-${share.name}`,
      ),
      rows,
    );
  },),);
}

//endregion The plan and pull logs

//region Running one stand-in world

/**
 What one stand-in suite run answered.

 */
export type SuiteWorldAnswer = {
  readonly said: string;
  readonly status: string;
  readonly calls: readonly string[];
  readonly logs: string;
  readonly shares: readonly GuestShare[];
};

/**
 Run one rented suite against the stand-in `mvm` with the sample archive list.

 @param folder - the check's own home folder

 @param name - world folder and suite name

 @param listJson - the archive list JSON

 @param suiteOnly - the narrowing word, empty for the whole suite

 @param includeJoinedFlag - whether `--include-joined` is passed

 @param repeats - how many PASS rows each non-account log prints

 @param runRepeats - how many times the command's `--suite-repeat` asks each share to run

 @param emptyLogs - whether non-account logs carry no result rows

 @param extraArguments - option words added after the recipe's own, such as `--rental on-demand`

 @returns what the suite said, its status, calls, logs folder and plan shares

 @example
 ```ts
 await runSuiteInStandIn({ folder, name: 'suite-world', listJson: SAMPLE_LIST_JSON });
 ```
 */
export async function runSuiteInStandIn({
  folder,
  name,
  listJson,
  suiteOnly = '',
  includeJoinedFlag = false,
  repeats = 1,
  runRepeats = repeats,
  emptyLogs = false,
  extraEnvironment,
  extraArguments = [],
  controls = {},
  vcpus,
  memoryGiB,
}: {
  readonly folder: string;
  readonly name: string;
  readonly listJson: string;
  readonly suiteOnly?: string;
  readonly includeJoinedFlag?: boolean;
  readonly repeats?: number;
  readonly runRepeats?: number;
  readonly emptyLogs?: boolean;
  readonly extraEnvironment?: Readonly<Record<string, string>>;
  readonly extraArguments?: readonly string[];
  readonly controls?: Readonly<Record<string, string>>;
  readonly vcpus?: string;
  readonly memoryGiB?: string;
},): Promise<SuiteWorldAnswer> {
  /**
   The world folder this scenario works in.
   */
  const world = join(
    folder,
    name,
  );
  await mkdir(
    world,
    { recursive: true, },
  );
  /**
   The stand-in world with the archive list and a successful archive pull.
   */
  const setup = await makeWorld({
    world,
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
      'exec-stdout': STAND_IN_KERNEL_RELEASE,
      'run-commit-creates-machine': 'yes',
      'run-commit-exit': '0',
      'run-commit-pull': 'yes',
      'run-commit-list-json': listJson,
      ...controls,
    },
  },);
  Object.assign(
    setup.env,
    extraEnvironment,
  );
  /**
   The plan this run's list makes.
   */
  const plan = rentedPlanOf({
    listJson,
    suiteOnly,
    includeJoinedFlag,
  },);
  /**
   Every share of that plan on its own guest.
   */
  const shares = rentedSharesOfPlan({
    options: { name, },
    plan,
  },);
  await writePullLogs({
    state: setup.state,
    shares,
    repeats,
    empty: emptyLogs,
  },);
  /**
   The logs this suite writes.
   */
  const logs = join(
    world,
    'logs',
  );
  /**
   The suite run.
   */
  const run = await runRecipeChild({
    env: setup.env,
    state: setup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      name,
      '--log-dir',
      logs,
      ...((suiteOnly === '') ? [] : [
        '--suite-only',
        suiteOnly,
      ]),
      ...((includeJoinedFlag) ? ['--include-joined',] : []),
      ...((runRepeats === 1) ? [] : [
        '--suite-repeat',
        String(runRepeats,),
      ]),
      ...extraArguments,
      ...((vcpus === undefined) ? [] : [
        '--vcpus',
        vcpus,
      ]),
      ...((memoryGiB === undefined) ? [] : [
        '--memory',
        memoryGiB,
      ]),
    ],
  },);
  return {
    said: run.said,
    status: run.status,
    calls: run.calls,
    logs,
    shares,
  };
}

/**
 The guest create calls one stand-in call log holds, each with its guest name.

 @param calls - every call the stand-in answered

 @returns the guest name of each create call that is not the archive run-commit

 @example
 ```ts
 guestCreateNamesOf(['--backend gcloud create --name guest-a']);
 ```
 */
export function guestCreateNamesOf(calls: readonly string[],): readonly string[] {
  return calls
    .filter(function isGuestCreate(call: string,): boolean {
      /**
       The words of one stand-in call.
       */
      const words = call.split(' ',);
      return (words[0] === '--backend')
        && (words[2] === 'create')
        && (!words.includes('run-commit',));
    },)
    .map(function nameOf(call: string,): string {
      return call.split(' ',)
        .at(-1,)
        ?? '';
    },);
}

/**
 The result rows one share's per-plan-index log holds.

 @param answer - the stand-in suite run

 @param share - the share whose log is read

 @returns the test names the share's log produced rows for

 @example
 ```ts
 await resultNamesOfShareLog({ answer, share });
 ```
 */
export async function resultNamesOfShareLog({
  answer,
  share,
}: {
  readonly answer: SuiteWorldAnswer;
  readonly share: GuestShare;
},): Promise<readonly string[]> {
  return resultNamesOfLog(
    await readFile(
      join(
        answer.logs,
        shareLogFolderOf(share,),
        'step10-suite.log',
      ),
      'utf8',
    ),
  );
}

//endregion Running one stand-in world
