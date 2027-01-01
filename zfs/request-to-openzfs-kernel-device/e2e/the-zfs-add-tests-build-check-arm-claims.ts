// The claims about the prebuilt arms run on two machines through the stand-in mvm.
//
// What:
//  runs `zfs-add-arm`, `zfs-add-arm-account`, `zfs-add-boot-before`, `zfs-add-power-before`, `zfs-sweep-pool` and
//  `zfs-sweep-arm` against the stand-in `mvm` with the prebuilt build folder named,
//  and reads the pushes, the direct nextest commands and the refusal when no build folder is named.

import { join, } from 'node:path';

import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_GUEST_FOLDER,
  ZFS_ADD_TESTS_NEXTEST_NAME,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
  zfsAddTestsNextestRunCommand,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import { runTheGuestRecipe, } from './running-the-create-step.ts';
import {
  BUILD_DIRECTORY,
  loggedCalls,
  PANTS_CALLS,
  runPrebuiltArm,
  STAND_IN_PROGRAMS,
} from './the-zfs-add-tests-build-check-stands.ts';
import { hold, } from './the-claims-a-check-holds.ts';

//region The claims

/**
 Hold the claims about the prebuilt arms run on two machines through the stand-in mvm.

 @throws Error when an arm's pushes or commands no longer hold what the check claims

 @example
 ```ts
 await holdThePrebuiltArmClaims();
 ```
 */
export async function holdThePrebuiltArmClaims(): Promise<void> {
  /**
   The direct nextest command each prebuilt arm runs.
   */
  const prebuiltRunner = zfsAddTestsNextestRunCommand({},);
  /**
   The first machine's arm run, with the prebuilt build folder named.
   */
  const firstMachineRun = await runPrebuiltArm({
    step: 'zfs-add-arm',
    machineName: 'guest-one',
  },);
  hold({
    claim: `zfs-add-arm succeeds with the prebuilt build on the first machine (said: ${firstMachineRun.said})`,
    holds: firstMachineRun.said === '',
  },);
  /**
   The push calls the first machine's run made.
   */
  const firstPushCalls = firstMachineRun.calls
    .filter(function pushes(call: string,): boolean {
      return call.startsWith('--backend libvirt push ',);
    },);
  /**
   Every call the first machine's run made, as one text.
   */
  const firstExecCalls = firstMachineRun.calls
    .join('\n',);
  hold({
    claim: 'zfs-add-arm pushes the archive, the nextest runner and the workspace files into the first machine',
    holds: firstPushCalls.some(function pushesArchive(call: string,): boolean {
      return call.includes('guest-one',) && call.includes(join(
        BUILD_DIRECTORY,
        ZFS_ADD_TESTS_ARCHIVE_NAME,
      ),);
    },)
      && firstPushCalls.some(function pushesNextest(call: string,): boolean {
        return call.includes('guest-one',) && call.includes(join(
          BUILD_DIRECTORY,
          ZFS_ADD_TESTS_NEXTEST_NAME,
        ),);
      },)
      && firstPushCalls.some(function pushesManifest(call: string,): boolean {
        return call.includes('guest-one',) && call.includes('add-tests-Cargo.toml',);
      },)
      && firstPushCalls.some(function pushesConfig(call: string,): boolean {
        return call.includes('guest-one',) && call.includes('add-tests-nextest.toml',);
      },),
  },);
  hold({
    claim: 'zfs-add-arm runs the nextest archive directly and never compiles in the guest',
    holds: firstExecCalls.includes(prebuiltRunner,)
      && firstExecCalls.includes(`cd ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,)
      && firstExecCalls.includes('sha256sum --check --strict -',)
      && (!firstExecCalls.includes('cargo build'))
      && (!firstExecCalls.includes('cargo nextest run'))
      && (!firstExecCalls.includes('rustc'))
      && (!firstExecCalls.includes('/root/.cargo/bin'))
      && (!firstExecCalls.includes('/opt/zfs-step-10-repo')),
  },);
  hold({
    claim: 'zfs-add-arm starts no in-guest build command when a build is named',
    holds: (await loggedCalls(PANTS_CALLS,))
      .length === 0,
  },);
  /**
   The second machine's arm run, with the same prebuilt build folder named.
   */
  const secondMachineRun = await runPrebuiltArm({
    step: 'zfs-add-arm',
    machineName: 'guest-two',
  },);
  hold({
    claim: `zfs-add-arm succeeds with the same build on a second machine (said: ${secondMachineRun.said})`,
    holds: secondMachineRun.said === '',
  },);
  /**
   The push calls the second machine's run made.
   */
  const secondPushCalls = secondMachineRun.calls
    .filter(function pushes(call: string,): boolean {
      return call.startsWith('--backend libvirt push ',);
    },);
  /**
   Every call the second machine's run made, as one text.
   */
  const secondExecCalls = secondMachineRun.calls
    .join('\n',);
  hold({
    claim: 'the second machine receives the same host archive, and its arm runs the same archived program without a compiler',
    holds: secondPushCalls.some(function pushesArchive(call: string,): boolean {
      return call.includes('guest-two',) && call.includes(join(
        BUILD_DIRECTORY,
        ZFS_ADD_TESTS_ARCHIVE_NAME,
      ),);
    },)
      && secondExecCalls.includes(prebuiltRunner,)
      && (!secondExecCalls.includes('cargo build'))
      && (!secondExecCalls.includes('rustc',))
      && ((await loggedCalls(PANTS_CALLS,)).length === 0),
  },);
  /**
   The delegated account arm's run on the second machine.
   */
  const accountRun = await runPrebuiltArm({
    step: 'zfs-add-arm-account',
    machineName: 'guest-two',
  },);
  hold({
    claim: `zfs-add-arm-account runs the archived delegated arm without a compiler (said: ${accountRun.said})`,
    holds: (accountRun.said === '')
      && accountRun.calls
        .join('\n',)
        .includes(`${prebuiltRunner} --no-fail-fast --status-level pass --filterset "test(=zfs_add_guest::grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy)"`,)
      && accountRun.calls
        .join('\n',)
        .includes('CLI_GIT_ZFS_ADD_ACCOUNT_ARM=1',)
      && ((await loggedCalls(PANTS_CALLS,))
        .length === 0),
  },);
  /**
   The boot-before arm's run on the first machine.
   */
  const bootRun = await runPrebuiltArm({
    step: 'zfs-add-boot-before',
    machineName: 'guest-one',
  },);
  hold({
    claim: `zfs-add-boot-before runs the archived boot arm without a compiler (said: ${bootRun.said})`,
    holds: (bootRun.said === '')
      && bootRun.calls
        .join('\n',)
        .includes(`${prebuiltRunner} --filterset "test(zfs_add_guest::the_boot_arm_reads_a_record_written_before_the_guest_rebooted)"`,)
      && bootRun.calls
        .join('\n',)
        .includes('CLI_GIT_ZFS_ADD_PHASE=before',)
      && (!bootRun.calls
        .join('\n',)
        .includes('cargo build',)),
  },);
  /**
   The power-before arm's run on the second machine, with a stand-in boot-id probe.
   */
  const powerRun = await runPrebuiltArm({
    step: 'zfs-add-power-before',
    machineName: 'guest-two',
    controls: { 'exec-stdout': 'stand-in boot-id probe', },
  },);
  hold({
    claim: `zfs-add-power-before runs the archived power-cut arm without a compiler (said: ${powerRun.said})`,
    holds: (powerRun.said === '')
      && powerRun.calls
        .join('\n',)
        .includes(`${prebuiltRunner} --filterset "test(zfs_add_guest::a_flushed_write_is_read_back_after_the_guest_loses_power)"`,)
      && powerRun.calls
        .join('\n',)
        .includes('CLI_GIT_ZFS_ADD_CUT_POWER=1',)
      && (!powerRun.calls
        .join('\n',)
        .includes('cargo build',)),
  },);
  /**
   The sweep pool's run on the first machine.
   */
  const sweepPoolRun = await runPrebuiltArm({
    step: 'zfs-sweep-pool',
    machineName: 'guest-one',
  },);
  hold({
    claim: `zfs-sweep-pool makes the plain sweep pool and an empty sweep checkout (said: ${sweepPoolRun.said})`,
    holds: (sweepPoolRun.said === '')
      && sweepPoolRun.calls
        .join('\n',)
        .includes('zpool create -f -O mountpoint=none git-policy-cli-store /home/zfs-step-8-sweep-fixture/pool.img',)
      && sweepPoolRun.calls
        .join('\n',)
        .includes('mkdir --parents /root/sweep-checkout',),
  },);
  /**
   The sweep arm's run on the second machine.
   */
  const sweepArmRun = await runPrebuiltArm({
    step: 'zfs-sweep-arm',
    machineName: 'guest-two',
  },);
  /**
   Every call the sweep arm made, as one text.
   */
  const sweepExecCalls = sweepArmRun.calls
    .join('\n',);
  hold({
    claim: `zfs-sweep-arm installs the prebuilt archive and runs every sweep test without a compiler (said: ${sweepArmRun.said})`,
    holds: (sweepArmRun.said === '')
      && sweepExecCalls.includes(`cd ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,)
      && sweepExecCalls.includes(`${prebuiltRunner} --test-threads 1 --no-fail-fast --status-level pass --filterset "test(zfs_sweep_guest::)"`,)
      && sweepExecCalls.includes('CLI_GIT_ZFS_SWEEP_GUEST=guest-two',)
      && sweepExecCalls.includes('CLI_GIT_ZFS_SWEEP_POOL=git-policy-cli-store',)
      && sweepExecCalls.includes('CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin',)
      && sweepExecCalls.includes('CLI_GIT_ZFS_SWEEP_CHECKOUT=/root/sweep-checkout',)
      && sweepExecCalls.includes('a_slot_folder_holding_files_is_refused_and_left_uncovered',)
      && sweepExecCalls.includes('SWEEP slot-files refused slot=notes recorded=false mounted=false entry=person-notes.txt',)
      && sweepExecCalls.includes('sha256sum --check --strict -',)
      && (!sweepExecCalls.includes('cargo build'))
      && (!sweepExecCalls.includes('cargo nextest run'))
      && (!sweepExecCalls.includes('rustc'))
      && (!sweepExecCalls.includes('/root/.cargo/bin')),
  },);
  /**
   The sweep arm's run without a build folder named.
   */
  const sweepNoBuildRun = await runTheGuestRecipe({
    scenario: {
      name: 'zfs-sweep-arm without a build folder',
      backend: 'libvirt',
      machineName: 'guest-sweep-no-build',
      controls: {},
    },
    step: 'zfs-sweep-arm',
    standInPrograms: STAND_IN_PROGRAMS,
  },);
  hold({
    claim: 'zfs-sweep-arm refuses a run that names no build folder before any guest call',
    holds: sweepNoBuildRun.said
      .includes('--add-tests-build-dir',)
      && (sweepNoBuildRun.calls
        .length
        === 0),
  },);
}

//endregion The claims
