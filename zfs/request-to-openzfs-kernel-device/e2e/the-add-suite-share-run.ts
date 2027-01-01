// Running one share after its plan, recording a preparation failure where the check job reads it.

import {
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  runAccountArm,
  runSuiteShare,
} from './pulling-an-add-suite-guest-log.ts';
import {
  prepareJoinedModuleOnThisMachine,
  primeJoinedModuleOnThisMachine,
} from './preparing-a-joined-module-on-this-machine.ts';
import {
  preparePoolOnThisMachine,
  prepareThisMachineAsGuest,
} from './preparing-this-machine-as-the-add-suite-guest.ts';
import {
  guest,
  guestCapture,
} from './running-a-command-on-the-guest.ts';
import {
  addSuiteFiltersetOf,
} from './the-add-suite-split-across-guests.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import {
  OPENZFS_PREFIX,
} from './the-guest-and-openzfs-paths.ts';
import {
  joinedModuleEnvironmentWords,
} from './the-step-10-arm-paths.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  installZfsAddTestsBuild,
} from './what-the-add-tests-build-installs.ts';

/**
 The mode every log file this share writes is given.
 */
const LOG_FILE_MODE = 0o600;

/**
 Run one share and return its log, writing a nextest-shaped failure row when a step stops it before the suite.

 @param options - run options naming the share's log folder

 @param module - the share's module name

 @param joinedShare - whether one joined module runs alone on this fresh runner

 @param accountShare - whether the delegated account arm runs alone

 @param assignedNames - the tests this share must run

 @param timings - timing lines this share appends

 @param started - when this share began

 @param shareIndex - this share's index in the plan

 @returns this share's log text and the failure reason when a step failed

 @example
 ```ts
 await runOneAddSuiteShare({ options, module: 'zfs_sweep_guest', joinedShare: true, accountShare: false, assignedNames: [], timings: [], started: 0, shareIndex: 0 });
 ```
 */
export async function runOneAddSuiteShare({
  options,
  module,
  joinedShare,
  accountShare,
  assignedNames,
  timings,
  started,
  shareIndex,
}: {
  readonly options: Options;
  readonly module: string;
  readonly joinedShare: boolean;
  readonly accountShare: boolean;
  readonly assignedNames: readonly string[];
  readonly timings: string[];
  readonly started: number;
  readonly shareIndex: number;
},): Promise<{
  readonly logText: string;
  readonly failureReason: string;
}> {
  /**
   The step this share is in, for a failure row that names what failed.
   */
  const state = {
    step: joinedShare ? `preparing the runner for ${module}` : 'preparing the add suite guest',
  };
  try {
    if (joinedShare) {
      await prepareJoinedModuleOnThisMachine({
        options,
        module,
      },);
    }
    else {
      await prepareThisMachineAsGuest(options,);
      await preparePoolOnThisMachine(options,);
    }
    /**
     The environment this share's tests read: only the joined module's own names, or the add family's names.
     */
    const environment = joinedShare
      ? joinedModuleEnvironmentWords({
        module,
        hostname: options.backend
          .hostnameOf(options.name,),
        sbin: `${OPENZFS_PREFIX}/sbin`,
      },)
        .join(' ',)
      : undefined;
    state.step = 'installing the add tests build';
    await installZfsAddTestsBuild({
      options,
      guest,
      guestCapture,
    },);
    if (joinedShare) {
      state.step = `priming the runner for ${module}`;
      await primeJoinedModuleOnThisMachine({
        options,
        module,
      },);
    }
    state.step = 'running the share';
    /**
     The suite log this share produced.
     */
    const logText = accountShare
      ? await runAccountArm({
        guestOptions: options,
        timings,
      },)
      : (await runSuiteShare({
        guestOptions: options,
        filterset: addSuiteFiltersetOf(assignedNames,),
        assignedNames,
        ...((environment === undefined) ? {} : { environment, }),
        timings,
      },)).text;
    return {
      logText,
      failureReason: '',
    };
  }
  catch (caught) {
    /**
     Why this share stopped before it could produce a nextest log.
     */
    const reason = `${state.step} failed: ${String(caught,)}`;
    /**
     The failure log naming the step that stopped this share.
     */
    const logText = assignedNames
      .map(function failedRow(name: string,): string {
        return `        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${name} (${reason})`;
      },)
      .join('\n',);
    timings.push(`share ${String(shareIndex,)} ${String(secondsSince(started,),)} s`);
    await writeFile(
      join(
        options.logDir,
        accountShare ? 'step10-account.log' : 'step10-suite.log',
      ),
      `${logText}\n`,
      { mode: LOG_FILE_MODE, },
    );
    return {
      logText,
      failureReason: reason,
    };
  }
}
