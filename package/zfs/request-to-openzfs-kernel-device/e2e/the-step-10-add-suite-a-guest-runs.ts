// The step 10 add suite on the guest's encrypted fixture: its pool and its add tests.
//
// What:  makes the encrypted checkout dataset and its clone container, builds or installs the add tests, and runs the
//        add tests as root and as the delegated account.

import {
  removeGuestPool,
  addPool,
  sweepPool,
} from './fixture.remove-the-guests-own-pool.ts';
import {
  ORIGIN_SNAPSHOT_ARM,
  addTestSteps,
  checkOriginSnapshotLog,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import { wrapperTestsBuild, } from './build-the-wrapper-tests-in-the-guest.ts';
import {
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type {
  GuestCaptureRunner,
  GuestRunner,
} from './the-command-a-guest-is-sent.ts';
import { host, } from './host-commands.ts';
import {
  STEP10_CHECKOUT,
  STEP10_CHECKOUT_PATH,
  STEP10_CONTAINER,
  STEP10_FIXTURE_ROOT,
  STEP10_POOL,
  OTHER_GUEST_GRAMMAR_CHECKOUT,
  OTHER_GUEST_ROOT,
  OTHER_GUEST_SCAN_CHECKOUT,
  OTHER_GUEST_SWEEP_CHECKOUT,
  step10Environment,
  step10OpenZfsOf,
  step10TestRunOf,
} from './the-step-10-arm-paths.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import { worktreeAddModuleStep, } from './which-loaded-module-a-worktree-add-checks.ts';
import { installZfsAddTestsBuild, } from './what-the-add-tests-build-installs.ts';
import { detachedGuest, } from './running-a-detached-step-on-the-guest.ts';
import {
  ZED_GUEST_ACCOUNT_HOME_PATTERN,
  ZED_GUEST_CHECKOUT_PATH_PATTERN,
  fillZedLocalRules,
  installZedProfileLines,
  refuseZedDenialsLines,
  zedLocalRulesTemplate,
} from './apparmor-zed-profile.ts';

//region The step 10 pool and add suite

/**
 The guest script that refuses a delegated account step on a guest another add arm already used.

 It checks for worktrees left under the checkout and for the root slot identity store before any install or test, so
 a used guest is named at the first step instead of failing far inside ownership changes.

 @returns the shell script text

 @example
 ```ts
 accountGuestCheckScript();
 ```
 */
export function accountGuestCheckScript(): string {
  return [
    'set -eu',
    `checkout=${STEP10_CHECKOUT_PATH}`,
    'used=0',
    'if test -d "$checkout/.claude/worktrees"; then',
    '  entries="$(ls -A "$checkout/.claude/worktrees" 2>/dev/null || true)"',
    String.raw`  if test -n "$entries"; then echo "zfs add account: this guest was already used by another add arm: the checkout holds these worktrees:" >&2; printf "%s\n" "$entries" >&2; used=1; fi`,
    'fi',
    'store=/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities',
    'if test -s "$store"; then echo "zfs add account: this guest was already used by another add arm: the clone slot store holds root records:" >&2; cat "$store" >&2; used=1; fi',
    'if test "$used" -ne 0; then echo "zfs add account: run this arm on a fresh guest prepared by the recipe, before any other add arm" >&2; exit 1; fi',
  ].join('\n',);
}

/**
 Make the step 10 pool and the design's layout:
 a 1 GiB encrypted image,
 the checkout dataset whose leaf name the route reads,
 and its sibling container, kept unmounted with a legacy mountpoint.
 The checkout's mount is made shared, as the real setup's propagation step leaves it,
 so a mount below it reaches the other mount namespaces and an unmount at the slot reaches
 their copies; the arm mounts the clone below it.

 @param options - the run's options

 @param guest - the guest runner the pool script is sent through

 @throws Error when the pool script fails in the guest

 @example
 ```ts
 await step10Pool({ options, guest, });
 ```
 */
export async function step10Pool({
  options,
  guest,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The pool script the guest runs.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    ...removeGuestPool(addPool,),
    ...worktreeAddModuleStep({ options, },),
    `mkdir --parents ${STEP10_FIXTURE_ROOT}`,
    `chmod 0755 ${STEP10_FIXTURE_ROOT}`,
    `truncate --size 1G ${STEP10_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP10_FIXTURE_ROOT}/raw-key`,
    // The fixture's own two files are flushed: T28's cut loses what a file left unflushed, and the pool's key and image
    // must outlive the cut for the arm to be about the record rather than about the fixture.
    `sync ${STEP10_FIXTURE_ROOT}/pool.img ${STEP10_FIXTURE_ROOT}/raw-key`,
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP10_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 ${STEP10_POOL} ${STEP10_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=none ${STEP10_POOL}/ROOT`,
    `zfs create -o mountpoint=none ${STEP10_POOL}/ROOT/home`,
    `zfs create -o mountpoint=${STEP10_CHECKOUT_PATH} ${STEP10_CHECKOUT}`,
    // The container carries the design's four properties: the add's preflight refuses one whose
    // `setuid` or `devices` is on, and the kernel's reply leaves a property at its default out
    // entirely, so a container that never sets them reads as a refusal rather than as the design's
    // (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`).
    `zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off ${STEP10_CONTAINER}`,
    // The design's scoped delegation, granted to the account the arms run as.
    // The route's preflight refuses an add whose delegation is not this shape, so
    // the fixture that never granted it could not reach a single one of its steps:
    // the arms met the companion first and this read second.
    `zfs allow -l -u 0 snapshot ${STEP10_CHECKOUT}`,
    `zfs allow -d -u 0 clone ${STEP10_CHECKOUT}`,
    `zfs allow -d -u 0 mount ${STEP10_CHECKOUT}`,
    `zfs allow -d -u 0 destroy ${STEP10_CHECKOUT}`,
    `zfs allow -l -u 0 create ${STEP10_CONTAINER}`,
    `zfs allow -l -u 0 mount ${STEP10_CONTAINER}`,
    `zfs allow -d -u 0 mount ${STEP10_CONTAINER}`,
    `zfs allow -d -u 0 userprop ${STEP10_CONTAINER}`,
    `zfs allow -d -u 0 destroy ${STEP10_CONTAINER}`,
    `mount --make-shared ${STEP10_CHECKOUT_PATH}`,
    // The handler's readiness report the route's preflight requires, as the
    // boot unit would publish it; the test itself rewrites it with this boot's
    // identifier and time once it runs, and this line only makes the directory.
    `mkdir --parents /run/git-worktree-clone-mount-readiness`,
    `zfs list -o name,mountpoint,mounted,canmount -r ${  STEP10_POOL}`,
    // The other selected guest modules run their own layouts in an unencrypted pool, so the sweep's own
    // passphrase-encrypted dataset can be a child of it.
    ...removeGuestPool(sweepPool,),
    `mkdir --parents ${sweepPool.root}`,
    `chmod 0755 ${sweepPool.root}`,
    `truncate --size 1G ${sweepPool.root}/pool.img`,
    `zpool create -o cachefile=none -O mountpoint=none ${sweepPool.pool} ${sweepPool.root}/pool.img`,
    `mkdir --parents ${OTHER_GUEST_ROOT} ${OTHER_GUEST_SWEEP_CHECKOUT} ${OTHER_GUEST_SCAN_CHECKOUT} ${OTHER_GUEST_GRAMMAR_CHECKOUT}`,
    `chmod 0755 ${OTHER_GUEST_ROOT}`,
    ...installZedProfileLines(fillZedLocalRules({
      rules: await zedLocalRulesTemplate(),
      checkoutPath: ZED_GUEST_CHECKOUT_PATH_PATTERN,
      accountHome: ZED_GUEST_ACCOUNT_HOME_PATTERN,
    }),),
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step10-pool.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Run a group of adds on the guest's encrypted fixture.

 @param options - guest and log directory chosen by the driver

 @param role - whether to hand ownership to the delegated account

 @throws Error when the suite script fails in the guest

 @example
 ```ts
 await runAddTests({ options, role: 'checkout' });
 ```
 */
async function runAddTests({
  options,
  role,
}: {
  readonly options: Options;
  readonly role: 'checkout' | 'account';
},): Promise<void> {
  /**
   Where this run's add tests enter, which environment they read and which runner starts them.
   */
  const run = step10TestRunOf(options,);
  /**
   The script that runs the add tests for one role.
   */
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    'export HOME=/root',
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    ...addTestSteps({
      role,
      runner: run.runner,
    },),
  ].join('\n',);
  await detachedGuest({
    options,
    script,
    log: role === 'account' ? 'step10-account.log' : 'step10-suite.log',
    timeout: SUITE_TIMEOUT_MS,
  },);
}

/**
 Build the wrapper and run the tests that keep the checkout in root's hands.

 @param options - guest and logs shared by build and run

 @param guest - the guest runner the module and suite scripts are sent through

 @param guestCapture - the guest capture the archive digest is read with

 @throws Error when the build or suite cannot finish

 @example
 ```ts
 await step10Arms({ options, guest, guestCapture, });
 ```
 */
export async function step10Arms({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  if (options.addTestsBuildDir !== undefined) {
    await installZfsAddTestsBuild({
      options,
      guest,
      guestCapture,
    },);
  }
  await guest({
    options,
    script: worktreeAddModuleStep({ options, },)
      .join('\n',),
    log: 'step10-module.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  if (options.addTestsBuildDir === undefined) {
    host(wrapperTestsBuild({
      chosen: options,
      suite: 'add',
    },),);
  }
  await runAddTests({
    options,
    role: 'checkout',
  },);
}

/**
 Run only the origin snapshot mount arm in the guest the step 10 pool is on.
 The arm makes its own accounts, its own checkout folder and its own dataset under the pool,
 and removes its configuration record and checkout folder when it ends,
 so a run can prove this one control without the rest of the add suite.

 @param options - guest and logs shared by the run

 @param guest - the guest runner the arm script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @throws Error when the arm cannot run or printed a SKIP or UNRUN line

 @example
 ```ts
 await step10OriginSnapshot({ options, guest, guestCapture, });
 ```
 */
export async function step10OriginSnapshot({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  if (options.addTestsBuildDir !== undefined) {
    await installZfsAddTestsBuild({
      options,
      guest,
      guestCapture,
    },);
  }
  await guest({
    options,
    script: worktreeAddModuleStep({ options, },)
      .join('\n',),
    log: 'step10-origin-snapshot-module.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  if (options.addTestsBuildDir === undefined) {
    host(wrapperTestsBuild({
      chosen: options,
      suite: 'add',
    },),);
  }
  /**
   Where this run's add tests enter, which environment they read and which runner starts them.
   */
  const run = step10TestRunOf(options,);
  /**
   The script that runs the one origin snapshot arm.
   */
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    'export HOME=/root',
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    'unset CLI_GIT_ZFS_ADD_ACCOUNT_ARM CLI_GIT_ZFS_ADD_PHASE CLI_GIT_ZFS_ADD_PLANT',
    'log=/root/step10-origin-snapshot.log',
    `if ${run.runner} --no-fail-fast --status-level pass --filterset "test(zfs_add_guest::${ORIGIN_SNAPSHOT_ARM})" > "$log" 2>&1; then status=0; else status=$?; fi`,
    'tail --lines=100 "$log"',
    ...refuseZedDenialsLines(),
    'test "$status" = 0',
    ...checkOriginSnapshotLog(),
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'step10-origin-snapshot-suite.log',
    timeout: SUITE_TIMEOUT_MS,
  },);
}

/**
 Run the delegated add separately because this test changes checkout ownership.

 @param options - guest with the wrapper build and prepared fixture

 @param guest - the guest runner the install and suite scripts are sent through

 @param guestCapture - the guest capture the archive digest is read with

 @example
 ```ts
 await step10Account({ options, guest, guestCapture, });
 ```
 */
export async function step10Account({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  await guest({
    options,
    script: accountGuestCheckScript(),
    log: 'step10-account-guest-check.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  if (options.addTestsBuildDir !== undefined) {
    await installZfsAddTestsBuild({
      options,
      guest,
      guestCapture,
    },);
  }
  await runAddTests({
    options,
    role: 'account',
  },);
}

//endregion The step 10 pool and add suite
