// The step 3 arm: the wrapper's ZFS clone controls, run inside the throwaway guest.
//
// What:  makes the arm's own pool, pushes and builds the wrapper's tests, runs the ZFS controls and the
//        measurement, runs the late-mount gate, then destroys the pool and records and pulls the logs.

import {
  ACCOUNT,
  CRATE_BUILD_TIMEOUT_MS,
  OPENZFS_PREFIX,
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type { GuestRunner, } from './the-command-a-guest-is-sent.ts';
import { join, } from 'node:path';

import { host, } from './host-commands.ts';
import {
  oneAfterAnother,
} from './one-after-another.ts';
import { caughtWhile, } from './the-failure-a-step-keeps.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import { step3GateSeven, } from './the-late-mount-gate-a-confined-consumer-runs.ts';
import {
  STEP3_CLONE_SNAPSHOT,
  STEP3_FIXTURE_ROOT,
  STEP3_OPENZFS,
  STEP3_POOL,
  STEP3_WRAPPER_DIR,
  STEP3_WRAPPER_PACKAGES,
  STEP3_WRAPPER_ROOT,
} from './the-step-3-arms-paths.ts';

//region The step 3 arm's own steps


/**
 The environment the wrapper's ZFS controls read inside the guest.
 The guest variable is what lets an arm change a dataset at all: on any other machine the helper refuses,
 because everything ZFS-changing runs in this throwaway guest and never on the host.

 @param options - the run's options, whose guest name the environment carries

 @returns shell assignments naming the step 3 fixture paths
 */
function step3Environment(options: Options): string {
  return `CLI_GIT_TEST_ROOT=${STEP3_FIXTURE_ROOT}/checkout ` +
    `CLI_GIT_ZFS_FIXTURE_GUEST=${options.backend
      .hostnameOf(options.name)} `
    +
    `CLI_GIT_ZFS_TOOL_DIRECTORY=${OPENZFS_PREFIX}/sbin `
    +
    `CLI_GIT_ZFS_SECOND_DATASET=${STEP3_FIXTURE_ROOT}/second `
    +
    `CLI_GIT_ZFS_DIFFERENT_KEY_DATASET=${STEP3_FIXTURE_ROOT}/diffkey `
    +
    `CLI_GIT_ZFS_CLONE_SNAPSHOT=${STEP3_CLONE_SNAPSHOT} `
    +
    `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1`;
}


/**
 Make the step 3 pool:
 a 1 GiB encrypted image,
 the checkout dataset the fixture root stands on,
 a second dataset under the same key,
 a dataset that is an encryption root of its own,
 and an empty snapshot of the checkout dataset for the controls that need a mounted clone.

 @param options - the run's options

 @param guest - the guest runner the pool script is sent through

 @example
 ```ts
 step3Pool({ options, guest, });
 ```
 */
export async function step3Pool({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The step 3 pool script.
   */
  const script = [
    'set -eu',
    `export ${STEP3_OPENZFS}`,
    `mkdir --parents ${STEP3_FIXTURE_ROOT}`,
    `if zpool list -H -o name | grep --quiet "^${STEP3_POOL}$"; then zpool destroy -f ${STEP3_POOL}; fi`,
    `rm --recursive --force ${STEP3_FIXTURE_ROOT}/checkout ${STEP3_FIXTURE_ROOT}/second ${STEP3_FIXTURE_ROOT}/diffkey ${STEP3_FIXTURE_ROOT}/late`,
    `rm --force ${STEP3_FIXTURE_ROOT}/pool.img ${STEP3_FIXTURE_ROOT}/raw-key ${STEP3_FIXTURE_ROOT}/other-key`,
    `truncate --size 1G ${STEP3_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP3_FIXTURE_ROOT}/raw-key`,
    `head --bytes 32 /dev/urandom > ${STEP3_FIXTURE_ROOT}/other-key`,
    // The recordsize, the compression and the encryption are the measurements' fixture's, so the counters this run
    //  reads are of the pool the plan measured on.
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP3_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 ${STEP3_POOL} ${STEP3_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=${STEP3_FIXTURE_ROOT}/checkout ${STEP3_POOL}/checkout`,
    `zfs create -o mountpoint=${STEP3_FIXTURE_ROOT}/second ${STEP3_POOL}/second`,
    `zfs create -o mountpoint=${STEP3_FIXTURE_ROOT}/diffkey -o encryption=aes-256-gcm -o keyformat=raw -o keylocation=file://${STEP3_FIXTURE_ROOT}/other-key ${STEP3_POOL}/diffkey`,
    // The snapshot is taken while the checkout dataset holds nothing but its mountpoint, so a clone of it mounts empty
    //  and an add can fill it.
    `zfs snapshot ${STEP3_CLONE_SNAPSHOT}`,
    'echo "step 3: block cloning switch $(cat /sys/module/zfs/parameters/zfs_bclone_enabled)"',
    `zfs list -o name,mountpoint,encryptionroot,mounted -r ${STEP3_POOL}`,
    `zpool get -H -o property,value bcloneused,bclonesaved,bcloneratio ${STEP3_POOL}`,
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step3-pool.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 Push the wrapper crate, build its tests inside the guest, and run the ZFS controls and the measurement.
 */
async function step3Arms({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The tarball path the wrapper's packages are packed into.
   */
  const tarball = join(
    options.logDir,
    'wrapper.tar.gz'
  );
  await host({
    options,
    command: 'tar',
    args: [
      '--create',
      '--gzip',
      '--file',
      tarball,
      '--exclude=target',
      '--exclude=node_modules',
      '--directory',
      options.wrapperCrate,
      ...STEP3_WRAPPER_PACKAGES
    ],
    log: 'step3-host-package.log',
  });
  await host({
    options,
    command: 'mvm',
    args: [
      ...options.backend
        .mvmArgumentWords,
      'push',
      options.name,
      tarball,
      options.backend
        .pushDestinationOf('wrapper.tar.gz')
    ],
    log: 'step3-guest-push.log',
  });
  /**
   The script that unpacks the wrapper and builds its tests in the guest.
   */
  const build = [
    'set -eu',
    `if test -f ${options.backend
      .pushedFolder}/wrapper.tar.gz; then cp ${options.backend
        .pushedFolder}/wrapper.tar.gz /root/wrapper.tar.gz; fi`,
    // The tree is unpacked over the one the last run left, so the build directory it already holds is reused and a
    //  changed file is the only thing rebuilt; a file this revision dropped stays behind, and nothing reads it.
    `mkdir --parents ${STEP3_WRAPPER_ROOT}`,
    `tar --extract --gzip --file /root/wrapper.tar.gz --directory ${STEP3_WRAPPER_ROOT}`,
    `cd ${STEP3_WRAPPER_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    // The guest has a network, and the crate's own lockfile is what it builds, so the build is the one a person gets
    //  from this commit rather than a set of versions this recipe would pin.
    // One compiling job and a swap file keep the test build inside the guest: the crate's test build reaches about
    //  6.7 to 6.9 GiB in one rustc, and two jobs filled an 8 GiB guest to 7.45 GiB before a kill.
    'if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi',
    'if cargo build --release --tests --locked --jobs 1 > /root/step3-wrapper-build.log 2>&1; then status=0; else status=$?; fi',
    'tail --lines=40 /root/step3-wrapper-build.log',
    'test "$status" = 0',
  ].join('\n');
  await guest({
    options,
    script: build,
    log: 'step3-wrapper-build.log',
    timeout: CRATE_BUILD_TIMEOUT_MS
  });

  // The arms run one at a time: the pool's block-clone counters count the whole pool, and the arm that proves the end of
  //  the clone rung turns the kernel's one block-cloning switch off for its own length.
  /**
   The script that runs the wrapper's ZFS controls and measurement.
   */
  const suite = [
    'set -eu',
    `cd ${STEP3_WRAPPER_DIR}`,
    `export ${STEP3_OPENZFS}`,
    // The binary controls put their sockets in a folder under this account's home, which an `mvm exec` without a login
    //  shell does not set.
    'export HOME=/root',
    `export ${step3Environment(options)}`,
    'if cargo nextest run --release --test-threads 1 --no-fail-fast --status-level all --no-capture ' +
      '--test native_binary --filterset "test(worktree_clone_zfs)" '
      +
      '> /root/step3-suite.log 2>&1; then status=0; else status=$?; fi',
    'if cargo nextest run --release --test-threads 1 --no-fail-fast --status-level all --no-capture ' +
      '--lib --filterset "test(zfs_a_real_mount_answers_with_its_kind)" '
      +
      '>> /root/step3-suite.log 2>&1; then real_status=0; else real_status=$?; fi',
    'tail --lines=40 /root/step3-suite.log',
    'test "$status" = 0',
    'test "$real_status" = 0',
    'if grep --quiet "ZFS CONTROL NOT RUN" /root/step3-suite.log; then echo "a ZFS control did not run"; exit 1; fi',
    'grep --quiet "zfs_a_real_mount_answers_with_its_kind" /root/step3-suite.log',
    'grep --quiet "^MEASUREMENT zfs clone saved" /root/step3-suite.log',
  ].join('\n');
  await guest({
    options,
    script: suite,
    log: 'step3-suite.log',
    timeout: SUITE_TIMEOUT_MS
  });
}

/**
 Destroy the step 3 pool, then record what the pool and the fixture root hold afterwards.
 */
async function step3Teardown({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that destroys the step 3 pool and records what remains.
   */
  const script = [
    'set -eu',
    `export ${STEP3_OPENZFS}`,
    `zpool destroy -f ${STEP3_POOL} 2>/dev/null || true`,
    '{ echo "pools after the step 3 arm:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 3 arm:"',
    'zfs list -H -o name -r || true',
    `echo "pool images left:"`,
    `find ${STEP3_FIXTURE_ROOT} -name "pool.img" -print`,
    '} | tee /root/step3-teardown.log',
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step3-teardown.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 Record the step 3 arm's versions and pull its logs.
 */
async function step3Record({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that prints the step 3 versions.
   */
  const versions = [
    'set -eu',
    `export ${STEP3_OPENZFS}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    'git --version',
    'echo "block cloning switch: $(cat /sys/module/zfs/parameters/zfs_bclone_enabled)"',
    'echo "apparmor_restrict_unprivileged_userns: $(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/step3-versions.log',
  ].join('\n');
  await guest({
    options,
    script: versions,
    log: 'step3-versions.log',
    timeout: RECORD_TIMEOUT_MS
  });
  // Only the logs the guest wrote to files are pulled: the pool, suite and gate 7 steps already stream their output into
  //  this run's log directory, and the suite's own file holds the whole run rather than the tail the step prints.
  /**
   The script that copies the guest's step 3 logs into the pushed folder.
   */
  const share = [
    'set -eu',
    `test -d ${options.backend
      .pushedFolder}`,
    `for name in step3-suite step3-teardown step3-versions step3-wrapper-build; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend
      .pushedFolder}/; fi; done`,
  ].join('\n');
  await guest({
    options,
    script: share,
    log: 'step3-guest-share-logs.log',
    timeout: RECORD_TIMEOUT_MS
  });
  await oneAfterAnother({
    items: [
      'step3-suite',
      'step3-teardown',
      'step3-versions',
      'step3-wrapper-build',
    ],
    run: function pullOne(name: string,): Promise<void> {
      return host({
        options,
        command: 'mvm',
        args: [
          ...options.backend
            .mvmArgumentWords,
          'pull',
          options.name,
          `${options.backend
            .pushedFolder}/${name}.log`,
          join(
            options.logDir,
            `${name}.log`
          )
        ],
        log: `step3-host-pull-${name}.log`,
      });
    },
  },);
}

/**
 Run the whole step 3 arm in the prepared guest and always leave the pool and the fixture root destroyed,
 with the teardown evidence and the logs pulled out even when an arm failed.

 @param options - the run's options

 @param guest - the guest runner the arm's scripts are sent through

 @example
 ```ts
 step3({ options, guest, });
 ```
 */
export async function step3({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The first failure the arm threw, or null when every arm ran.
   */
  const failure: unknown = await caughtWhile(async function runTheStep3Arms(): Promise<void> {
    await step3Pool({
      options,
      guest
    });
    await step3Arms({
      options,
      guest
    });
    await step3GateSeven({
      options,
      guest
    });
  },);
  // The pool is the arm's own and is destroyed whatever happened, so a failed run leaves the guest as it found it; a
  //  failed teardown is reported beside the arm's failure rather than in place of it.
  try {
    await step3Teardown({
      options,
      guest
    });
  } catch (thrown) {
    console.error(`zfs step 3 arm: destroying the pool also failed: ${String(thrown,)}`);
  }
  try {
    await step3Record({
      options,
      guest
    });
  } catch (thrown) {
    console.error(`zfs step 3 arm: recording also failed: ${String(thrown,)}`);
  }
  if (failure !== null)
    throw (Error.isError(failure,)) ? failure : new Error('the step 3 arm failed with a value that is no error',);
}




//endregion The step 3 arm's own steps
