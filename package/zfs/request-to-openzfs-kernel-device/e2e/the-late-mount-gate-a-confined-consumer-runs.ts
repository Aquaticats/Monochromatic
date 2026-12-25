// The late-mount gate a confined consumer runs on the step 3 clone.
//
// What:  H1 gate 7: whether a confined user namespace can attach a clone, what an already running consumer sees
//        of a later mount, and whether rung 2 still serves an add inside that consumer.

import {
  ACCOUNT,
  OPENZFS_PREFIX,
  OPENZFS_SOURCE,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  type GuestRunner,
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  STEP3_CLONE_SNAPSHOT,
  STEP3_FIXTURE_ROOT,
  STEP3_OPENZFS,
  STEP3_POOL,
  STEP3_WRAPPER,
} from './the-step-3-arms-paths.ts';

//region The late-mount gate

/**
 One late-mount arm: what a confined consumer already started sees of a clone mounted afterwards.
 */
type VisibilityArm = {
  readonly propagation: string;
  readonly parentBind: boolean;
  readonly expected: 'VISIBLE' | 'HIDDEN';
};

/**
 The four arms the acceptance text names: shared and private propagation, with and without the read-only parent bind.
 The expected words are the measured ones of the step 3 run of 2026-11-20, not a guess: a read-only bind of the worktrees
 parent hides a mount made afterwards only under a private checkout, and a shared checkout propagates it into the
 consumer under the bind too. The design proposal's "Confined callers" says such a bind "can hide" a later mount, which
 holds for the private arm alone; the step 3 report records that reading.
 */
const VISIBILITY_ARMS: readonly VisibilityArm[] = [
  {
    propagation: 'shared',
    parentBind: false,
    expected: 'VISIBLE'
  },
  {
    propagation: 'private',
    parentBind: false,
    expected: 'HIDDEN'
  },
  {
    propagation: 'shared',
    parentBind: true,
    expected: 'VISIBLE'
  },
  {
    propagation: 'private',
    parentBind: true,
    expected: 'HIDDEN'
  },
];

/**
 The shell one confined consumer runs, quoted for the outer script.

 @param arm - the propagation and parent-bind arm the consumer runs

 @returns the shell text the confined consumer runs
 */
function lateMountConsumer(arm: VisibilityArm): string {
  /**
   The shell lines the confined consumer runs.
   */
  const lines = [
    'set -u',
    `if test ${arm.parentBind ? 'yes' : 'no'} = yes; then mount --rbind ${STEP3_FIXTURE_ROOT} ${STEP3_FIXTURE_ROOT}; mount --options remount,ro,bind ${STEP3_FIXTURE_ROOT}; fi`,
    `: > /tmp/step3-gate-7-ready`,
    // The host writes the go file after it mounts the clone; the loop is bounded so a lost signal still ends the arm.
    `i=0`,
    `while test ! -e ${STEP3_FIXTURE_ROOT}/gate-7-go; do i=$((i + 1)); if test $i -gt 150; then break; fi; sleep 0.1; done`,
    `if test -e ${STEP3_FIXTURE_ROOT}/late/marker; then echo VISIBLE > /tmp/step3-gate-7-result; else echo HIDDEN > /tmp/step3-gate-7-result; fi`,
  ];
  return lines.join('\n');
}

/**
 One late-mount arm's shell: start the consumer, mount the clone after it, signal it, and read what it saw.

 @param arm - the propagation and parent-bind arm to run

 @returns the shell lines of the arm
 */
function lateMountArm(arm: VisibilityArm): readonly string[] {
  /**
   The command that starts the confined consumer.
   */
  const consumer =
    `runuser --preserve-environment --user ${ACCOUNT} -- env HOME=/home/${ACCOUNT} PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin ` +
      `unshare --user --map-root-user --mount --propagation ${arm.propagation} -- sh -ec ${shellQuote(lateMountConsumer(arm))}`;
  return [
    `rm --force /tmp/step3-gate-7-ready /tmp/step3-gate-7-result ${STEP3_FIXTURE_ROOT}/gate-7-go`,
    `if mountpoint --quiet ${STEP3_FIXTURE_ROOT}/late; then zfs unmount ${STEP3_POOL}/gate-7-late; fi`,
    `${consumer} &`,
    'consumer=$!',
    'i=0',
    'while test ! -e /tmp/step3-gate-7-ready; do i=$((i + 1)); if test $i -gt 150; then break; fi; sleep 0.1; done',
    `zfs mount ${STEP3_POOL}/gate-7-late`,
    `echo go > ${STEP3_FIXTURE_ROOT}/gate-7-go`,
    'wait $consumer',
    'seen=$(cat /tmp/step3-gate-7-result)',
    `echo "gate 7 late-mount propagation=${arm.propagation} parent-bind=${arm.parentBind ? 'yes' : 'no'}: $seen (expected ${arm.expected})"`,
    `test "$seen" = ${arm.expected}`,
    `zfs unmount ${STEP3_POOL}/gate-7-late`,
    `rm --force ${STEP3_FIXTURE_ROOT}/gate-7-go`,
  ];
}

/**
 One confined mount attempt against the clone, and the words it printed.

 @param flags - the mount options the attempt passes

 @returns the shell lines that attempt and print the outcome

 @example
 ```ts
 mountAttempt('-o ro');
 ```
 */
function mountAttempt(flags: string): string {
  /**
   The mount option block, empty when the attempt passes no flags.
   */
  const option = flags.length === 0 ? '' : ` ${flags}`;
  return [
    `mkdir --parents /tmp/step3-gate-7-mount`,
    `if mount -t zfs${option} ${STEP3_POOL}/gate-7-clone /tmp/step3-gate-7-mount 2>/tmp/step3-gate-7-mount-error; then`,
    `  echo "CONFINED MOUNT ATTACHED${option}"; umount /tmp/step3-gate-7-mount`,
    `else`,
    `  echo "CONFINED MOUNT REFUSED${option}: $(tr --squeeze-repeats " " < /tmp/step3-gate-7-mount-error)"`,
    `fi`,
  ].join('\n');
}
/**
 The command that runs one script inside a private user and mount namespace as the delegated account.

 @param script - the shell text the confined consumer runs

 @returns the runuser and unshare command line

 @example
 ```ts
 confined('id -u');
 ```
 */
function confined(script: string): string {
  return `runuser --preserve-environment --user ${ACCOUNT} -- env HOME=/home/${ACCOUNT} LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin ` +
    `unshare --user --map-root-user --mount --propagation private -- sh -ec ${shellQuote(script)}`;
}


/**
 What:
  H1 gate 7, as the plan's acceptance text quotes it, run inside the guest.
 Why:
  The confined consumer the wrapper will serve is a user namespace,
  and OpenZFS declares `FS_USERNS_MOUNT`,
  so the gate asks whether a confined
   namespace can attach a clone at all,
  what a permitted host mount shows as the control,
  what a consumer already running sees of a mount made later,
   and whether rung 2 still serves an add inside that consumer.
  `kernel.apparmor_restrict_unprivileged_userns` is 1 on this guest,
  which makes a confined consumer's mount attempt fail for the wrong reason,
  so the arms set it to 0 and say so in their log.

 @param options - the run's options

 @param guest - the guest runner the gate script is sent through

 @example
 ```ts
 step3GateSeven({ options, guest, });
 ```
 */
export async function step3GateSeven({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The confined add arm's shell: a checkout whose files are aged, then an add served by clones.
   */
  const reflink = [
    'set -eu',
    `mkdir --parents ${STEP3_FIXTURE_ROOT}/checkout/account/repo`,
    `cd ${STEP3_FIXTURE_ROOT}/checkout/account/repo`,
    'git init --quiet --initial-branch=main',
    'mkdir --parents src',
    String.raw`printf "leaf\n" > src/leaf.txt`,
    // The clone rung declines a tree whose files average below its measured copy edge (about 8001 bytes a file on ZFS),
    //  so the fixture carries one bulk file above it.
    'head --bytes 32768 /dev/zero > src/bulk.bin',
    // The files are aged past the index's raciness window and the index refreshed, so the source is provably clean and the
    //  clone rung is offered it; a file written in the same second as its own index entry is no proof either way.
    `touch --date "2 minutes ago" src/leaf.txt src/bulk.bin`,
    'git add --all',
    'git -c user.name=Fixture -c user.email=fixture@example.invalid commit --quiet --message=files',
    'git update-index --refresh',
    `PATH=${STEP3_FIXTURE_ROOT}/checkout/account/bin:/usr/bin:/bin MONOCHROMATIC_VERBOSE=true git worktree add --quiet -b reflink-arm ../reflink-arm 2> /tmp/step3-gate-7-reflink.log`,
    'grep --quiet "clones served" /tmp/step3-gate-7-reflink.log',
    'echo "gate 7 confined consumer: rung 2 served the add inside the user namespace"',
  ].join('\n');
  /**
   The whole gate 7 script: the mount control, the confined attempts and the late-mount arms.
   */
  const script = [
    'set -eu',
    `export ${STEP3_OPENZFS}`,
    'echo "gate 7: kernel.apparmor_restrict_unprivileged_userns before the arms $(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"',
    // A confined consumer's mount attempt fails for the wrong reason while this is 1, so the arms take it to 0; the file
    //  is the kernel's and this guest is thrown away.
    'echo 0 > /proc/sys/kernel/apparmor_restrict_unprivileged_userns',
    'echo "gate 7: kernel.apparmor_restrict_unprivileged_userns during the arms $(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"',
    // The clone the mount arms ask for, with a marker inside it, and the account's own place on the checkout dataset.
    `zfs destroy -r ${STEP3_POOL}/gate-7-clone 2>/dev/null || true`,
    `mkdir --parents ${STEP3_FIXTURE_ROOT}/gate-7-clone-slot`,
    `zfs clone -o mountpoint=${STEP3_FIXTURE_ROOT}/gate-7-clone-slot ${STEP3_CLONE_SNAPSHOT} ${STEP3_POOL}/gate-7-clone`,
    `echo marker > ${STEP3_FIXTURE_ROOT}/gate-7-clone-slot/marker`,
    `rm --recursive --force ${STEP3_FIXTURE_ROOT}/checkout/account`,
    `mkdir --parents ${STEP3_FIXTURE_ROOT}/checkout/account/bin`,
    `chown --recursive ${ACCOUNT}:${ACCOUNT} ${STEP3_FIXTURE_ROOT}/checkout/account`,
    `ln --symbolic ${STEP3_WRAPPER} ${STEP3_FIXTURE_ROOT}/checkout/account/bin/git`,
    `echo "gate 7: OpenZFS declares the flag the gate asks about: $(grep --count FS_USERNS_MOUNT ${OPENZFS_SOURCE}/module/os/linux/zfs/zpl_super.c) lines of zpl_super.c"`,
    // The permitted host mount is the control: without it a refusal proves nothing. The clone mounted itself as it was
    //  created, so it is unmounted first and mounted again as the arm's own mount.
    `zfs unmount ${STEP3_POOL}/gate-7-clone`,
    `zfs mount ${STEP3_POOL}/gate-7-clone`,
    `grep --fixed-strings --quiet "${STEP3_FIXTURE_ROOT}/gate-7-clone-slot" /proc/self/mountinfo`,
    'echo "gate 7 control: root mounted the clone at the slot"',
    `zfs unmount ${STEP3_POOL}/gate-7-clone`,
    // A confined namespace may not attach it with any flags, whatever OpenZFS declares.
    `confined_mounts=$(${confined([
      mountAttempt(''),
      mountAttempt('-o ro'),
      mountAttempt('-o rw'),
      mountAttempt('-o zfsutil'),
      mountAttempt('-o ro,zfsutil'),
      'echo "gate 7: in-namespace user $(id -u)"'
    ].join('\n'))})`,
    'echo "$confined_mounts"',
    'if echo "$confined_mounts" | grep --quiet "CONFINED MOUNT ATTACHED"; then echo "a confined namespace attached the clone"; exit 1; fi',
    'echo "gate 7: every confined mount attempt was refused"',
    // The late-mount arms: the clone is created unmounted with a marker, and mounted after the consumer starts.
    `zfs destroy -r ${STEP3_POOL}/gate-7-late 2>/dev/null || true`,
    `zfs clone -o mountpoint=${STEP3_FIXTURE_ROOT}/late ${STEP3_CLONE_SNAPSHOT} ${STEP3_POOL}/gate-7-late`,
    `echo marker > ${STEP3_FIXTURE_ROOT}/late/marker`,
    `zfs unmount ${STEP3_POOL}/gate-7-late`,
    ...VISIBILITY_ARMS.flatMap(function linesOfLateMountArm(arm: VisibilityArm): readonly string[] {
      return lateMountArm(arm);
    },),
    // Rung 2 inside the confined consumer.
    // Rung 2 inside the confined consumer, with the pool's own count around it: the add must be served by clones and the
    //  pool must show the blocks it shared.
    `zpool sync ${STEP3_POOL}`,
    `cloned_before=$(zpool get -H -p -o value bcloneused ${STEP3_POOL})`,
    `confined_reflink=$(${confined(reflink)})`,
    'echo "$confined_reflink"',
    `zpool sync ${STEP3_POOL}`,
    `cloned_after=$(zpool get -H -p -o value bcloneused ${STEP3_POOL})`,
    'echo "gate 7: the confined add counted $((cloned_after - cloned_before)) cloned bytes"',
    'test $((cloned_after - cloned_before)) -gt 0',
    `zfs destroy -r ${STEP3_POOL}/gate-7-late`,
    `zfs destroy -r ${STEP3_POOL}/gate-7-clone`,
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step3-gate-7.log',
    timeout: SUITE_TIMEOUT_MS
  });
}


//endregion The late-mount gate
