#!/usr/bin/env node
/**
 Gives a rented machine what the checks of all packages need and its image does not have.

 The jobs of `.github/workflows/push-checks.yml` install what the packages of that job ask for. One machine for all checks
 installs the sum of it, from the same lists. The machine is thrown away afterwards, so nothing here is taken back.

 ```sh
 # on a rented machine, in the checkout, as a user who may use sudo without a password
 node package/monorepo-task/core-exec/src/give-a-machine-what-the-checks-of-all-packages-need.ts
 ```

 @module
 */

import {
  execFile,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import { dirname, } from 'node:path';
import { promisify, } from 'node:util';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { installFirefoxWithoutStoppingOtherCrates, } from './ci-push-checks-rust-tests-install-firefox.ts';
import { crateLegNeedsOf, } from './ci-push-checks-rust-tests-leg-needs.ts';
import { installSystemLibraries, } from './ci-push-checks-system-libraries-install-logic.ts';
import { systemLibrariesFor, } from './ci-push-checks-system-libraries.ts';
import { PACKAGE_TEST_RUNNER_NEEDS, } from './ci-push-checks-tested-package-runner-needs.data.ts';

/**
 Start of a need that names an Ubuntu package.
 */
const UBUNTU_PACKAGE = 'apt:';

/**
 Start of a need that names a container image.
 */
const IMAGE = 'image:';

/**
 Folder of the package whose install holds Electron. Its program is downloaded by a script that `pnpm` does not run.
 */
const ELECTRON = 'package/nested-wayland-session/cli/node_modules/electron';

/**
 Commands that change what the machine allows, or fetch what no list of ours names.
 */
const COMMANDS: readonly (readonly string[])[] = [
  // One user may hold 128 folder watches on Ubuntu. On 2027-01-02 eleven window tests failed because more tests than that
  // ran side by side on 64 processors.
  [
    'sudo',
    'sysctl',
    '--write',
    'fs.inotify.max_user_instances=8192',
  ],
  // A test of cargo-shadow reads the disk weight of a group, which Ubuntu does not hand to a user's manager.
  [
    'sudo',
    'sh',
    '-c',
    'mkdir --parents /etc/systemd/system/user@.service.d && printf "[Service]\\nDelegate=cpu cpuset io memory pids\\n" > /etc/systemd/system/user@.service.d/delegate.conf && systemctl daemon-reload && systemctl restart "user@$1.service"',
    'sh',
    String(process.getuid?.() ?? '',),
  ],
  // A test starts Podman where every Linux distribution has it. The image has a newer one in another place.
  [
    'sudo',
    'sh',
    '-c',
    '[ -e /usr/bin/podman ] || ln --symbolic "$(command -v podman)" /usr/bin/podman',
  ],
  // The lint of two packages for Windows with Microsoft's tools.
  [
    'rustup',
    'target',
    'add',
    'x86_64-pc-windows-msvc',
  ],
  // The browser for the tests that look at a page.
  [
    'agent-browser',
    'install',
  ],
  // The tests of chromapm run below this checkout, whose own list asks for permission otherwise.
  [
    'chromapm',
    'allow',
    '--yes',
  ],
  [
    'node',
    `${ELECTRON}/install.js`,
  ],
  // Its install above only warns when it fails.
  [
    'firefox',
    '--version',
  ],
  [
    'sudo',
    'ln',
    '--force',
    '--symbolic',
    `${process.cwd()}/${ELECTRON}/cli.js`,
    '/usr/local/bin/electron',
  ],
];

/**
 Runs one command with this program's own output.

 @param command - program and its arguments

 @throws Error when it ends with another status than 0
 */
async function run(command: readonly string[],): Promise<void> {
  const [
    file = '',
    ...args
  ] = command;
  /**
   The running program.
   */
  const child = spawn(
    file,
    args,
    { stdio: 'inherit', },
  );
  await once(
    child,
    'exit',
  );
  if (child.exitCode !== 0)
    throw new Error(`${file} ${args.join(' ',)} ended with status ${String(child.exitCode,)}, so checks would fail for a reason that lies in the machine.`,);
}

/**
 Names what the lists of today's jobs ask for with a given start.

 @param start - start of the need, which is cut off

 @returns rest of each such need
 */
function needsStartingWith(start: string,): readonly string[] {
  return PACKAGE_TEST_RUNNER_NEEDS.flatMap(function needsOf({ needs, },): readonly string[] {
    return needs
      .filter(function starts(need,): boolean {
        return need.startsWith(start,);
      },)
      .map(function withoutStart(need,): string {
        return need.slice(start.length,);
      },);
  },);
}

/**
 Installs everything.

 @throws Error when a step fails

 @example
 ```ts
 await giveTheMachineWhatTheChecksNeed();
 ```
 */
export async function giveTheMachineWhatTheChecksNeed(): Promise<void> {
  /**
   Manifest of every Rust package, one in each line.
   */
  const manifests = await promisify(execFile,)(
    'git',
    [
      'ls-files',
      '--',
      'package/**/Cargo.toml',
    ],
    { maxBuffer: Number.POSITIVE_INFINITY, },
  );
  /**
   Folder of every Rust package.
   */
  const folders = manifests.stdout
    .split('\n',)
    .filter(Boolean,)
    .map(function folderOf(path,): string {
      return dirname(path,);
    },);
  // The installer of the jobs takes its list from here.
  process.env.LIBRARIES = [
    ...new Set([
      ...systemLibrariesFor({ packages: folders, },),
      ...crateLegNeedsOf({ folders, },)
        .libraries,
      ...needsStartingWith(UBUNTU_PACKAGE,),
    ],),
  ].join(' ',);
  await installSystemLibraries();
  // GitHub names a folder for what a step needs only while it runs.
  process.env.RUNNER_TEMP ??= scratchRoot();
  await installFirefoxWithoutStoppingOtherCrates();
  for (const command of [
    ...COMMANDS,
    ...needsStartingWith(IMAGE,)
      .map(function pull(image,): readonly string[] {
        return [
          'podman',
          'pull',
          image,
        ];
      },),
  ]) {
    // oxlint-disable-next-line no-await-in-loop -- steps print what they do, and mixed lines could not be told apart
    await run(command,);
  }
}

if (import.meta.main) await giveTheMachineWhatTheChecksNeed();
