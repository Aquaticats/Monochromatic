/**
 The two guest scripts the forced act's driver starts detached: each unpacks the library test binary the round built in a
 container and pushed, and runs its own test set from it.

 Both outlive one `mvm exec`: the arm's phases plus the locked holder's stop take minutes, so a plain `mvm exec` loses
 their result when the guest agent misses one status request
 (`doc/troubleshooting/mvm-guest-agent-forgets-a-long-commands-result.md`). They live in a file of their own so the
 driver's file stays inside the linter's line budget, and so an arm can be run again without another push of the binary.

 Neither script compiles the crate. An arm started with `cargo nextest run` compiles whatever the round pushed into the
 guest before it runs it, so it can never be the binary the round built outside the guest (issue 6733); what each script
 starts instead is {@link LIBTEST_BINARY_IN_THE_GUEST}, which `e2e/forced-act-guest-libtest-binary.ts` packed and pushed
 and each script unpacks.

 Every line a script runs is written in that script, and no two scripts share a builder: a control reads each script's own
 text (`e2e/forced-act-guest-arm-scripts.unit.test.ts`), so a line the control judges has to stand where it says it does.

 The guest's name check is `none` here: the arm itself refuses a machine whose host name is not the guest's
 (`Fixture::from_environment`), and each script touches only the pool, the binary and the fixture folders it names.
 */

import {
  LIBTEST_ARCHIVE_IN_THE_GUEST,
  LIBTEST_BINARY_IN_THE_GUEST,
  LIBTEST_FOLDER_IN_THE_GUEST,
} from './forced-act-guest-libtest-binary.ts';

/**
 The pool the arm builds and destroys.
 */
export const POOL = 'forcedact';

/**
 The folder the pool's image lives under.
 */
export const FIXTURE_ROOT = '/var/lib/forced-act-fixture';

/**
 The OpenZFS 2.4.4 prefix the guest's recipe installs.
 */
export const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';

/**
 The `PATH` the guest's OpenZFS userspace needs.
 */
const OPENZFS_PATH = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;

/**
 The environment variable naming the guest the arm may run in.
 */
const GUEST_VARIABLE = 'CLI_GIT_ZFS_FORCED_ACT_GUEST';

/**
 The arm's own log inside the guest, which the run pulls back as its evidence.
 */
export const ARM_LOG = '/root/forced-act-arm.log';

/**
 The `release-*` phases' own log inside the guest, which the run pulls back as that step's evidence.
 */
export const RELEASE_LOG = '/root/forced-act-release.log';

/**
 The guest's own script: run the arm, refuse a returned one, and copy its log to the shared folder.

 The account's user manager is started before the arm and stopped after it, because the locked holder's phase stops a
 unit of that manager and a guest's account is never logged in.

 @param name - the guest's name, which the arm's own environment names

 @param markers - the `FORCEDACT` lines the run must find in the arm's log, one per phase

 @returns the script, as the shell lines the guest runs

 @example
 ```ts
 await startDetachedGuestScript({ chosen, script: armScript({ name: 'forced-act', markers }), log: 'arm.log', timeoutMilliseconds: 900_000, nameCheck: 'none' });
 ```
 */
export function armScript({
  name,
  markers,
}: {
  readonly name: string;
  readonly markers: readonly string[];
},): string {
  return [
    'set -eu',
    `export PATH=${OPENZFS_PATH}:/root/.cargo/bin:$PATH`,
    `export ${GUEST_VARIABLE}=${name}`,
    `export CLI_GIT_ZFS_FORCED_ACT_POOL=${POOL}`,
    `export CLI_GIT_ZFS_FORCED_ACT_PREFIX=${OPENZFS_PREFIX}`,
    `export CLI_GIT_ZFS_FORCED_ACT_ROOT=${FIXTURE_ROOT}`,
    // The phase that stops a unit of the account's own manager reads its own line back from the guest's journal, and a
    // build made for tests files an entry only where a control names where it goes: this names the guest's own journal
    // socket, which is the machine's whole point in this arm and never a person's machine.
    'export CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=/run/systemd/journal/socket',
    // The binary this round built and pushed, unpacked over whatever an earlier run left: a copy from an earlier run is
    // that run's binary, not this one's.
    `rm --recursive --force ${LIBTEST_FOLDER_IN_THE_GUEST}`,
    `mkdir --parents ${LIBTEST_FOLDER_IN_THE_GUEST}`,
    `tar --extract --gzip --file ${LIBTEST_ARCHIVE_IN_THE_GUEST} --directory ${LIBTEST_FOLDER_IN_THE_GUEST}`,
    // A run that was killed leaves its pool and the checkout mount this arm's phase makes in the guest's root
    // namespace, and a pool that exists refuses the next run's own.
    `nsenter --target 1 --mount -- umount ${FIXTURE_ROOT}/checkout 2>/dev/null || true`,
    `zpool destroy -f ${POOL} 2>/dev/null || true`,
    'loginctl enable-linger root',
    'for look in $(seq 1 120); do if systemctl is-active --quiet user@0.service; then break; fi; sleep 0.5; done',
    'systemctl is-active user@0.service',
    // The whole of libtest's own line: the binary the round built, the test's own name for its filter, and the two words
    // that run an `#[ignore]`d test and keep what it prints. nextest's `run` word stood here, and it compiled the crate
    // in the guest before it ran anything, which no arm may do again.
    `if ${LIBTEST_BINARY_IN_THE_GUEST} the_forced_act_guest_arm_tests --include-ignored --nocapture > ${ARM_LOG} 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=60 ${ARM_LOG}`,
    'test "$status" = 0',
    // A returning arm is not a passing arm, which the binding's own live recipe also holds.
    `if grep --quiet '^SKIPPED' ${ARM_LOG}; then echo 'the arm returned without running'; exit 1; fi`,
    ...markers
      .map(function markerLine(marker: string,): string {
        return `grep --quiet --fixed-strings ${shellQuote(marker,)} ${ARM_LOG}`;
      },),
    `cp ${ARM_LOG} /mnt/shared/forced-act-arm.log`,
    'loginctl disable-linger root',
    // The pool goes even when the arm left it behind, so the guest is ready for another run.
    `zpool destroy -f ${POOL} 2>/dev/null || true`,
    `rm --force ${FIXTURE_ROOT}/pool.img 2>/dev/null || true`,
  ]
    .join('\n',);
}

/**
 The guest's own script for the arm's `release-*` phases alone, which size the destroy's re-ask.

 They are one test of their own, so a phase of the arm that fails on a guest cannot keep them from running: the arm's own
 test stops at its first failing phase, and the six `release-*` phases are the reading `T_release` is sized from.

 @param name - the guest's name, which the arm's own environment names

 @param markers - the `FORCEDACT` lines the run must find in this log, one per phase

 @returns the script, as the shell lines the guest runs

 @example
 ```ts
 await startDetachedGuestScript({ chosen, script: releaseArmScript({ name, markers }), log: 'release.log', nameCheck: 'none' });
 ```
 */
export function releaseArmScript({
  name,
  markers,
}: {
  readonly name: string;
  readonly markers: readonly string[];
},): string {
  return [
    'set -eu',
    `export PATH=${OPENZFS_PATH}:/root/.cargo/bin:$PATH`,
    `export ${GUEST_VARIABLE}=${name}`,
    `export CLI_GIT_ZFS_FORCED_ACT_POOL=${POOL}`,
    `export CLI_GIT_ZFS_FORCED_ACT_PREFIX=${OPENZFS_PREFIX}`,
    `export CLI_GIT_ZFS_FORCED_ACT_ROOT=${FIXTURE_ROOT}`,
    'export CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=/run/systemd/journal/socket',
    // The binary this round built and pushed, unpacked over whatever an earlier run left.
    `rm --recursive --force ${LIBTEST_FOLDER_IN_THE_GUEST}`,
    `mkdir --parents ${LIBTEST_FOLDER_IN_THE_GUEST}`,
    `tar --extract --gzip --file ${LIBTEST_ARCHIVE_IN_THE_GUEST} --directory ${LIBTEST_FOLDER_IN_THE_GUEST}`,
    `nsenter --target 1 --mount -- umount ${FIXTURE_ROOT}/checkout 2>/dev/null || true`,
    `zpool destroy -f ${POOL} 2>/dev/null || true`,
    // The same line the arm runs, with the test of the six `release-*` phases as its filter.
    `if ${LIBTEST_BINARY_IN_THE_GUEST} the_forced_act_guest_arm_release_tests --include-ignored --nocapture > ${RELEASE_LOG} 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=60 ${RELEASE_LOG}`,
    'test "$status" = 0',
    `if grep --quiet '^SKIPPED' ${RELEASE_LOG}; then echo 'the phase returned without running'; exit 1; fi`,
    ...markers
      .map(function releaseMarkerLine(marker: string,): string {
        return `grep --quiet --fixed-strings ${shellQuote(marker,)} ${RELEASE_LOG}`;
      },),
    `cp ${RELEASE_LOG} /mnt/shared/forced-act-release.log`,
    // The pool goes even when the phase left it behind, so the guest is ready for another run.
    `zpool destroy -f ${POOL} 2>/dev/null || true`,
    `rm --force ${FIXTURE_ROOT}/pool.img 2>/dev/null || true`,
  ]
    .join('\n',);
}

/**
 Quote one word for the guest's shell.

 A marker holds spaces and `=`, so the word the guest's `grep` reads must be one word.

 @param word - the text to quote

 @returns the word, quoted for `sh`

 @example
 ```ts
 shellQuote('FORCEDACT phase=arm-finished'); // 'FORCEDACT phase=arm-finished'
 ```
 */
function shellQuote(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}
