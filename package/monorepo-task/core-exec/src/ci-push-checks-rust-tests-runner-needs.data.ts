/**
 What a crate's tests need of the runner beyond the Ubuntu packages its compile needs, which `rust-ubuntu-packages.ts`
 holds, and the tasks that have to run before them. Each line names its crate and why.

 A need is `user-manager`, a lingering systemd user manager for the job's account, `tool:<name>`, a tool the
 repository-tools step installs from `chromapm.lock.json`, or `apt:<package>`, an Ubuntu package. A crate is also tested
 again when a tool it names moves in the lock.

 @module
 */

import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';

/**
 The crates that need something of the runner.
 */
export const CRATE_TEST_RUNNER_NEEDS: readonly PackageRunnerNeed[] = [
  {
    folder: 'package/async-prompt/cli',
    needs: [
      'apt:fish',
      'apt:zsh',
    ],
    reason: 'its tests start fish and zsh',
  },
  {
    folder: 'package/before-enter/cli',
    needs: [
      'apt:fish',
      'apt:zsh',
    ],
    reason: 'its tests start fish and zsh',
  },
  {
    folder: 'package/file-enforcer/cli',
    needs: [
      'apt:dbus',
      'apt:fish',
      'apt:libdrm-dev',
      'apt:libwayland-dev',
      'apt:libxkbcommon-dev',
    ],
    reason: 'its tests run under the notification recorder, a program of package/nested-wayland-session/cli that starts a dbus-daemon',
  },
  {
    folder: 'package/file-enforcer/core-rust',
    needs: ['apt:fish',],
    reason: 'its tests start fish',
  },
  {
    folder: 'package/file-manager/variant-qt',
    needs: [
      'apt:qml-qt6',
      'apt:qml6-module-qtqml-workerscript',
      'apt:qml6-module-qtquick',
      'apt:qml6-module-qtquick-controls',
      'apt:qml6-module-qtquick-templates',
      'apt:qml6-module-qtquick-window',
    ],
    reason: 'its tests load its QML scenes with the Qt QML runtime',
  },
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
      'apt:at-spi2-core',
      'apt:dbus',
    ],
    reason: 'its tests start the accessibility registry and a private dbus-daemon',
  },
  {
    folder: 'package/terminal/app',
    needs: ['tool:zig',],
    reason: 'its test task fetches the Ghostty inputs with zig and runs Cargo in a container it builds without zig',
  },
  {
    folder: 'package/zfs/request-to-openzfs-kernel-device',
    needs: ['tool:cargo-shadow',],
    reason: 'its test task builds the gate image through a task of package/git-policy/cli that runs cargo-shadow',
  },
];

/**
 A task that has to run before one crate's tests, because they use what it builds and their own target does not say so.
 */
export type CrateTestPrerequisite = {
  /**
   The crate folder.
   */
  readonly folder: string;
  /**
   The task reference.
   */
  readonly task: string;
  /**
   What the crate's tests take from it.
   */
  readonly reason: string;
};

/**
 The tasks that run before a crate's tests.
 */
export const CRATE_TEST_PREREQUISITES: readonly CrateTestPrerequisite[] = [
  {
    folder: 'package/file-enforcer/cli',
    task: '//package/nested-wayland-session/cli:build.debug',
    reason: 'its tests run under the notification recorder that task builds',
  },
];
