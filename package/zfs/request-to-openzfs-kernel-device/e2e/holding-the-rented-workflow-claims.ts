// Holding the claims that the workflow runs the suite in one rented job, falls back to the GitHub parts, and
// forwards the rental kind and split plans the last check reads.

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  ADD_ONLY_LIST_JSON,
  ADD_TEST,
  JOINED_TEST,
  LIBRARY_TEST,
  runSuiteInStandIn,
  SAMPLE_LIST_JSON,
} from './fixture.the-rented-add-suite-world.ts';
import {
  ACCOUNT_TEST_NAME,
} from './the-add-suite-share-plan.ts';
import {
  suitePlanOfJson,
} from './the-add-suite-check-saved-plan.ts';
import {
  PULLED_LIST_JSON,
} from './moving-the-fetched-add-tests-files.ts';
import {
  GUEST_BACKENDS,
} from './guest-backend.ts';
import {
  saveRentedSuiteSplitPlans,
} from './saving-the-rented-add-suite-plans.ts';
import {
  SUITE_PLAN_FILE,
} from './the-add-suite-on-this-machine.ts';
import {
  parseQuotaWaitSeconds,
  parseRentalKind,
} from './the-options-a-guest-run-names.ts';
import {
  runCommitLogSaysNoMachine,
} from './reading-the-add-tests-archive-command-result.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 The workflow that runs the suite on rented machines, beside the one that calls it.
 */
const RENTED_WORKFLOW = '../../../../.github/workflows/git-wrapper-zfs-worktree-tests-on-rented-machines.yml';

/**
 The workflow callers call, whose fallback jobs run the GitHub parts.
 */
const SUITE_WORKFLOW = '../../../../.github/workflows/git-wrapper-zfs-worktree-tests.yml';

/**
 The GitHub job program that runs the suite command on machines rented at Google.
 */
const RENTED_RUNNER = '../../../../package/monorepo-task/core-exec/src/ci-zfs-suite-on-rented-machines.ts';

/**
 How many fallback jobs read `needs.rented.outputs.no-machine`: select, module, build, library-build, shares and
 library-share.
 */
const FALLBACK_JOBS_READING_NO_MACHINE = 6;

//endregion Constants

//region Claims

/**
 Read one workflow or program source beside this check.

 @param relativePath - path from this module

 @returns its whole text
 */
async function textOf(relativePath: string,): Promise<string> {
  return await readFile(
    new URL(
      relativePath,
      import.meta.url,
    ),
    'utf8',
  );
}

/**
 Whether a call refuses by throwing.

 @param call - the call expected to refuse

 @returns whether it threw
 */
function didRefuse(call: () => unknown,): boolean {
  try {
    call();
    return false;
  }
  catch (error) {
    return ((typeof error) === 'object');
  }
}

/**
 Hold the claims for the rented suite command, its plans and the workflow shape that calls it.

 @param folder - the check's own home folder, under which the stand-in worlds and plan folders work

 @example
 ```ts
 await holdTheRentedWorkflowClaims({ folder });
 ```
 */
export async function holdTheRentedWorkflowClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   A stand-in suite run that asks for the rental kind and quota wait the release path passes.
   */
  const rentalRun = await runSuiteInStandIn({
    folder,
    name: 'suite-rental-world',
    listJson: ADD_ONLY_LIST_JSON,
    extraEnvironment: { SUITE_ONLY: '', },
    extraArguments: [
      '--rental',
      'on-demand',
      '--quota-wait-seconds',
      '300',
    ],
  },);
  /**
   The archive run-commit calls the rental run made.
   */
  const runCommitCalls = rentalRun.calls
    .filter(function isRunCommit(call: string,): boolean {
      return call.includes(' run-commit ',);
    },);
  /**
   The guest create calls the rental run made.
   */
  const guestCreates = rentalRun.calls
    .filter(function isGuestCreate(call: string,): boolean {
      return call.split(' ',)[2] === 'create';
    },);
  hold({
    claim: '--rental accepts only spot and on-demand and --quota-wait-seconds only a non-negative whole number',
    holds: (parseRentalKind('spot',) === 'spot')
      && (parseRentalKind('on-demand',) === 'on-demand')
      && didRefuse(function rentFree(): unknown {
        return parseRentalKind('free',);
      },)
      && (parseQuotaWaitSeconds('300',) === '300')
      && (parseQuotaWaitSeconds('0',) === '0')
      && didRefuse(function waitNegative(): unknown {
        return parseQuotaWaitSeconds('-1',);
      },)
      && didRefuse(function waitWord(): unknown {
        return parseQuotaWaitSeconds('soon',);
      },),
  },);
  hold({
    claim: 'only mvm\'s no-machine refusal sentence beside status 120 is read as no machine rented, not any status 120',
    holds: runCommitLogSaysNoMachine('mvm: mvm run-commit could not create mvm-x on any provider: quota refused\n',)
      && runCommitLogSaysNoMachine('mvm: creating mvm-x failed in zone on STANDARD: no room\n',)
      && (!runCommitLogSaysNoMachine('mvm: mvm run-commit: the command ended with status 120\n',)),
  },);
  hold({
    claim: 'the suite forwards --rental and --quota-wait-seconds to its archive run-commit and every guest create',
    holds: (rentalRun.status === '0')
      && (runCommitCalls.length > 0)
      && runCommitCalls.every(function namesRental(call: string,): boolean {
        return call.includes('--rental on-demand',) && call.includes('--quota-wait-seconds 300',);
      },)
      && (guestCreates.length > 0)
      && guestCreates.every(function namesRental(call: string,): boolean {
        return call.includes('--rental on-demand',) && call.includes('--quota-wait-seconds 300',);
      },),
  },);
  /**
   A stand-in suite run whose archive run-commit ends with mvm's no-machine status.
   */
  const noMachineRun = await runSuiteInStandIn({
    folder,
    name: 'suite-no-machine-world',
    listJson: ADD_ONLY_LIST_JSON,
    extraEnvironment: { SUITE_ONLY: '', },
    controls: {
      'run-commit-creates-machine': 'no',
      'run-commit-exit': '120',
      'run-commit-message': 'mvm: mvm run-commit could not create mvm-x on any provider: Google Cloud\'s project quota refused the request',
    },
  },);
  hold({
    claim: 'an archive run-commit that ends 120 because no machine could be rented ends the suite with 120 and starts no guest',
    holds: (noMachineRun.status === '120')
      && (!noMachineRun.calls
        .some(function isGuestCreate(call: string,): boolean {
          return call.split(' ',)[2] === 'create';
        },)),
  },);
  /**
   The folder holding the combined rented list and the two split plan folders.
   */
  const plansFolder = join(
    folder,
    'split-plans',
  );
  /**
   The folder for the present plan.
   */
  const addTestsBuildDir = join(
    plansFolder,
    'add-tests-build',
  );
  /**
   The folder for the library plan.
   */
  const libraryTestsBuildDir = join(
    plansFolder,
    'library-tests-build',
  );
  await mkdir(
    addTestsBuildDir,
    { recursive: true, },
  );
  await writeFile(
    join(
      addTestsBuildDir,
      PULLED_LIST_JSON,
    ),
    SAMPLE_LIST_JSON,
  );
  await saveRentedSuiteSplitPlans({
    step: 'zfs-add-suite-rented-plans',
    name: 'split-plans',
    logDir: join(
      plansFolder,
      'logs',
    ),
    crate: '/repo/package/zfs/request-to-openzfs-kernel-device',
    wrapperCrate: '/repo',
    keepGuest: false,
    addTestsBuildDir,
    libraryTestsBuildDir,
    suiteOnly: '',
    suiteRepeats: 2,
    includeJoined: true,
    vmNeeds: [],
    backend: GUEST_BACKENDS.gcloud,
  },);
  /**
   The present plan the check reads.
   */
  const presentPlan = suitePlanOfJson(await readFile(
    join(
      addTestsBuildDir,
      SUITE_PLAN_FILE,
    ),
    'utf8',
  ),);
  /**
   The library plan the check reads.
   */
  const libraryPlan = suitePlanOfJson(await readFile(
    join(
      libraryTestsBuildDir,
      SUITE_PLAN_FILE,
    ),
    'utf8',
  ),);
  hold({
    claim: 'the rented combined list splits into a present plan without library arms and a library-only plan, both carrying the repeat count',
    holds: presentPlan.names
      .includes(ADD_TEST,)
      && presentPlan.names
        .includes(ACCOUNT_TEST_NAME,)
      && presentPlan.names
        .includes(JOINED_TEST,)
      && (!presentPlan.names
        .includes(LIBRARY_TEST,))
      && (presentPlan.suiteRepeats === 2)
      && (libraryPlan.names
        .length
        === 1)
      && (libraryPlan.names[0] === LIBRARY_TEST)
      && (libraryPlan.suiteRepeats === 2),
  },);
  /**
   The calling workflow's text.
   */
  const suiteWorkflow = await textOf(SUITE_WORKFLOW,);
  /**
   The rented-machines workflow's text.
   */
  const rentedWorkflow = await textOf(RENTED_WORKFLOW,);
  /**
   The runner's text.
   */
  const rentedRunner = await textOf(RENTED_RUNNER,);
  /**
   The Google sign-in step's text, which proves the job's note is accepted before any machine is rented.
   */
  const signInScript = await textOf(
    '../../../../package/monorepo-task/core-exec/src/ci-google-sign-in.ts',
  );
  /**
   How many fallback jobs the workflow text names for reading the no-machine answer.
   */
  const fallbackJobsNamed = suiteWorkflow.split('needs.rented.outputs.no-machine == \'true\' || inputs.archive-run != \'\'')
    .length
    - 1;
  hold({
    claim: 'the suite workflow calls one rented-machines workflow job and runs the GitHub parts only when no machine can be rented or an archive run is reused',
    holds: suiteWorkflow.includes('uses: ./.github/workflows/git-wrapper-zfs-worktree-tests-on-rented-machines.yml',)
      && (fallbackJobsNamed >= FALLBACK_JOBS_READING_NO_MACHINE)
      && suiteWorkflow.includes(`rental: \${{ inputs.rental || '' }}`,)
      && suiteWorkflow.includes('pattern: suite-share-*',)
      && suiteWorkflow.includes('name: check every share and test',),
  },);
  hold({
    claim: 'the rented-machines workflow signs in at Google with its own job note, runs zfs-add-suite on gcloud through the runner, and leaves the plans and share logs the last check reads',
    holds: rentedWorkflow.includes('id-token: write',)
      && rentedWorkflow.includes('node package/monorepo-task/core-exec/src/ci-google-sign-in.ts',)
      && rentedWorkflow.includes('node package/monorepo-task/core-exec/src/ci-zfs-suite-on-rented-machines.ts',)
      && rentedWorkflow.includes('name: zfs-add-tests-build',)
      && rentedWorkflow.includes('name: zfs-add-tests-library-build',)
      && rentedWorkflow.includes('name: suite-share-rented',)
      && rentedRunner.includes('\'zfs-add-suite\'',)
      && rentedRunner.includes('\'--backend\'',)
      && rentedRunner.includes('\'gcloud\'',)
      && signInScript.includes('print-access-token',),
  },);
}

//endregion Claims
