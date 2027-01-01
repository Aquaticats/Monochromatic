/**
 Stand-in child for the Beam container `run-commit` cases.

 It runs the built virtual provider with a threshold resource probe over the
 `LXO` limit, so the local offer is skipped, and with the real Beam container
 backend whose `beam` command is the stand-in named by `MVM_BEAM_COMMAND`.
 Every other provider is a stand-in that throws if called, so no test can reach
 a real provider.

 A case starts it as `node <this file>` with the fixture worktree as its working
 folder and its own sandbox `HOME` and Beam stand-in variables in its
 environment. The run's own standard output and standard error reach the case's
 pipes, and the child ends with the command's exit status, as `mvm run-commit`
 does.

 This file is a fixture, not a test.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  beamContainerBackend,
  ContainerRouteFailureError,
  LXO_THRESHOLD_PERCENT,
  createAsksEachPlaceInTurnBackend,
  RUN_COMMIT_NO_MACHINE_EXIT_STATUS,
  RunCommitNoMachineError,
  type Backend,
  type CreatedMachine,
  type Leftover,
  type VmInfo,
} from '../../../dist/final/node/index.mjs';

//region Constants

/**
 A share above the `LXO` threshold, in percent.
 */
const OVER_PERCENT = LXO_THRESHOLD_PERCENT + 1;

/**
 The machine reading a resource above the `LXO` threshold, which sends a
 container job to every other place before this workstation.
 */
const OVER_THRESHOLD_READING = {
  atOrAboveThreshold: true,
  fraction: OVER_PERCENT / 100,
  resource: 'memory',
  source: '/fixture/meminfo',
  status: 'measured' as const,
  total: 100,
  used: OVER_PERCENT,
};

/**
 Exit status a shell reports when its destroy did not confirm the machine gone.
 */
const MACHINE_MAY_STILL_STAND_EXIT_STATUS = 3;

//endregion Constants

//region Stand-in providers

/**
 Builds a provider backend that fails the case if anything calls it.

 @param kind - provider word the refusal names

 @returns the backend

 @example
 ```ts
 const unused = refuseCalls('beam');
 ```
 */
function refuseCalls(kind: string,): Backend {
  return {
    clone: function clone(): Promise<void> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    create: function create(): Promise<CreatedMachine> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    destroy: function destroy(): Promise<void> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    destroyAll: function destroyAll(): Promise<void> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    exec: function exec(): Promise<never> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    leftovers: function leftovers(): Promise<readonly Leftover[]> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    list: function list(): Promise<readonly VmInfo[]> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    pullFile: function pullFile(): Promise<never> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    pushFile: function pushFile(): Promise<never> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    run: function run(): Promise<never> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    shell: function shell(): Promise<void> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    sizes: function sizes(): Promise<never> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
    update: function update(): Promise<void> {
      return Promise.reject(new Error(`the run-commit container case reached the ${kind} provider`,),);
    },
  };
}

//endregion Stand-in providers

//region The run

/**
 The virtual provider under test, with the real Beam container backend and
 every other provider refusing calls.
 */
const backend = createAsksEachPlaceInTurnBackend({
  spotProviderVerdicts: function noNaughtySpotProviders() {
    return Promise.resolve(new Map(),);
  },
  containerToolchain: function containerToolchain() {
    return Promise.resolve({
      platform: 'linux',
      podman: true,
      reason: '',
      usable: true,
    },);
  },
  logReadings: function logReadings(readings,) {
    /**
     Resource readings the fixture must have measured.
     */
    const { readings: measured, } = readings;
    if (measured.length === 0)
      throw new Error('the over-threshold fixture must measure at least one resource',);
  },
  probeResources: function overThreshold() {
    return Promise.resolve({
      atOrAboveThreshold: true,
      readings: [OVER_THRESHOLD_READING,],
      thresholdResource: OVER_THRESHOLD_READING,
    },);
  },
  providers: {
    aws: refuseCalls('aws',),
    beam: refuseCalls('beam',),
    'beam-container': beamContainerBackend,
    gcloud: refuseCalls('gcloud',),
    'gcloud-run': refuseCalls('gcloud-run',),
    libvirt: refuseCalls('libvirt',),
    // Passed over for its load, this workstation is asked after every other place, and here it has no room either.
    podman: {
      ...refuseCalls('podman',),
      create: function create(): Promise<CreatedMachine> {
        return Promise.reject(new ContainerRouteFailureError({
          kind: 'capacity',
          message: 'this workstation had no room for the container either',
        },),);
      },
    },
  },
},);

try {
  /**
   What the run answered.
   */
  const outcome = await backend.runCommit?.({
    prefix: 'rq',
    words: ['true',],
  },);
  if (outcome === undefined)
    throw new Error('the virtual provider has no runCommit operation',);
  if (outcome.exitCode !== 0)
    process.exitCode = outcome.exitCode;
  else if (!outcome.machineGone)
    process.exitCode = MACHINE_MAY_STILL_STAND_EXIT_STATUS;
}
catch (error: unknown) {
  process.stderr
    .write(`${caughtValueText(error,)}\n`,);
  process.exitCode = (error instanceof RunCommitNoMachineError)
    ? RUN_COMMIT_NO_MACHINE_EXIT_STATUS
    : 1;
}

//endregion The run
