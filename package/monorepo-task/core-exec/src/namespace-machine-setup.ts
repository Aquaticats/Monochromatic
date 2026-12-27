#!/usr/bin/env node

/**
 The step of `.github/actions/namespace-machine-setup`: gives a GitHub Actions job on a Namespace machine what a GitHub
 machine has and what the Namespace cache volume keeps, and does nothing on any other machine.

 On a machine whose `RUNNER_NAME` starts with `nsc-`, it binds the cache folders below `/cache` into the runner's home
 folder, sets Cargo's build folder one folder above the checkout so every Pants task finds it, keeps only the build cache
 of the Rust toolchain `chromapm.lock.json` records, gives the job a runtime folder, installs the Ubuntu packages a GitHub
 machine has, when the job says it needs containers makes `/dev/net/tun` ready and names the feature label a machine
 without it lacks, and when the job asks for a control group of its own moves its processes into one under
 `/sys/fs/cgroup`. On any other machine it prints what it is and does nothing.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @example
 ```bash
 RUNNER_NAME=nsc-ubuntu CACHES=true CONTAINERS=true CONTROL_GROUP=true node package/monorepo-task/core-exec/src/namespace-machine-setup.ts
 ```
 */

import { userInfo, } from 'node:os';

import {
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  prepareCache,
  writeCargoConfig,
} from './namespace-machine-setup-cache.ts';
import { giveControlGroup, } from './namespace-machine-setup-control-group.ts';
import {
  booleanInputOf,
  CACHES_VARIABLE,
  CONTAINERS_VARIABLE,
  CONTROL_GROUP_VARIABLE,
  NAMESPACE_RUNNER_PREFIX,
} from './namespace-machine-setup-inputs.ts';
import {
  giveRuntimeFolder,
  installUbuntuPackages,
  makeTunDevice,
} from './namespace-machine-setup-machine.ts';

/**
 Prepares a Namespace machine for the job that called it, and on any other machine prints why it does nothing.

 @throws {@link StepExitError} With the failed program's own status, or with a message naming an input or the lock row
 it cannot read

 @example
 ```ts
 await prepareNamespaceMachine();
 ```
 */
async function prepareNamespaceMachine(): Promise<void> {
  /**
   The runner's name, which starts with `nsc-` on a Namespace machine.
   */
  const runnerName = requiredEnvironment('RUNNER_NAME',);
  if (!runnerName.startsWith(NAMESPACE_RUNNER_PREFIX,)) {
    say(`namespace-machine-setup: ${runnerName} is not a Namespace machine (its name does not start with ${NAMESPACE_RUNNER_PREFIX}), so this step does nothing.`,);
    return;
  }
  /**
   Whether the job asked for the cache volume's kept folders.
   */
  const caches = booleanInputOf({
    name: CACHES_VARIABLE,
    fallback: true,
  },);
  /**
   Whether the job builds or runs containers.
   */
  const containers = booleanInputOf({
    name: CONTAINERS_VARIABLE,
    fallback: false,
  },);
  /**
   Whether the job asks for a control group of its own rather than the root group.
   */
  const controlGroup = booleanInputOf({
    name: CONTROL_GROUP_VARIABLE,
    fallback: false,
  },);
  /**
   The folder the step runs in, which is the checkout.
   */
  const cwd = process.cwd();
  /**
   The runner's home folder, whose folders the cache binds sit in.
   */
  const home = requiredEnvironment('HOME',);
  /**
   The runner's account and group, which own the cache folders and the runtime folder.
   */
  const identity = userInfo();
  /**
   The runner's user and group as `chown` takes them.
   */
  const owner = `${String(identity.uid,)}:${String(identity.gid,)}`;
  if (caches) {
    await prepareCache({
      home,
      owner,
      cwd,
    },);
  }
  /**
   Folder one above the checkout, where Cargo reads the configuration the step writes.
   */
  const runnerWorkspace = requiredEnvironment('RUNNER_WORKSPACE',);
  await writeCargoConfig({
    home,
    runnerWorkspace,
  },);
  await giveRuntimeFolder({
    identity,
    cwd,
  },);
  if (controlGroup) await giveControlGroup({
    identity,
    cwd,
  },);
  await installUbuntuPackages({
    containers,
    cwd,
  },);
  if (containers) await makeTunDevice({ cwd, },);
}

await runStep(prepareNamespaceMachine,);
