/**
 What a crate's tests need of the runner beyond the Ubuntu packages its compile needs, which
 `rust-closure-ubuntu-packages.ts` holds: one line for each crate with its reason.

 `user-manager` is a lingering systemd user manager for the job's account, `tool:<name>` a tool the repository-tools step
 installs from `chromapm.lock.json`, and `apt:<package>` an Ubuntu package. A crate is also tested again when a tool it
 names moves in the lock.

 @module
 */

import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';

/**
 The crates that need something of the runner.
 */
export const CRATE_TEST_RUNNER_NEEDS: readonly PackageRunnerNeed[] = [
  {
    folder: 'package/linter/monochromatic-lint-closure',
    needs: [
      'tool:cargo-dylint',
      'tool:dylint-link',
    ],
    reason: 'its Cargo settings link with dylint-link, and its tests build and load a Dylint library',
  },
  {
    folder: 'package/nested-wayland-session/cli',
    needs: [
      'apt:libdrm-dev',
      'apt:libwayland-dev',
      'apt:libxkbcommon-dev',
    ],
    reason: 'its test task runs Cargo in a container it builds when pkg-config finds no wayland-server, xkbcommon and libdrm',
  },
  {
    folder: 'package/terminal/app',
    needs: ['tool:zig',],
    reason: 'its test task fetches the Ghostty inputs with zig and runs Cargo in a container it builds without zig',
  },
];
