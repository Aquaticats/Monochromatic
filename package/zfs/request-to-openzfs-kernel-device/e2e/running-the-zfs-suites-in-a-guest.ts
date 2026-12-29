// Pushing the crate to the guest, building it there and running its live suites.
//
// What:  packs the crate, pushes the tarball, builds it inside the guest, runs the root suite and then the delegated
//        account's suite, each requiring that no live arm skipped.

import { join, } from 'node:path';

import {
  ACCOUNT,
  CRATE_BUILD_TIMEOUT_MS,
  CRATE_DIR,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  fixtureEnvironment,
  type GuestRunner,
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import { guestRustAccountEnvironmentLines, } from './fixture.rust-tools-for-guest-builds.ts';
import { host, } from './host-commands.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The live suites in the guest

/**
 Push the crate, build it inside the guest, and run the root and account suites.

 @param options - the run's options

 @param guest - the guest runner the build and suites are sent through

 @throws Error when the push, the build or either suite fails

 @example
 ```ts
 await run({ options, guest, });
 ```
 */
export async function run({
  options,
  guest,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The tarball path the crate is packed into before the push.
   */
  const tarball = join(
    options.logDir,
    'subject.tar.gz',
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
      '--directory',
      options.crate,
      '.',
    ],
    log: 'host-package.log',
  },);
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
        .pushDestinationOf('subject.tar.gz'),
    ],
    log: 'guest-push.log',
  },);
  /**
   The script that unpacks and builds the crate inside the guest.
   */
  const build = [
    'set -eu',
    // A libvirt push lands in the guest's shared folder and keeps only the file name; a
    // cloud push honours the path. Both routes end with the tarball at /root.
    `if test -f ${options.backend
      .pushedFolder}/subject.tar.gz; then cp ${options.backend
        .pushedFolder}/subject.tar.gz /root/subject.tar.gz; fi`,
    `rm --recursive --force ${CRATE_DIR}`,
    `mkdir --parents ${CRATE_DIR}`,
    `tar --extract --gzip --file /root/subject.tar.gz --directory ${CRATE_DIR}`,
    `cd ${CRATE_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    'cargo build --release --tests --locked > /root/zfs-crate-build.log 2>&1',
    'tail --lines=3 /root/zfs-crate-build.log',
  ].join('\n');
  await guest({
    options,
    script: build,
    log: 'guest-crate-build.log',
    timeout: CRATE_BUILD_TIMEOUT_MS,
  },);

  // The root suite excludes the delegated arms, so no live test may skip here:
  // an arm that skipped would be a passing test whose assertions never ran, and
  // `SKIP <test>` at column 0 is what a returning live test prints. The match is
  // `^SKIP live_` because a returning live test names itself `live_...`; the
  // device-free `fixture_tests` prints the host-run notice while proving that
  // branch, and it is not a live arm.
  //
  // The absence check is an explicit `if`, because POSIX `set -e` ignores a
  // command whose status is inverted by `!`, so `! grep --quiet` would never
  // stop the script.
  // `--no-capture` runs the tests serially and prints their output, so the
  // suite's `MEASUREMENT` lines are in the log. `--filterset` (not `-E`) and the
  // long flags below keep every option spelled out.
  /**
   The script that runs the root suite and requires its measurement lines.
   */
  const rootSuite = [
    'set -eu',
    `cd ${CRATE_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    `export ${fixtureEnvironment(options)}`,
    'if cargo nextest run --release --locked --run-ignored all --no-fail-fast --status-level all ' +
      '--no-capture --filterset "not test(live_account_tests)" '
      +
      '> /root/zfs-root-suite.log 2>&1; then status=0; else status=$?; fi',
    'tail --lines=30 /root/zfs-root-suite.log',
    'test "$status" = 0',
    `if grep --quiet '^SKIP live_' /root/zfs-root-suite.log; then echo 'a live arm returned without running'; exit 1; fi`,
    `if grep --quiet '^SKIP gate_arm' /root/zfs-root-suite.log; then echo 'the gate arm returned without running'; exit 1; fi`,
    `grep --quiet '^MEASUREMENT gate ' /root/zfs-root-suite.log`,
    `grep --quiet '^MEASUREMENT guest kernel=' /root/zfs-root-suite.log`,
    `grep --quiet '^layout zfs_cmd bytes=' /root/zfs-root-suite.log`,
    `grep --quiet '^MEASUREMENT promoted-batch ' /root/zfs-root-suite.log`,
    `grep --quiet '^MEASUREMENT snapshot-ioctl ' /root/zfs-root-suite.log`,
  ].join('\n');
  await guest({
    options,
    script: rootSuite,
    log: 'guest-root-suite.log',
    timeout: SUITE_TIMEOUT_MS,
  },);

  // The account episode is its own script so the delegated run keeps every
  // assertion without a second layer of shell quoting: the suite must pass, no
  // live arm may skip (the same explicit check, for the same `set -e` reason),
  // and a line only a delegated arm prints must be there.
  /**
   The script the delegated account runs through `runuser`.
   */
  const accountScript = [
    'set -eu',
    `cd ${CRATE_DIR}`,
    'if cargo nextest run --release --locked --run-ignored all --no-fail-fast --status-level all ' +
      '--no-capture --filterset "test(live_account_tests)" '
      +
      `> /home/${ACCOUNT}/zfs-account-suite.log 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=30 /home/${ACCOUNT}/zfs-account-suite.log`,
    'test "$status" = 0',
    `if grep --quiet '^SKIP live_' /home/${ACCOUNT}/zfs-account-suite.log; then echo 'a live arm returned without running'; exit 1; fi`,
    `grep --quiet '^MEASUREMENT account ' /home/${ACCOUNT}/zfs-account-suite.log`,
  ].join('\n');
  /**
   The script that hands the crate to the account and runs its suite.
   */
  const accountSuite = [
    'set -eu',
    `chown --recursive ${ACCOUNT}:${ACCOUNT} ${CRATE_DIR}`,
    `if test ! -d /home/${ACCOUNT}/.cargo; then cp --archive /root/.cargo /home/${ACCOUNT}/.cargo; fi`,
    `if test -d /root/.rustup; then cp --archive /root/.rustup /home/${ACCOUNT}/.rustup; fi`,
    `chown --recursive ${ACCOUNT}:${ACCOUNT} /home/${ACCOUNT}/.cargo`,
    `if test -e /home/${ACCOUNT}/.rustup; then chown --recursive ${ACCOUNT}:${ACCOUNT} /home/${ACCOUNT}/.rustup; fi`,
    ...guestRustAccountEnvironmentLines({ accountHome: `/home/${ACCOUNT}`, },),
    `chown --recursive ${ACCOUNT}:${ACCOUNT} /home/${ACCOUNT}/.cargo`,
    `runuser --preserve-environment --user ${ACCOUNT} -- env HOME=/home/${ACCOUNT} ` +
      `CARGO_HOME=/home/${ACCOUNT}/.cargo RUSTUP_HOME=$account_rustup_home `
      +
      `PATH=/home/${ACCOUNT}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin `
      +
      `${fixtureEnvironment(options)} `
      +
      `sh -ec ${shellQuote(accountScript)}`,
  ].join('\n');
  await guest({
    options,
    script: accountSuite,
    log: 'guest-account-suite.log',
    timeout: SUITE_TIMEOUT_MS,
  },);
}

//endregion The live suites in the guest
