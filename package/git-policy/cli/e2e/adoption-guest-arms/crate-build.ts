/**
 Push this checkout into the guest and build the crate's test target and
 executable there.

 The snapshot is the same repository-shaped tree the container gate builds from
 (`bin/native-wrapper-snapshot.ts`), so the arm compiles against the path crates
 the wrapper links, the ZFS binding among them, rather than against a copy
 somebody remembered to add.

 One build job and a swap file are what keep the build inside the guest. The
 guest is a four-vCPU image, and this crate's release test build at Cargo's
 default parallelism fills it: measured on 2026-11-25 (issue 6458), two jobs
 peaked the guest agent's own unit at 7.45 GiB of the guest's 7.75 GiB, and one
 run ended with the kernel killing a rustc at 5.15 GiB inside that unit. A kill
 would show as a failing build with its own error, because mvm's template sets the
 agent's `OOMPolicy=continue`, so the agent survives and still reports it
 (`doc/troubleshooting/mvm-guest-agent-forgets-a-long-commands-result.md`).

 @example
 ```ts
 await buildInGuest({ chosen });
 ```
 */

import {
  SWAP_GIBIBYTES,
} from '../../bin/mvm-guest-bounds.ts';
import { shellQuote, } from '../../bin/mvm-guest-command-line.ts';
import type {
  GuestFacts,
} from '../../bin/mvm-guest-guest-facts.ts';
import {
  pushWorktreeSnapshot,
} from '../../bin/mvm-guest-host-command.ts';
import { rentedMachinePins, } from '../../bin/native-rented-machine-pins.ts';

import {
  buildFinishMarginMilliseconds,
  crateBuildTimeoutMilliseconds,
  crateDirectory,
} from './adoption-fixture.ts';
import { detachedStep, } from './detached-step.ts';

/**
 The add tests run on their own checkout because they keep using it across guest restarts.
 Only these fixed guest paths can be replaced by a build.
 */
const builds = {
  adoption: {
    directory: crateDirectory,
    compilerLog: '/root/adoption-build.log',
    hostLog: 'guest-crate-build.log',
  },
  add: {
    directory: '/opt/zfs-step-10-repo',
    compilerLog: '/root/step10-wrapper-build.log',
    hostLog: 'step10-wrapper-build.log',
  },
  batch: {
    directory: '/opt/zfs-step-16-batch-repo',
    compilerLog: '/root/step16-wrapper-build.log',
    hostLog: 'step16-wrapper-build.log',
  },
} as const;

/**
 Push this checkout into the guest and build the crate's tests there.

 @param chosen - guest name and log folder for this run

 @param suite - select the checkout and compiler log the tests will read

 @throws Error naming the step that refused

 @example
 ```ts
 await buildInGuest({ chosen });
 ```
 */
export async function buildInGuest({
  chosen,
  suite = 'adoption',
}: {
  readonly chosen: GuestFacts;
  readonly suite?: 'adoption' | 'add' | 'batch';
},): Promise<void> {
  /**
   Select the output locations together so a rerun never clears the other suite's tree.
   */
  const {
    directory,
    compilerLog,
    hostLog,
  } = builds[suite];
  /**
   The binding's guest starts with its own stable compiler.
   Set the wrapper's locked compiler only for the unpacked crate so the later arm commands use it too.
   */
  const { rust, } = await rentedMachinePins();
  await pushWorktreeSnapshot({ chosen, },);
  /**
   The guest's whole build, which unpacks the pushed archive and compiles the
   tests the arms run.
   */
  const compile = suite === 'batch'
    ? 'cargo test --release --locked --features test-only-switches --lib --no-run'
    : 'cargo build --release --test native_binary --locked --features test-only-switches';
  /**
   The snapshot arms run in the library. The add and adoption tests need the wrapper executable.
   */
  const script = [
    'set -eu',
    'if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi',
    `rm --recursive --force ${shellQuote(directory,)}`,
    `mkdir --parents ${shellQuote(directory,)}`,
    `tar --extract --gzip --file /root/subject.tar.gz --directory ${shellQuote(directory,)}`,
    `cd ${shellQuote(directory,)}/package/git-policy/cli`,
    'export PATH=/root/.cargo/bin:$PATH',
    `rustup toolchain install ${shellQuote(rust,)} --profile minimal --no-self-update --override`,
    'rustc --version',
    'cargo nextest --version',
    `if ! swapon --show | grep --quiet /swapfile; then fallocate --length ${SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi`,
    `if CARGO_BUILD_JOBS=1 ${compile} > ${shellQuote(compilerLog,)} 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=30 ${shellQuote(compilerLog,)}`,
    'exit "$status"',
  ].join('\n',);
  await detachedStep({
    chosen,
    script,
    log: hostLog,
    timeoutMilliseconds: crateBuildTimeoutMilliseconds,
    finishTimeoutMilliseconds: crateBuildTimeoutMilliseconds + buildFinishMarginMilliseconds,
  },);
}
