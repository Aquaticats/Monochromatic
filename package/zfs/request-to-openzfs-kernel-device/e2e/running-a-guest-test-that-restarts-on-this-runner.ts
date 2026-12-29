// Running one ZFS guest test that needs a restart on a throwaway GitHub runner.
//
// What:  prepares this runner as the guest, builds the library test binary and release binary, builds a rootfs for a
//        podman container that boots its own systemd against the runner's kernel and OpenZFS module, lays out the step
//        19 pool inside it, and drives the boot arm's phases across container restarts.
// Why:  a GitHub runner loses its job on a machine reboot, so the restart is a container stop and start with a fresh
//        systemd and a fresh pool import from the cache file.

import {
  resolve,
} from 'node:path';

import {
  host,
} from './host-commands.ts';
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
  GUEST_RELEASE_BINARY,
  GUEST_ROOTFS,
  GUEST_RUNNER_FOLDER,
  GUEST_TEST_BINARY,
  INSTALLED_PROGRAM,
  inContainerCommand,
  layoutScript,
  phaseScript,
  POOL,
  recordCheckoutScript,
  rootfsScript,
  waitForBootScript,
} from './the-restart-guest-setup-on-this-runner.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 How long this runner's build of the test and release programs may take.
 */
const BUILD_TIMEOUT_MS = 1_500_000;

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
 Build the test and release programs on this runner and install them where the container reads them.

 @param options - run options

 @throws Error when the cargo build or the install failed

 @example
 ```ts
 await buildAndInstallPrograms(options);
 ```
 */
async function buildAndInstallPrograms(options: Options,): Promise<void> {
  /**
   The wrapper crate the test and release programs are built from.
   */
  const crateDirectory = resolve(
    options.wrapperCrate,
    'package/git-policy/cli',
  );
  host({
    options,
    command: 'sh',
    args: [
      '-ec',
      [
        'set -eu',
        'mkdir --parents target',
        String.raw`cargo build --locked --bins --message-format=json > target/restart-bins.json`,
        String.raw`cargo test --lib --locked --features test-only-switches --no-run --message-format=json > target/restart-lib-test.json`,
        String.raw`binary=$(node -e 'const fs=require("node:fs"); const rows=fs.readFileSync(process.argv[1],"utf8").split("\n").filter((line)=>line.length>0).map((line)=>JSON.parse(line)); const found=rows.filter((row)=>row.reason==="compiler-artifact" && typeof row.executable==="string" && row.executable.length>0 && row.target && Array.isArray(row.target.kind) && row.target.kind.includes("lib")); const last=found[found.length-1]; if (!last) { process.exit(1); } process.stdout.write(last.executable);' target/restart-lib-test.json)`,
        String.raw`built=$(node -e 'const fs=require("node:fs"); const rows=fs.readFileSync(process.argv[1],"utf8").split("\n").filter((line)=>line.length>0).map((line)=>JSON.parse(line)); const found=rows.filter((row)=>row.reason==="compiler-artifact" && typeof row.executable==="string" && row.executable.length>0 && row.target && Array.isArray(row.target.kind) && row.target.kind.includes("bin")); const last=found[found.length-1]; if (!last) { process.exit(1); } process.stdout.write(last.executable);' target/restart-bins.json)`,
        'test -x "$binary"',
        'test -x "$built"',
        `install --mode=0755 "$binary" ${GUEST_ROOTFS}/tmp/lib-test-binary`,
        `install --mode=0755 "$built" ${GUEST_ROOTFS}/tmp/monochromatic-git-policy-cli`,
      ].join('\n',),
    ],
    log: 'restart-build.log',
    timeoutMs: BUILD_TIMEOUT_MS,
    workingFolder: crateDirectory,
  },);
  await guest({
    options,
    script: [
      'set -eu',
      `install --directory --mode=0755 ${GUEST_RUNNER_FOLDER}`,
      `install --mode=0755 ${GUEST_ROOTFS}/tmp/lib-test-binary ${GUEST_TEST_BINARY}`,
      `install --mode=0755 ${GUEST_ROOTFS}/tmp/monochromatic-git-policy-cli ${GUEST_RELEASE_BINARY}`,
      'install --directory --mode=0755 /usr/libexec/monochromatic-git-policy-cli',
      'install --directory --mode=0755 /etc/zfs/zed.d',
      `install --mode=0755 --owner=root --group=root ${GUEST_RELEASE_BINARY} ${INSTALLED_PROGRAM}`,
      `ln --symbolic --force ${INSTALLED_PROGRAM} /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets`,
      `rm --force ${GUEST_ROOTFS}/tmp/lib-test-binary ${GUEST_ROOTFS}/tmp/monochromatic-git-policy-cli`,
    ].join('\n',),
    log: 'restart-install-programs.log',
    timeout: CONTAINER_STEP_TIMEOUT_MS,
  },);
}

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
  await buildAndInstallPrograms(options,);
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
        `podman run ${containerRunArguments()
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
