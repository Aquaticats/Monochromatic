// Building the programs a restarted guest test runs, and installing them where its container reads them.
//
// What:  builds the wrapper's release program and the test program that holds the test on this runner, and installs both
//        into the folders the container mounts.
// Why here: the boot order test and the shutdown test differ only in which test program holds their test.

import {
  join,
} from 'node:path';

import {
  host,
} from './host-commands.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  CONTAINER_STEP_TIMEOUT_MS,
} from './running-a-restart-guest-phase-on-this-runner.ts';
import {
  GUEST_RELEASE_BINARY,
  GUEST_ROOTFS,
  GUEST_RUNNER_FOLDER,
  GUEST_TEST_BINARY,
  INSTALLED_PROGRAM,
} from './the-restart-guest-setup-on-this-runner.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 How long this runner's build of the test and release programs may take.
 */
const BUILD_TIMEOUT_MS = 1_500_000;

/**
 The program that prints the last executable of one kind a Cargo message file names, and fails when there is none.
 */
const LAST_EXECUTABLE_PROGRAM =
  String.raw`const fs=require("node:fs"); const rows=fs.readFileSync(process.argv[1],"utf8").split("\n").filter((line)=>line.length>0).map((line)=>JSON.parse(line)); const found=rows.filter((row)=>row.reason==="compiler-artifact" && typeof row.executable==="string" && row.executable.length>0 && row.target && Array.isArray(row.target.kind) && row.target.kind.includes(process.argv[2])); const last=found[found.length-1]; if (!last) { process.exit(1); } process.stdout.write(last.executable);`;

/**
 Build the release program and one test program on this runner and install them where the container reads them.

 @param options - run options

 @param testWords - words that choose the test program for `cargo test`

 @param testKind - Cargo's word for that kind of target in its messages

 @param logPrefix - what the names of this build's logs and message files start with

 @throws Error when the cargo build or the install failed

 @example
 ```ts
 await buildAndInstallRestartedGuestPrograms({ options, testWords: '--lib', testKind: 'lib', logPrefix: 'restart' });
 ```
 */
export async function buildAndInstallRestartedGuestPrograms({
  options,
  testWords,
  testKind,
  logPrefix,
}: {
  readonly options: Options;
  readonly testWords: string;
  readonly testKind: 'lib' | 'test';
  readonly logPrefix: string;
},): Promise<void> {
  await host({
    options,
    command: 'sh',
    args: [
      '-ec',
      [
        'set -eu',
        'mkdir --parents target',
        `cargo build --locked --bins --message-format=json > target/${logPrefix}-bins.json`,
        `cargo test ${testWords} --locked --features test-only-switches --no-run --message-format=json > target/${logPrefix}-test.json`,
        `binary=$(node -e '${LAST_EXECUTABLE_PROGRAM}' target/${logPrefix}-test.json ${testKind})`,
        `built=$(node -e '${LAST_EXECUTABLE_PROGRAM}' target/${logPrefix}-bins.json bin)`,
        'test -x "$binary"',
        'test -x "$built"',
        `install --mode=0755 "$binary" ${GUEST_ROOTFS}/tmp/lib-test-binary`,
        `install --mode=0755 "$built" ${GUEST_ROOTFS}/tmp/monochromatic-git-policy-cli`,
      ].join('\n',),
    ],
    log: `${logPrefix}-build.log`,
    timeoutMs: BUILD_TIMEOUT_MS,
    workingFolder: join(
      options.wrapperCrate,
      'package/git-policy/cli',
    ),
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
    log: `${logPrefix}-install-programs.log`,
    timeout: CONTAINER_STEP_TIMEOUT_MS,
  },);
}
