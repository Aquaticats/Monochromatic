#!/usr/bin/env node
import { declareThatThisProgramRunsItsOwnWorkers, } from './backend/background-process.ts';
import { runCliDispatch, } from './cli-dispatch.ts';
import { splitGlobalFlags, } from './index-parsers.ts';
import { runInternalSweepCommand, } from './background-sweeps-for-a-command.ts';

//region Infra flags: stripped before parsing (logger reads --verbose from raw argv; --backend selects the backend)

/**
 Raw args after the script name.
 */
const rawArgs = process.argv
  .slice(2,);

// The hidden words of every background worker are answered right below, before anything else is read.
declareThatThisProgramRunsItsOwnWorkers();

if (rawArgs[0] === '--internal-iap-tunnel') {
  /**
   Module running the hidden tunnel ProxyCommand.
   */
  const { runIapTunnelProcess, } = await import('./backend/gcloud/iap-tunnel-process.ts');
  process.exit(
    await runIapTunnelProcess(rawArgs.slice(1,),),
  );
}

if (rawArgs[0] === '--internal-gcloud-kept-disk-sweep') {
  /**
   Module running the detached kept-disk sweep worker.
   */
  const { runGcloudKeptDiskSweepWorker, } = await import('./backend/gcloud/run-commit-kept-disk-sweep-worker.ts');
  await runGcloudKeptDiskSweepWorker({ taskJson: rawArgs[1] ?? '', },);
  process.exit(0);
}

if (await runInternalSweepCommand({ rawArgs, },))
  process.exit(0);

/**
 Index of the `--` separator, or end-of-args when absent.
 Infrastructure flags are only stripped before this boundary.
 */
const doubleDashIndex = rawArgs.indexOf('--',);

/**
 Boundary past which tokens belong to the VM command and must not be touched.
 */
const boundary = (doubleDashIndex === (-1)) ? rawArgs.length : doubleDashIndex;

/**
 Keep guest arguments intact when parsing global flags.
 */
const {
  backendValue,
  filteredArgs,
  hostValue,
} = splitGlobalFlags({
  rawArgs,
  boundary,
},);

//endregion Infra flags

await runCliDispatch({
  backendValue,
  boundary,
  filteredArgs,
  hostValue,
  rawArgs,
},);
