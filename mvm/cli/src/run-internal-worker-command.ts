/**
 The hidden words that make this program run one of its own background
 workers: the IAP tunnel ProxyCommand and the detached kept-disk sweep.

 @module
 */

import { runInternalSweepCommand, } from './background-sweeps-for-a-command.ts';

//region Names

/**
 Returned when the arguments name no background worker of this program.
 */
export const NO_INTERNAL_WORKER: unique symbol = Symbol('returned when no internal worker was named');

//endregion Names

//region Workers

/**
 Runs the background worker one hidden word names, when the first word names one.

 @param rawArgs - process arguments after the script name

 @returns the exit status the worker answered, or {@link NO_INTERNAL_WORKER}

 @example
 ```ts
 const code = await runInternalWorkerCommand({ rawArgs });
 ```
 */
export async function runInternalWorkerCommand({
  rawArgs,
}: {
  readonly rawArgs: readonly string[];
},): Promise<number | typeof NO_INTERNAL_WORKER> {
  /**
   Whether one of the background sweeps answered this command line.
   */
  const swept = await runInternalSweepCommand({ rawArgs, },);
  if (swept)
    return 0;
  if (rawArgs[0] === '--internal-iap-tunnel') {
    /**
     Module running the hidden tunnel ProxyCommand.
     */
    const { runIapTunnelProcess, } = await import('./backend/gcloud/iap-tunnel-process.ts');
    return await runIapTunnelProcess(rawArgs.slice(1,),);
  }
  if (rawArgs[0] === '--internal-gcloud-kept-disk-sweep') {
    /**
     Module running the detached kept-disk sweep worker.
     */
    const { runGcloudKeptDiskSweepWorker, } = await import('./backend/gcloud/run-commit-kept-disk-sweep-worker.ts');
    await runGcloudKeptDiskSweepWorker({ taskJson: rawArgs[1] ?? '', },);
    return 0;
  }
  return NO_INTERNAL_WORKER;
}

//endregion Workers
