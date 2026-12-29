// Running one ZFS guest test that needs a restart on a throwaway GitHub runner.
//
// What:  prepares this runner as the guest, builds the library test binary and release binary, builds a rootfs for a
//        podman container that boots its own systemd against the runner's kernel and OpenZFS module, lays out the step
//        19 pool inside it, and drives the boot arm's phases across container restarts.
// Why:  a GitHub runner loses its job on a machine reboot, so the restart is a container stop and start with a fresh
//        systemd and a fresh pool import from the cache file.

import {
  buildAndInstallRestartedGuestPrograms,
} from './building-the-programs-a-restarted-guest-runs.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  prepareThisMachineAsGuest,
} from './preparing-this-machine-as-the-add-suite-guest.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  attemptPhase,
  CONTAINER_STEP_TIMEOUT_MS,
  failingBoot,
  restartGuest,
  runStep,
} from './running-a-restart-guest-phase-on-this-runner.ts';
import {
  containerRunArguments,
  GUEST_CONTAINER,
  inContainerCommand,
  layoutScript,
  phaseScript,
  POOL,
  recordCheckoutScript,
  rootfsScript,
  waitForBootScript,
} from './the-restart-guest-setup-on-this-runner.ts';
import {
  limitArgumentsOfARestartedGuest,
} from './the-limits-of-a-restarted-guest-container.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 The first restart number a failing boot takes.
 */
const FIRST_FAILING_BOOT_INDEX = 3;

/**
 The second restart number a failing boot takes.
 */
const SECOND_FAILING_BOOT_INDEX = FIRST_FAILING_BOOT_INDEX + 1;

/**
 The third restart number a failing boot takes.
 */
const THIRD_FAILING_BOOT_INDEX = SECOND_FAILING_BOOT_INDEX + 1;

/**
 Run the boot arm's phases on this runner and fail when any phase's test fails.

 @param options - run options naming the log folder and checkout

 @throws Error when the build, layout, restart or one phase's test failed

 @example
 ```ts
 await runRestartGuestTestOnThisRunner(options);
 ```
 */
export async function runRestartGuestTestOnThisRunner(options: Options,): Promise<void> {
  await prepareThisMachineAsGuest(options,);
  await guest({
    options,
    script: rootfsScript(),
    log: 'restart-rootfs.log',
    timeout: CONTAINER_STEP_TIMEOUT_MS,
  },);
  await buildAndInstallRestartedGuestPrograms({
    options,
    testWords: '--lib',
    testKind: 'lib',
    logPrefix: 'restart',
  },);
  /**
   The failure a restarted phase threw, kept until the container is removed.
   */
  const failure = await attemptPhase(async function runPhases(): Promise<void> {
    await runStep({
      options,
      log: 'restart-container-start.log',
      script: [
        'set -eu',
        `podman rm --force ${GUEST_CONTAINER} 2>/dev/null || true`,
        `podman run ${[
          ...limitArgumentsOfARestartedGuest(),
          ...containerRunArguments(),
        ]
          .map(function shellWord(word: string,): string {
            return shellQuote(word,);
          },)
          .join(' ',)}`,
        waitForBootScript('boot-1',),
      ].join('\n',),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStep({
      options,
      log: 'restart-layout.log',
      script: inContainerCommand([
        layoutScript(),
        recordCheckoutScript(),
      ].join('\n',),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStep({
      options,
      log: 'restart-phase-install.log',
      script: inContainerCommand(phaseScript({
        phase: 'install',
      },),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await restartGuest({
      options,
      label: 'boot-2',
      index: 1,
    },);
    await runStep({
      options,
      log: 'restart-phase-read-healthy-1.log',
      script: inContainerCommand(phaseScript({
        phase: 'read',
        expectation: 'healthy',
      },),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await runStep({
      options,
      log: 'restart-phase-clone.log',
      script: inContainerCommand(phaseScript({
        phase: 'clone',
        slot: 'one',
      },),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await restartGuest({
      options,
      label: 'boot-3',
      index: 2,
    },);
    await runStep({
      options,
      log: 'restart-phase-read-healthy-2.log',
      script: inContainerCommand(phaseScript({
        phase: 'read',
        expectation: 'healthy',
        slot: 'one',
      },),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
    await failingBoot({
      options,
      provider: 'import',
      index: FIRST_FAILING_BOOT_INDEX,
    },);
    await failingBoot({
      options,
      provider: 'key',
      index: SECOND_FAILING_BOOT_INDEX,
    },);
    await failingBoot({
      options,
      provider: 'checkout-mount',
      index: THIRD_FAILING_BOOT_INDEX,
    },);
    await runStep({
      options,
      log: 'restart-phase-remove.log',
      script: inContainerCommand(phaseScript({
        phase: 'remove',
      },),),
      timeout: CONTAINER_STEP_TIMEOUT_MS,
    },);
  },);
  /**
   Whether the caller asked to keep the container and pool for a later phase try.
   */
  const { ZFS_RESTART_KEEP_CONTAINER, } = process.env;
  /**
   Whether the container and pool stay for another phase try.
   */
  const keepContainer = ZFS_RESTART_KEEP_CONTAINER === '1';
  if (keepContainer) {
    console.log(`restart guest: kept ${GUEST_CONTAINER} and pool ${POOL} for a later phase try`,);
  }
  else {
    try {
      await guest({
        options,
        script: [
          'set -eu',
          `podman stop --time 30 ${GUEST_CONTAINER} 2>/dev/null || true`,
          `podman rm --force ${GUEST_CONTAINER} 2>/dev/null || true`,
          `LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib PATH=/opt/openzfs-2.4.4/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin zpool export -f ${POOL} || true`,
        ].join('\n',),
        log: 'restart-cleanup.log',
        timeout: CONTAINER_STEP_TIMEOUT_MS,
      },);
    }
    catch (cleanupError) {
      console.log(`restart guest: cleanup failed: ${String(cleanupError,)}`,);
    }
  }
  if (Error.isError(failure,))
    throw failure;
  if (failure !== undefined)
    throw new Error('a restart phase failed with a value that is no error',);
}
