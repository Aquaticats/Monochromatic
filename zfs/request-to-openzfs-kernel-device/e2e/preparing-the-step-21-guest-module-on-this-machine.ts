// Preparing the Node tools, Rust toolchain and file-backed pool the step 21 guest arms read.

import {
  DOWNLOAD_RETRIES,
  DOWNLOAD_TIMEOUT_SECONDS,
  PREPARE_TOOLCHAIN_TIMEOUT_MS,
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  guestRustInstallScript,
} from './fixture.rust-tools-for-guest-builds.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  step10OpenZfsOf,
} from './the-step-10-arm-paths.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 Install the Node tools, the Rust toolchain with cargo, and the file-backed pool the step 21 guest arms read.

 @param options - run options

 @example
 ```ts
 await prepareStep21OnThisMachine(options);
 ```
 */
export async function prepareStep21OnThisMachine(options: Options,): Promise<void> {
  /**
   The script that installs Node, npm and pnpm as the step 21 driver's `tools` step does.
   */
  const tools = [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    "timeout 600 sh -c 'while fuser /var/lib/dpkg/lock-frontend > /dev/null 2>&1; do sleep 2; done'",
    'if test ! -x /usr/bin/node; then apt-get --option Acquire::Retries=2 update > /root/step21-tools.log 2>&1; apt-get --option Acquire::Retries=2 --yes install nodejs npm >> /root/step21-tools.log 2>&1; fi',
    'if test ! -x /usr/local/bin/pnpm; then npm install --global pnpm >> /root/step21-tools.log 2>&1; fi',
    '/usr/bin/node --version',
    '/usr/local/bin/pnpm --version',
    'tail --lines=5 /root/step21-tools.log',
  ].join('\n',);
  await guest({
    options,
    script: tools,
    log: 'joined-module-step21-tools.log',
    timeout: PREPARE_TOOLCHAIN_TIMEOUT_MS,
  },);
  /**
   The script that installs the Rust toolchain and cargo at `/root/.cargo/bin/cargo`.
   */
  const rust = guestRustInstallScript({
    retries: DOWNLOAD_RETRIES,
    downloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
  },);
  await guest({
    options,
    script: rust,
    log: 'joined-module-step21-toolchain.log',
    timeout: PREPARE_TOOLCHAIN_TIMEOUT_MS,
  },);
  /**
   The script that lays the step 21 pool and checkout mount point the module's arms read.
   */
  const pool = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    'mkdir --parents /var/lib/step21-fixture',
    'mkdir --parents /root/step21-checkout',
    'if ! zpool list -H -o name zfsstep21 > /dev/null 2>&1; then truncate --size 4G /var/lib/step21-fixture/pool.img; zpool create -f -O mountpoint=none zfsstep21 /var/lib/step21-fixture/pool.img; fi',
    'zpool list -H -o name,size zfsstep21',
  ].join('\n',);
  await guest({
    options,
    script: pool,
    log: 'joined-module-step21-pool.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}
