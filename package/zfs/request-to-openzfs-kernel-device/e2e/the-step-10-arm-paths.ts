// The paths, environments and split-arm words the step 10 add arms share.
//
// What:  the step 10 pool and its datasets, the wrapper's root and crate inside the guest, the environment each add
//        step reads and the one test runner the prebuilt archive and the in-guest build each start.

import {
  join,
} from 'node:path';

import {
  addPool,
  sweepPool,
} from './fixture.remove-the-guests-own-pool.ts';
import { addNextest, } from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  ZFS_ADD_TESTS_GUEST_FOLDER,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
  zfsAddTestsNextestRunCommand,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  OPENZFS_PREFIX,
  STEP10_OPENZFS_PREBUILT,
} from './the-guest-and-openzfs-paths.ts';
import {
  step19GuestEnvironmentWords,
} from './the-step-19-joined-module-paths.ts';
import {
  JOINED_MODULE_VARIABLE_NAMES,
} from './the-variables-each-joined-module-reads.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The step 10 arm's own paths

/**
 The step 10 arm's fixture root, above the checkout dataset's mountpoint.
 */
export const STEP10_FIXTURE_ROOT: string = addPool.root;
/**
 The step 10 pool, a 1 GiB image with the design's two sibling datasets.
 */
export const STEP10_POOL: string = addPool.pool;
/**
 The dataset the add route needs at the checkout's path.
 */
export const STEP10_CHECKOUT: string = `${STEP10_POOL}/ROOT/home/monochromatic-git-checkout`;
/**
 The sibling container the route makes its clones in.
 */
export const STEP10_CONTAINER: string = `${STEP10_POOL}/ROOT/home/monochromatic-git-worktree-clone-datasets`;
/**
 The checkout's path, which the design's leaf name gives the dataset.
 */
export const STEP10_CHECKOUT_PATH: string = `${STEP10_FIXTURE_ROOT}/monochromatic-git-checkout`;
/**
 Where the wrapper's packages are unpacked inside the guest.
 */
export const STEP10_WRAPPER_ROOT: string = '/opt/zfs-step-10-repo';
/**
 The wrapper crate itself, below that root.
 */
export const STEP10_WRAPPER_DIR: string = `${STEP10_WRAPPER_ROOT}/package/git-policy/cli`;
/**
 The OpenZFS userspace's library and program paths, as shell assignments, with the guest's own Rust tools.
 */
export const STEP10_OPENZFS: string = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=/root/.cargo/bin:${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/**
 The distribution OpenZFS userspace's paths on a GitHub runner used as the guest.
 */
export const STEP10_THIS_MACHINE: string = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;

/**
 The wrapper crate's folder relative to the repository root, whose add tests `zfs-add-build` archives.
 */
export const ADD_TESTS_CRATE_FOLDER: string = 'package/git-policy/cli';
/**
 The account the origin snapshot arm's checkout and private mount belong to.
 The arm makes the account, its home folder and the other account itself.
 */
export const STEP10_ORIGIN_SNAPSHOT_ACCOUNT: string = 'frozenlooker';
/**
 The long large files the suite asks the large-files arm to make.
 Measured in commit 61e4ed219cc with 3000 long files of 64 KiB and 30 short ones of 200 bytes.
 */
export const STEP10_LARGE_FILES_COUNT: number = 3_000;

/**
 The unencrypted pool the other guest modules run their own layouts in.
 */
export const OTHER_GUEST_POOL: string = sweepPool.pool;

/**
 The folder under which the other guest modules mount their own checkouts.
 */
export const OTHER_GUEST_ROOT: string = '/home/zfs-other-guest-modules';

/**
 The checkout the sweep, unmount, shutdown, lock, slot and refusal modules walk.
 */
export const OTHER_GUEST_SWEEP_CHECKOUT: string = `${OTHER_GUEST_ROOT}/sweep-checkout`;

/**
 The checkout the holder-scan module walks.
 */
export const OTHER_GUEST_SCAN_CHECKOUT: string = `${OTHER_GUEST_ROOT}/scan-checkout`;

/**
 The checkout the management-grammar module walks.
 */
export const OTHER_GUEST_GRAMMAR_CHECKOUT: string = `${OTHER_GUEST_ROOT}/grammar-checkout`;

/**
 The pool the doctor module makes and reads.
 */
export const OTHER_GUEST_DOCTOR_POOL: string = 'zfsdoctorfixture';

/**
 The wrapper's own source tree this checkout holds, which the step 22 measurement copies into its checkout.
 */
export const STEP22_WORKLOAD: string = join(
  import.meta.dirname,
  '../../../../package/git-policy/cli/src',
);

/**
 The lineage arm's fixture root.
 */
const REMOVAL_LINEAGE_ROOT: string = '/var/lib/zfs-step-14-fixture';
/**
 The resume arm's fixture root.
 */
const REMOVAL_RESUME_ROOT: string = '/var/lib/zfs-step-14-resume-fixture';
/**
 The destruction arm's fixture root.
 */
const REMOVAL_DESTRUCTION_ROOT: string = '/var/lib/zfs-step-15-destruction-fixture';
/**
 The completion arm's fixture root.
 */
const REMOVAL_COMPLETION_ROOT: string = '/var/lib/zfs-step-16-completion-fixture';
/**
 The cancel arm's fixture root.
 */
const REMOVAL_CANCEL_ROOT: string = '/var/lib/zfs-step-17-cancel-fixture';
/**
 The finish-pass arm's fixture root.
 */
const REMOVAL_FINISH_ROOT: string = '/var/lib/zfs-step-16-finish-fixture';
/**
 The propagation arm's checkout path.
 */
const PROPAGATION_CHECKOUT: string = '/var/lib/zfs-step-18-propagation-fixture/checkout';
/**
 The deferred-origin arm's fixture root.
 */
const DEFERRED_ORIGIN_ROOT: string = '/var/lib/zfs-step-18-deferred-origin-fixture';
/**
 The forced-act arm's fixture root.
 */
const FORCED_ACT_MAIN_ROOT: string = '/var/lib/zfs-step-18-forced-act-main-fixture';
/**
 The forced-act release phase's fixture root.
 */
const FORCED_ACT_RELEASE_ROOT: string = '/var/lib/zfs-step-18-forced-act-release-fixture';
/**
 The snapshot batch one-request arm's fixture root.
 */
const SNAPSHOT_BATCH_ONE_REQUEST_ROOT: string = '/var/lib/zfs-step-16-one-request-fixture';
/**
 The snapshot batch hold arm's fixture root.
 */
const SNAPSHOT_BATCH_A_HOLD_ROOT: string = '/var/lib/zfs-step-16-a-hold-fixture';
/**
 The snapshot batch budget arm's fixture root.
 */
const SNAPSHOT_BATCH_A_BUDGET_ROOT: string = '/var/lib/zfs-step-16-a-budget-fixture';

//endregion The step 10 arm's own paths

//region The step 10 arm's environment

/**
 The OpenZFS userspace environment one add step uses: the prebuilt route keeps the guest's compiler path off PATH.

 @param options - guest and the optional prebuilt build folder

 @returns the shell assignment prefix for the OpenZFS programs

 @example
 ```ts
 step10OpenZfsOf(options);
 ```
 */
export function step10OpenZfsOf(options: Options,): string {
  if (options.backend
    .local
    === true)
    return STEP10_THIS_MACHINE;
  return (options.addTestsBuildDir === undefined) ? STEP10_OPENZFS : STEP10_OPENZFS_PREBUILT;
}

/**
 Where the add arms enter, which environment they read, and which nextest command runs them.
 */
export type Step10TestRun = {
  readonly directory: string;
  readonly environment: string;
  readonly runner: string;
};

/**
 The directory, environment and nextest command one add arm runs with: the prebuilt archive when the run named a build,
 and the older in-guest build otherwise.

 @param options - guest, backend and the optional prebuilt build folder

 @returns the shell words the arm steps share

 @example
 ```ts
 step10TestRunOf(options);
 ```
 */
export function step10TestRunOf(options: Options,): Step10TestRun {
  if (options.backend
    .local
    === true) {
    return {
      directory: `${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,
      environment: `${STEP10_THIS_MACHINE} MONOCHROMATIC_ZFS_FIXTURE_MODULE_RELEASE=$(cat /sys/module/zfs/version)`,
      runner: zfsAddTestsNextestRunCommand(),
    };
  }
  if (options.addTestsBuildDir !== undefined) {
    return {
      directory: `${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,
      environment: STEP10_OPENZFS_PREBUILT,
      runner: zfsAddTestsNextestRunCommand(),
    };
  }
  return {
    directory: STEP10_WRAPPER_DIR,
    environment: STEP10_OPENZFS,
    runner: addNextest,
  };
}

/**
 The environment words the joined guest modules read: their guest names and fixture pools and checkouts.

 @param hostname - the guest's host name

 @param sbin - the OpenZFS userspace's sbin folder

 @returns shell assignments naming each joined guest module's guest and fixture

 @example
 ```ts
 otherGuestEnvironmentWords({ hostname: 'a-guest', sbin: '/opt/openzfs-2.4.4/sbin' });
 ```
 */
export function otherGuestEnvironmentWords({
  hostname,
  sbin,
}: {
  readonly hostname: string;
  readonly sbin: string;
},): readonly string[] {
  return [
    `CLI_GIT_ZFS_ADOPTION_GUEST=${hostname}`,
    `CLI_GIT_ZFS_CLONE_FACTS_GUEST=${hostname}`,
    `CLI_GIT_ZFS_CLONE_FACTS_POOL=zfsclonefacts`,
    `CLI_GIT_ZFS_CLONE_FACTS_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_CLONE_FACTS_ROOT=/var/lib/zfs-clone-facts-fixture`,
    `CLI_GIT_ZFS_DOCTOR_GUEST=${hostname}`,
    `CLI_GIT_ZFS_DOCTOR_POOL=${OTHER_GUEST_DOCTOR_POOL}`,
    `CLI_GIT_ZFS_DOCTOR_REMOVAL_GUEST=${hostname}`,
    `CLI_GIT_ZFS_DOCTOR_REMOVAL_POOL=zfsdoctorremoval`,
    `CLI_GIT_ZFS_DOCTOR_REMOVAL_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_DOCTOR_REMOVAL_ROOT=/var/lib/zfs-doctor-removal-fixture`,
    `CLI_GIT_ZFS_ENCLOSED_UNIT_GUEST=${hostname}`,
    `CLI_GIT_ZFS_GRAMMAR_GUEST=${hostname}`,
    `CLI_GIT_ZFS_GRAMMAR_POOL=${OTHER_GUEST_POOL}`,
    `CLI_GIT_ZFS_GRAMMAR_SBIN=${sbin}`,
    `CLI_GIT_ZFS_GRAMMAR_CHECKOUT=${OTHER_GUEST_GRAMMAR_CHECKOUT}`,
    `CLI_GIT_ZFS_LOCK_GUEST=${hostname}`,
    `CLI_GIT_ZFS_LOST_EVENTS_GUEST=${hostname}`,
    `CLI_GIT_ZFS_SANOID_GUEST=${hostname}`,
    `MONOCHROMATIC_ZFS_STEP7_GUEST=${hostname}`,
    `MONOCHROMATIC_ZFS_FIXTURE_SBIN=${sbin}`,
    `MONOCHROMATIC_ZFS_STEP7_POOL=zfsstep7`,
    `MONOCHROMATIC_ZFS_STEP7_PARENT=zfsstep7/clones`,
    `MONOCHROMATIC_ZFS_STEP7_CLONE=zfsstep7/clones/one`,
    `MONOCHROMATIC_ZFS_STEP7_ACCOUNT=ubuntu`,
    `MONOCHROMATIC_ZFS_STEP7_ZEDLET_LOG=/root/step7-zedlet.log`,
    `CLI_GIT_ZFS_REMOVAL_FORCE_GUEST=${hostname}`,
    `CLI_GIT_ZFS_REMOVAL_LINEAGE_GUEST=${hostname}`,
    `CLI_GIT_ZFS_REMOVAL_LINEAGE_POOL=zfsstep14`,
    `CLI_GIT_ZFS_REMOVAL_LINEAGE_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_REMOVAL_LINEAGE_ROOT=${REMOVAL_LINEAGE_ROOT}`,
    `CLI_GIT_ZFS_REMOVAL_RESUME_GUEST=${hostname}`,
    `CLI_GIT_ZFS_REMOVAL_RESUME_POOL=zfsstep14resume`,
    `CLI_GIT_ZFS_REMOVAL_RESUME_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_REMOVAL_RESUME_ROOT=${REMOVAL_RESUME_ROOT}`,
    `CLI_GIT_ZFS_REMOVAL_DESTRUCTION_GUEST=${hostname}`,
    `CLI_GIT_ZFS_REMOVAL_DESTRUCTION_POOL=zfsstep15destruction`,
    `CLI_GIT_ZFS_REMOVAL_DESTRUCTION_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_REMOVAL_DESTRUCTION_ROOT=${REMOVAL_DESTRUCTION_ROOT}`,
    `CLI_GIT_ZFS_REMOVAL_COMPLETION_GUEST=${hostname}`,
    `CLI_GIT_ZFS_REMOVAL_COMPLETION_POOL=zfsstep16completion`,
    `CLI_GIT_ZFS_REMOVAL_COMPLETION_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_REMOVAL_COMPLETION_ROOT=${REMOVAL_COMPLETION_ROOT}`,
    `CLI_GIT_ZFS_CANCEL_GUEST=${hostname}`,
    `CLI_GIT_ZFS_CANCEL_POOL=zfsstep17cancel`,
    `CLI_GIT_ZFS_CANCEL_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_CANCEL_ROOT=${REMOVAL_CANCEL_ROOT}`,
    `CLI_GIT_ZFS_REMOVAL_FINISH_GUEST=${hostname}`,
    `CLI_GIT_ZFS_REMOVAL_FINISH_POOL=zfsstep16finish`,
    `CLI_GIT_ZFS_REMOVAL_FINISH_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_REMOVAL_FINISH_ROOT=${REMOVAL_FINISH_ROOT}`,
    `CLI_GIT_ZFS_PROPAGATION_GUEST=${hostname}`,
    `CLI_GIT_ZFS_PROPAGATION_POOL=zfsstep18propagation`,
    `CLI_GIT_ZFS_PROPAGATION_CHECKOUT=${PROPAGATION_CHECKOUT}`,
    `CLI_GIT_ZFS_PROPAGATION_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_DEFERRED_ORIGIN_GUEST=${hostname}`,
    `CLI_GIT_ZFS_DEFERRED_ORIGIN_POOL=zfsstep18deferredorigin`,
    `CLI_GIT_ZFS_DEFERRED_ORIGIN_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_DEFERRED_ORIGIN_ROOT=${DEFERRED_ORIGIN_ROOT}`,
    `CLI_GIT_ZFS_FORCED_ACT_GUEST=${hostname}`,
    `CLI_GIT_ZFS_FORCED_ACT_POOL=zfsstep18forcedactmain`,
    `CLI_GIT_ZFS_FORCED_ACT_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_FORCED_ACT_ROOT=${FORCED_ACT_MAIN_ROOT}`,
    // A test build sends its journal entries nowhere unless this names a socket, and the arm reads the entry back.
    `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=/run/systemd/journal/socket`,
    `CLI_GIT_ZFS_FORCED_ACT_RELEASE_GUEST=${hostname}`,
    `CLI_GIT_ZFS_FORCED_ACT_RELEASE_POOL=zfsstep18forcedactrelease`,
    `CLI_GIT_ZFS_FORCED_ACT_RELEASE_PREFIX=${OPENZFS_PREFIX}`,
    `CLI_GIT_ZFS_FORCED_ACT_RELEASE_ROOT=${FORCED_ACT_RELEASE_ROOT}`,
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_GUEST=${hostname}`,
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_SBIN=${OPENZFS_PREFIX}/sbin`,
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_ONE_REQUEST_POOL=zfsstep16onerequest`,
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_ONE_REQUEST_ROOT=${SNAPSHOT_BATCH_ONE_REQUEST_ROOT}`,
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_HOLD_POOL=zfsstep16ahold`,
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_HOLD_ROOT=${SNAPSHOT_BATCH_A_HOLD_ROOT}`,
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_BUDGET_POOL=zfsstep16abudget`,
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_BUDGET_ROOT=${SNAPSHOT_BATCH_A_BUDGET_ROOT}`,
    `CLI_GIT_ZFS_REMOVAL_REFUSAL_GUEST=${hostname}`,
    `CLI_GIT_ZFS_REMOVAL_SLOT_UNMOUNT_GUEST=${hostname}`,
    `CLI_GIT_ZFS_SCAN_GUEST=${hostname}`,
    `CLI_GIT_ZFS_SCAN_POOL=${OTHER_GUEST_POOL}`,
    `CLI_GIT_ZFS_SCAN_SBIN=${sbin}`,
    `CLI_GIT_ZFS_SCAN_CHECKOUT=${OTHER_GUEST_SCAN_CHECKOUT}`,
    `CLI_GIT_ZFS_SHUTDOWN_UNMOUNT_GUEST=${hostname}`,
    `CLI_GIT_ZFS_SLOT_STATE_GUEST=${hostname}`,
    `CLI_GIT_ZFS_SWEEP_GUEST=${hostname}`,
    `CLI_GIT_ZFS_STEP21_GUEST=${hostname}`,
    `CLI_GIT_ZFS_STEP21_POOL=zfsstep21`,
    `CLI_GIT_ZFS_STEP21_SBIN=${sbin}`,
    `CLI_GIT_ZFS_STEP21_ROOT=/root/step21-checkout`,
    `CLI_GIT_ZFS_STEP22_GUEST=${hostname}`,
    `CLI_GIT_ZFS_STEP22_POOL=zfsstep22`,
    `CLI_GIT_ZFS_STEP22_SBIN=${sbin}`,
    `CLI_GIT_ZFS_STEP22_ROOT=/root/step22-checkout`,
    `CLI_GIT_ZFS_STEP22_WORKLOAD=${STEP22_WORKLOAD}`,
    `CLI_GIT_ZFS_SWEEP_POOL=${OTHER_GUEST_POOL}`,
    `CLI_GIT_ZFS_SWEEP_SBIN=${sbin}`,
    ...step19GuestEnvironmentWords(hostname,),
    `CLI_GIT_ZFS_SWEEP_CHECKOUT=${OTHER_GUEST_SWEEP_CHECKOUT}`,
    `CLI_GIT_ZFS_UNMOUNT_GUEST=${hostname}`,
  ];
}

/**
 The environment one joined module reads inside its fresh share.

 @param module - selected joined module name

 @param hostname - guest hostname

 @param sbin - OpenZFS userspace sbin folder

 @returns only this module's shell assignments

 @example
 ```ts
 joinedModuleEnvironmentWords({ module: 'zfs_adoption_guest', hostname: 'a', sbin: '/opt/openzfs-2.4.4/sbin' });
 ```
 */
export function joinedModuleEnvironmentWords({
  module,
  hostname,
  sbin,
}: {
  readonly module: string;
  readonly hostname: string;
  readonly sbin: string;
},): readonly string[] {
  /**
   The variable names this module reads.
   */
  const wanted: readonly string[] = JOINED_MODULE_VARIABLE_NAMES[module] ?? [];
  return otherGuestEnvironmentWords({
    hostname,
    sbin,
  },)
    .filter(function wantedWord(word: string,): boolean {
      return wanted.includes(word.split('=',)[0] ?? '',);
    },);
}

/**
 The joined modules that read a pool and checkout fixtures their driver prepared.
 */
export const JOINED_MODULES_NEEDING_FIXTURE_POOL: readonly string[] = [
  'zfs_holder_scan_guest',
  'zfs_grammar_commands_guest',
  'zfs_managed_lock_guest',
  'zfs_refused_removal_guest',
  'zfs_removal_refusal_guest',
  'zfs_shutdown_unmount_guest',
  'zfs_slot_state_guest',
  'zfs_sweep_guest',
  'zfs_unmount_guest',
];

/**
 The environment the add arms read inside the guest.

 @param options - the run's options, whose guest name and backend the environment carries

 @returns shell assignments naming the guest, the checkout, the pool and the OpenZFS tools

 @example
 ```ts
 step10Environment(options);
 ```
 */
export function step10Environment(options: Options,): string {
  /**
   The sbin folder of the OpenZFS userspace that is actually loaded, so pool commands use its `zpool`.
   */
  const openZfsSbin = `${OPENZFS_PREFIX}/sbin`;
  /**
   The guest's host name the marker variable names.
   */
  const hostname = options.backend
    .hostnameOf(options.name,);
  return [
    `CLI_GIT_ZFS_ADD_GUEST=${hostname}`,
    `CLI_GIT_ZFS_ADD_ROOT=${STEP10_CHECKOUT_PATH}`,
    `CLI_GIT_ZFS_ADD_POOL=${STEP10_POOL}`,
    `CLI_GIT_ZFS_ADD_SBIN=${openZfsSbin}`,
    `CLI_GIT_ZFS_ADD_LARGE_FILES=${String(STEP10_LARGE_FILES_COUNT,)}`,
    `CLI_GIT_ZFS_ORIGIN_SNAPSHOT_PARENT=/home/${STEP10_ORIGIN_SNAPSHOT_ACCOUNT}`,
  ].join(' ',);
}

//endregion The step 10 arm's environment

//region The words the split arms share

/**
 The variable naming which half of a split arm a run is.
 T27 (the record read after a reboot and after an export and import) and T28 (a flushed write read back after the guest
 loses power) each span the reboot or the cut, so each is two halves in two driver steps with the cut between them.
 */
export const STEP10_PHASE_VARIABLE: string = 'CLI_GIT_ZFS_ADD_PHASE';
/**
 The half that writes the record the next half reads.
 */
export const STEP10_BEFORE: string = 'before';
/**
 The half that reads that record back on the other side of the boot or the cut.
 */
export const STEP10_AFTER: string = 'after';
/**
 T27's test name, which its three runs (before, after, and the red control) each run alone.
 */
export const STEP10_BOOT_TEST: string = 'the_boot_arm_reads_a_record_written_before_the_guest_rebooted';
/**
 T28's test name, which its two runs each run alone.
 */
export const STEP10_POWER_TEST: string = 'a_flushed_write_is_read_back_after_the_guest_loses_power';
/**
 The log-only draft power arm's test name.
 */
export const STEP10_LOG_DRAFT_TEST: string = 'a_flushed_draft_in_an_unmounted_clone_survives_the_power_cut';
/**
 The slot the red control replaces the folder of, whose record was written before the reboot.
 */
export const STEP10_BOOT_PLANT_SLOT: string = 'boot-plant';
/**
 The folder the split arms keep their evidence in: the guest's own root disk, which a reboot and a cut both keep.
 */
export const STEP10_KEPT: string = '/root/zfs-add-kept';
/**
 The variable that makes T28's before half cut the guest's power the instant its own work is done.
 */
export const STEP10_CUT_VARIABLE: string = 'CLI_GIT_ZFS_ADD_CUT_POWER';
/**
 The plant's own words, which the red run must carry, so a run that failed for another reason never passes it.
 */
export const STEP10_PLANT_REFUSAL: string = 'no longer names the slot folder';

//endregion The words the split arms share
