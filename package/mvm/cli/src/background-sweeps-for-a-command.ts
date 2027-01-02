/**
 The background sweeps every command runs after selecting its backend: the
 provider-record sweep that ends machines runs left behind, and the Google Cloud
 sweep that ends machines gone `run-commit` runs left on any worktree. A sweep
 failure leaves one line on standard error and never fails the command.

 Also runs the detached sweep workers a command line names before ordinary
 parsing.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { isAbsentPathError, } from './path-exists.ts';
import { sweepStaleRunCommitLocks, } from './backend/run-commit/run-commit-lock.ts';
import {
  INTERNAL_RUN_OWNED_SWEEP_FLAG,
  sweepEndedRunMachines,
} from './backend/run-owned-machines.ts';
import type { BackendKind, } from './backend/types.ts';

//region Constants

/**
 Hidden command-line word that runs the Google Cloud gone-run machine sweep in
 its own process.
 */
export const INTERNAL_GCLOUD_GONE_RUN_SWEEP_FLAG = '--internal-gcloud-gone-run-sweep';

/**
 Commands that start the Google Cloud gone-run machine sweep: listing machines
 or kept leftovers; a run-commit starts it beside its own setup. Every other
 command asks Google Cloud only what it needs itself.
 */
const GCLOUD_SWEEP_COMMANDS: ReadonlySet<string> = new Set([
  'leftovers',
  'list',
],);

//endregion Constants

//region Internal commands

/**
 Runs the detached worker a hidden command line names and answers whether it
 was one, so the ordinary parser never sees it.

 @param rawArgs - arguments after the script name

 @returns whether a worker ran

 @example
 ```ts
 if (await runInternalSweepCommand({ rawArgs })) process.exit(0);
 ```
 */
export async function runInternalSweepCommand({
  rawArgs,
}: {
  readonly rawArgs: readonly string[];
},): Promise<boolean> {
  if (rawArgs[0] === INTERNAL_RUN_OWNED_SWEEP_FLAG) {
    /**
     Module running the detached provider-record sweep worker.
     */
    const { runOwnedMachineSweepWorker, } = await import('./backend/run-owned-machine-sweep-worker.ts');
    await runOwnedMachineSweepWorker({ kindWord: rawArgs[1] ?? '', },);
    return true;
  }
  if (rawArgs[0] === INTERNAL_GCLOUD_GONE_RUN_SWEEP_FLAG) {
    /**
     Module running the detached Google Cloud gone-run machine sweep worker.
     */
    const { runGcloudGoneRunMachineSweepWorker, } = await import('./backend/gcloud/gone-run-machine-sweep-worker.ts');
    await runGcloudGoneRunMachineSweepWorker({ taskJson: rawArgs[1] ?? '', },);
    return true;
  }
  if (rawArgs[0] === '--internal-aws-bake') {
    /**
     Module running the detached AWS dev-tools image bake worker.
     */
    const { runAwsBakeWorker, } = await import('./backend/aws/stored-image-bake-worker.ts');
    await runAwsBakeWorker({ taskJson: rawArgs[1] ?? '', },);
    return true;
  }
  if (rawArgs[0] === '--internal-beam-run-commit-template-sweep') {
    /**
     Module running the detached Beam run-commit template sweep worker.
     */
    const { runBeamRunCommitTemplateSweepWorker, } = await import('./backend/beam/run-commit-template-sweep.ts');
    await runBeamRunCommitTemplateSweepWorker();
    return true;
  }
  return false;
}

//endregion Internal commands

//region Command sweeps

/**
 Starts the background sweeps a command runs for its backend: the provider
 record sweep unless the command itself is a destroy, and the Google Cloud
 gone-run machine sweep for a gcloud list or leftovers command, which
 a run-commit starts beside its own setup after holding its run lock instead.

 @param kind - backend kind the command named

 @param cmd - command word the command line named

 @example
 ```ts
 await sweepMachinesOfEndedRuns({ cmd: 'list', kind: 'gcloud' });
 ```
 */
export async function sweepMachinesOfEndedRuns({
  cmd,
  kind,
}: {
  readonly kind: BackendKind;
  readonly cmd: string;
},): Promise<void> {
  if (cmd !== 'destroy') {
    try {
      await sweepStaleRunCommitLocks();
      await sweepEndedRunMachines({ kind, },);
    }
    catch (error: unknown) {
      if (!isAbsentPathError(error,))
        process.stderr
          .write(`mvm: could not sweep the machines runs left: ${caughtValueText(error,)}\n`,);
    }
  }
  /**
   Whether this command starts the Google Cloud gone-run machine sweep itself.
   */
  const sweepsGcloudMachines = (kind === 'gcloud')
    && GCLOUD_SWEEP_COMMANDS.has(cmd,);
  if (sweepsGcloudMachines) {
    /**
     Module starting the detached Google Cloud gone-run machine sweep.
     */
    const { startGcloudGoneRunMachineSweep, } = await import('./backend/gcloud/gone-run-machine-sweep-worker.ts');
    try {
      await startGcloudGoneRunMachineSweep();
    }
    catch (error: unknown) {
      if (!isAbsentPathError(error,))
        process.stderr
          .write(`mvm: could not sweep the Google Cloud machines runs left: ${caughtValueText(error,)}\n`,);
    }
  }
}

//endregion Command sweeps
