/**
 Starting one AWS dev-tools image bake in a detached process, so the run that
 needs it loses no time and the bake outlives that run.

 The detached worker runs this program again with the hidden bake flag, so
 every file kept beside this one stays out of a run's start-up.

 @module
 */

import {
  scriptOfTheMvmCommand,
  startDetachedProcess,
} from '../background-process.ts';

//region Starting

/**
 Hidden command-line word that runs the AWS dev-tools image bake in its own
 process.
 */
export const INTERNAL_AWS_BAKE_FLAG = '--internal-aws-bake';

/**
 Environment variable set to `0` to start no dev-tools image bake beside a run,
 for a stand-in guest that has no bake of its own.
 */
export const AWS_BAKE_START_ENV = 'MVM_AWS_BAKE_START';

/**
 Starts one AWS dev-tools image bake in a detached process, so the run that
 needs it loses no time and the bake outlives that run.

 @param region - region the bake machine and image stand in

 @param rl - logger

 @param root - repository root, or omitted to read the working folder's

 @returns whether a process was started

 @example
 ```ts
 const started = await startAwsDevToolsImageBake({ region: 'us-east-1', rl });
 ```
 */
export async function startAwsDevToolsImageBake({
  region,
  rl,
  root,
}: {
  readonly region: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void
  };
  readonly root?: string;
}): Promise<boolean> {
  if ((process.env[AWS_BAKE_START_ENV] ?? '') === '0') {
    rl.debug('MVM_AWS_BAKE_START is 0, so no AWS dev-tools image bake was started',);
    return false;
  }
  /**
   Script of the mvm command, which the detached worker runs.
   */
  const entry = await scriptOfTheMvmCommand();
  if (entry === '') {
    rl.debug('no mvm command stands beside this code, so no AWS dev-tools image bake was started',);
    return false;
  }
  startDetachedProcess({
    args: [
      entry,
      INTERNAL_AWS_BAKE_FLAG,
      JSON.stringify({
        ...((root === undefined) ? {} : { root, }),
        region,
      },),
    ],
    executable: process.execPath,
  },);
  rl.info(`started an AWS dev-tools image bake in the background for ${region}`,);
  return true;
}

//endregion Starting
