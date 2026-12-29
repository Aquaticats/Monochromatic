// The step 4 arm: the descriptor attach against a real clone, run inside the throwaway guest.
//
// What:  makes the arm's own pool and two unmounted clones, pushes and builds the wrapper's tests, runs the
//        attach arms, then destroys the pool and records and pulls the logs.

import { join, } from 'node:path';

import {
  ACCOUNT,
  CRATE_BUILD_TIMEOUT_MS,
  OPENZFS_PREFIX,
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type { GuestRunner, } from './the-command-a-guest-is-sent.ts';
import { caughtWhile, } from './the-failure-a-step-keeps.ts';
import { host, } from './host-commands.ts';
import {
  oneAfterAnother,
} from './one-after-another.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The step 4 arm



/**
 The step 4 arm's fixture root:
 the pool, the checkout dataset and the two clones the attach arms mount.
 Separate from the step 2 and step 3 roots, so one arm never reads another's leftovers.
 */
export const STEP4_FIXTURE_ROOT = '/home/zfs-step-4-attach-fixture';
/**
 The step 4 pool, a 1 GiB encrypted image like the measurements' fixture.
 */
export const STEP4_POOL = 'zfsstep4';
/**
 The snapshot both clones are made from, taken while the checkout dataset holds only its mountpoint.
 */
export const STEP4_CLONE_SNAPSHOT: string = `${STEP4_POOL}/checkout@attach-arm`;
/**
 The dataset an arm mounts at the slot its walk held.
 */
export const STEP4_CLONE: string = `${STEP4_POOL}/clone-one`;
/**
 The dataset that stays mounted at another slot while item 2's refusals run.
 */
export const STEP4_BESIDE_CLONE: string = `${STEP4_POOL}/clone-beside`;
/**
 Where the wrapper's packages are unpacked inside the guest.
 The paths keep their repository-relative place,
 because the packages depend on each other by `../../` paths.
 The step 3 arm keeps its own copy of this list,
 so either arm's tree can move without the other's.
 */
export const STEP4_WRAPPER_ROOT = '/opt/zfs-step-4-repo';
/**
 The wrapper crate itself, below that root.
 */
export const STEP4_WRAPPER_DIR: string = `${STEP4_WRAPPER_ROOT}/package/git-policy/cli`;
/**
 The wrapper crate's own packages and the ones its manifests name by path.
 */
export const STEP4_WRAPPER_PACKAGES: readonly string[] = [
  'package/git-policy/cli',
  'package/catalog-specifier/core-rust',
  'package/dependent-version-bump-check/core-rust',
  'package/disposable-test-folders/core-rust',
  'package/fix-packages-after-copying-a-folder/core-rust',
  'package/forbidden-strings/cli',
  'package/forbidden-strings/core',
  'package/jsonc-edit/core-rust',
  'package/linter/monochromatic-lint',
  'package/parallel-work-within-a-budget/core-rust',
  'package/starting-and-watching-programs/core-rust',
  // Step 5's handler, which the wrapper crate names by path from this merge on.
  'package/zfs/request-to-openzfs-kernel-device',
];
/**
 The OpenZFS userspace's library and program paths, as shell assignments.
 */
export const STEP4_OPENZFS: string = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=/root/.cargo/bin:${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;

/**
 The environment the attach arms read inside the guest.
 The fixture root is the `checkout` dataset's mountpoint, so every arm's checkout and slot stands on the pool the way
 the measurements' fixture did.
 The guest variable is what lets an arm mount at all: on any other machine each arm prints its `SKIP` line and returns,
 and the suite step refuses to count such a line as a pass.

 @param options - the run's options, whose guest name the environment carries

 @returns shell assignments naming the step 4 fixture paths
 */
function step4Environment(options: Options): string {
  return `MONOCHROMATIC_ZFS_ATTACH_ARM_GUEST=${options.backend
    .hostnameOf(options.name)} ` +
    `MONOCHROMATIC_ZFS_ATTACH_ARM_ROOT=${STEP4_FIXTURE_ROOT}/checkout `
    +
    `MONOCHROMATIC_ZFS_ATTACH_ARM_ACCOUNT=${ACCOUNT} `
    +
    `MONOCHROMATIC_ZFS_ATTACH_ARM_CLONE=${STEP4_CLONE} `
    +
    `MONOCHROMATIC_ZFS_ATTACH_ARM_CLONE_BESIDE=${STEP4_BESIDE_CLONE}`;
}

/**
 Make the step 4 pool:
 a 1 GiB encrypted image,
 the checkout dataset the arms' checkouts stand on,
 an empty snapshot of it,
 and two unmounted clones the arms mount at a slot.
 `acltype=posixacl` is set because the identities the arms record include the access and default ACLs,
 and a dataset that stores no POSIX ACL refuses the change the item 2 arm plants.
 The clones are legacy mountpoints, so ZFS never mounts them by itself, and no `canmount=off` is set, because that
 property is userspace's own refusal and would leave the kernel's mount the arms exercise untested.

 @param options - the run's options

 @param guest - the guest runner the pool script is sent through

 @example
 ```ts
 step4Pool({ options, guest, });
 ```
 */
export async function step4Pool({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The step 4 pool script.
   */
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    `mkdir --parents ${STEP4_FIXTURE_ROOT}`,
    `chmod 0755 ${STEP4_FIXTURE_ROOT}`,
    `if zpool list -H -o name | grep --quiet "^${STEP4_POOL}$"; then zpool destroy -f ${STEP4_POOL}; fi`,
    `rm --recursive --force ${STEP4_FIXTURE_ROOT}/checkout`,
    `rm --force ${STEP4_FIXTURE_ROOT}/pool.img ${STEP4_FIXTURE_ROOT}/raw-key`,
    `truncate --size 1G ${STEP4_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP4_FIXTURE_ROOT}/raw-key`,
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP4_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 -O acltype=posixacl ${STEP4_POOL} ${STEP4_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=${STEP4_FIXTURE_ROOT}/checkout ${STEP4_POOL}/checkout`,
    `zfs snapshot ${STEP4_CLONE_SNAPSHOT}`,
    `zfs clone -o mountpoint=legacy ${STEP4_CLONE_SNAPSHOT} ${STEP4_CLONE}`,
    `zfs clone -o mountpoint=legacy ${STEP4_CLONE_SNAPSHOT} ${STEP4_BESIDE_CLONE}`,
    // The account makes its own checkout below the dataset's root, so the walk's device compare sees one file
    //  system, and root's store and lock stand outside it.
    `chown ${ACCOUNT}:${ACCOUNT} ${STEP4_FIXTURE_ROOT}/checkout`,
    `zfs list -o name,mountpoint,mounted,canmount -r ${STEP4_POOL}`,
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step4-pool.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 Push the wrapper's packages, build the crate's tests inside the guest, and run step 4's attach arms.
 One test thread: two arms mount a dataset, and the mount table is theirs to read while they run.
 */
async function step4Arms({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The repository root the wrapper's packages are packed from.
   */
  const repository = join(
    import.meta.dirname,
    '../../../..'
  );
  /**
   The tarball path the wrapper's packages are packed into.
   */
  const tarball = join(
    options.logDir,
    'step4-wrapper.tar.gz'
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
      repository,
      ...STEP4_WRAPPER_PACKAGES
    ],
    log: 'step4-host-package.log',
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
        .pushDestinationOf('step4-wrapper.tar.gz')
    ],
    log: 'step4-guest-push.log',
  });
  /**
   The script that unpacks the wrapper and builds its tests in the guest.
   */
  const build = [
    'set -eu',
    `if test -f ${options.backend
      .pushedFolder}/step4-wrapper.tar.gz; then cp ${options.backend
        .pushedFolder}/step4-wrapper.tar.gz /root/step4-wrapper.tar.gz; fi`,
    `mkdir --parents ${STEP4_WRAPPER_ROOT}`,
    `tar --extract --gzip --file /root/step4-wrapper.tar.gz --directory ${STEP4_WRAPPER_ROOT}`,
    `cd ${STEP4_WRAPPER_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    // Two compiling jobs: the guest has four cores, and a linking test binary of this crate needs more than a
    //  gigabyte, so an out-of-memory kill here would look like a compile failure.
    'cargo build --release --tests --locked --jobs 2 > /root/step4-wrapper-build.log 2>&1',
    'tail --lines=3 /root/step4-wrapper-build.log',
  ].join('\n');
  await guest({
    options,
    script: build,
    log: 'step4-wrapper-build.log',
    timeout: CRATE_BUILD_TIMEOUT_MS
  });

  // Every arm's name carries the same prefix, and a returning arm prints `SKIP` at column 0, so the absence check is
  //  an explicit `if`: POSIX `set -e` ignores a command whose status is inverted by `!`.
  /**
   The script that runs step 4's attach arms.
   */
  const suite = [
    'set -eu',
    `cd ${STEP4_WRAPPER_DIR}`,
    'export HOME=/root',
    `export ${STEP4_OPENZFS}`,
    `export ${step4Environment(options)}`,
    'if cargo nextest run --release --test-threads 1 --no-fail-fast --status-level all --no-capture ' +
      '--run-ignored all --lib --filterset "test(attach_arm_)" '
      +
      '> /root/step4-suite.log 2>&1; then status=0; else status=$?; fi',
    'tail --lines=60 /root/step4-suite.log',
    'test "$status" = 0',
    'if grep --quiet "^SKIP worktree_clone_mount::attach_arm_tests::" /root/step4-suite.log; then echo "an attach arm returned without running"; exit 1; fi',
    'grep --quiet "^MEASUREMENT attach-arm lands " /root/step4-suite.log',
    'grep --quiet "^MEASUREMENT attach-arm setuid " /root/step4-suite.log',
    'grep --quiet "^MEASUREMENT attach-arm refusals=" /root/step4-suite.log',
    'grep --quiet "^MEASUREMENT attach-arm rename-trial=third " /root/step4-suite.log',
    'grep --quiet "^MEASUREMENT attach-arm decoy " /root/step4-suite.log',
  ].join('\n');
  await guest({
    options,
    script: suite,
    log: 'step4-suite.log',
    timeout: SUITE_TIMEOUT_MS
  });
}

/**
 What step 4's pool and the mounts its arms made left behind, then the pool is destroyed.
 */
async function step4Teardown({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that takes down the arms' mounts, destroys the pool and records what remains.
   */
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    // An arm that was killed cannot have run its own guard, so every mount below the fixture root is taken down by
    //  path here; a mount the arms already took down is not there, and that is not a failure.
    `grep --fixed-strings " ${STEP4_FIXTURE_ROOT}/" /proc/self/mountinfo | cut --delimiter=' ' --fields=5 | sed 's/\\\\040/ /g' | while read -r mount_point; do umount "$mount_point" 2>/dev/null || true; done`,
    `zpool destroy -f ${STEP4_POOL} 2>/dev/null || true`,
    `rm --recursive --force ${STEP4_FIXTURE_ROOT}`,
    '{ echo "pools after the step 4 arms:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 4 arms:"',
    'zfs list -H -o name -r || true',
    'echo "mounts left below the step 4 fixture root:"',
    `grep --fixed-strings " ${STEP4_FIXTURE_ROOT}/" /proc/self/mountinfo || true`,
    '} | tee /root/step4-teardown.log',
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step4-teardown.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 Record the step 4 arm's versions and pull its logs.
 */
async function step4Record({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that prints the step 4 versions.
   */
  const versions = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    'git --version',
    'mount --version | head --lines=1',
    'setfacl --version',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/step4-versions.log',
  ].join('\n');
  await guest({
    options,
    script: versions,
    log: 'step4-versions.log',
    timeout: RECORD_TIMEOUT_MS
  });
  /**
   The script that copies the guest's step 4 logs into the pushed folder.
   */
  const share = [
    'set -eu',
    `test -d ${options.backend
      .pushedFolder}`,
    `for name in step4-suite step4-teardown step4-versions step4-wrapper-build; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend
      .pushedFolder}/; fi; done`,
  ].join('\n');
  await guest({
    options,
    script: share,
    log: 'step4-guest-share-logs.log',
    timeout: RECORD_TIMEOUT_MS
  });
  await oneAfterAnother({
    items: [
      'step4-suite',
      'step4-teardown',
      'step4-versions',
      'step4-wrapper-build',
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
        log: `step4-host-pull-${name}.log`,
      });
    },
  },);
}

/**
 Run the whole step 4 arm in the prepared guest and always leave the pool and the fixture root destroyed,
 with the teardown evidence and the logs pulled out even when an arm failed.

 @param options - the run's options

 @param guest - the guest runner the arm's scripts are sent through

 @example
 ```ts
 step4({ options, guest, });
 ```
 */
export async function step4({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The first failure the arm threw, or null when every arm ran.
   */
  const failure: unknown = await caughtWhile(async function runTheStep4Arms(): Promise<void> {
    await step4Pool({
      options,
      guest
    });
    await step4Arms({
      options,
      guest
    });
  },);
  // The pool is the arm's own and is destroyed whatever happened, so a failed run leaves the guest as it found it; a
  //  failed teardown is reported beside the arm's failure rather than in place of it.
  try {
    await step4Teardown({
      options,
      guest
    });
  } catch (thrown) {
    console.error(`zfs step 4 arm: destroying the pool also failed: ${String(thrown,)}`);
  }
  try {
    await step4Record({
      options,
      guest
    });
  } catch (thrown) {
    console.error(`zfs step 4 arm: recording also failed: ${String(thrown,)}`);
  }
  if (failure !== null)
    throw (Error.isError(failure,)) ? failure : new Error('the step 4 arm failed with a value that is no error',);
}


//endregion The step 4 arm
