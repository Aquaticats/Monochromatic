#!/usr/bin/env node

/**
 The step of `.github/workflows/ide-release-x64-on-rented-machines.yml` that rents one machine through `mvm` for an x64
 leg of the IDE release. When no machine can be rented it says so with `no-machine=true` and the caller's job runs the
 leg on GitHub's machine instead.

 Reads `LEG` (`tests` or `build`), `VERSION` for the build leg and `MACHINE_NAME`. Imports only `node:` modules and
 sibling files that do, so it runs on the runner's own Node.

 @example
 ```bash
 LEG='tests' MACHINE_NAME='id-x64-tests-9-1' node package/monorepo-task/core-exec/src/ide-release-x64-on-rented-machines.ts
 ```
 */

import {
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  NO_MACHINE_STATUS,
} from './ci-rented-machine-rules.ts';
import {
  ideReleaseRentedLegMvmArguments,
  RENTED_LEG_CACHE,
} from './ide-release-x64-rented-machines.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Rents a machine for one x64 leg of the IDE release and ends with its status.

 @example
 ```ts
 await rentTheLeg();
 ```
 */
async function rentTheLeg(): Promise<void> {
  /**
   The leg the machine runs.
   */
  const leg = requiredEnvironment('LEG',);
  if ((leg !== 'tests') && (leg !== 'build'))
    failWith({
      message: `::error::LEG names ${leg}, and a rented x64 leg of the IDE release is tests or build.`,
      status: 1,
    },);
  /**
   The released version, which only the build leg uses.
   */
  const version = leg === 'build' ? requiredEnvironment('VERSION',) : '';
  /**
   The name of the machine, unique to this run and attempt.
   */
  const machineName = requiredEnvironment('MACHINE_NAME',);
  /**
   Where `mvm` puts the pulled files.
   */
  const folder = join(
    process.cwd(),
    RENTED_LEG_CACHE,
    leg,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The program of `mvm`, which runs from its source.
   */
  const mvm = join(
    process.cwd(),
    'package/mvm/cli/src/cli.ts',
  );
  /**
   How mvm ended.
   */
  const { status, } = await runProgram({
    file: process.execPath,
    args: [
      mvm,
      ...ideReleaseRentedLegMvmArguments({
        leg,
        version,
        machineName,
      },),
    ],
    cwd: folder,
  },);
  if (status === NO_MACHINE_STATUS) {
    say(`::notice::No machine could be rented at Google just now, so the x64 ${leg} leg of the IDE release runs on GitHub's machine instead, which takes longer.`,);
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: 'no-machine=true\n',
    },);
    return;
  }
  if (status !== 0)
    throw new StepExitError(status,);
}

await runStep(rentTheLeg,);
