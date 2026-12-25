/**
 What a crate's tests need of the runner beyond the Ubuntu packages its compile needs, which `rust-ubuntu-packages.ts`
 holds, one line for each crate with its reason.

 A need is `user-manager`, a lingering systemd user manager for the job's account, `tool:<name>`, a tool the
 repository-tools step installs from `chromapm.lock.json`, `apt:<package>`, an Ubuntu package, `task:<address>`, a
 Pants task the step runs before the crate's tests, or `crates:<folder>`, another crate whose locked dependencies the
 step fetches because a task the tests start builds it offline. A crate is also tested again when a tool it names moves
 in the lock.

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
  // The Rust tests check leaves this crate to the cargo-shadow-suite check, whose job has these as steps of its own; the
  // publish workflow's test job reads them here.
  {
    folder: 'package/cargo-shadow/cli',
    needs: [
      'apt:sqlite3',
      'apt:strace',
      'user-manager',
      'user-namespaces',
    ],
    reason: 'its private-namespace tests drive strace and sqlite3 and re-execute under unshare, and its control-group tests ask a user manager for a scope',
  },
  {
    folder: 'package/desktop-notification/core-rust',
    needs: ['apt:libkf6config-bin',],
    reason: 'its tests read and write plasmanotifyrc with kreadconfig6 and kwriteconfig6 of KDE',
  },
  {
    folder: 'package/file-enforcer/cli',
    needs: [
      'apt:dbus',
      'apt:fish',
      'apt:libdrm-dev',
      'apt:libwayland-dev',
      'apt:libxkbcommon-dev',
      'task://package/nested-wayland-session/cli:build.debug',
    ],
    reason: 'its tests run under the notification recorder, a program of package/nested-wayland-session/cli that starts a dbus-daemon and that its test task does not build',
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
    folder: 'package/media-controls/core-rust',
    needs: ['apt:dbus',],
    reason: 'its tests start a private dbus-daemon',
  },
  {
    folder: 'package/nested-wayland-session/cli',
    needs: [
      'apt:at-spi2-core',
      'apt:bubblewrap',
      'apt:dbus',
      'apt:gettext',
      'apt:gir1.2-gtk-4.0',
      'apt:gtk-update-icon-cache',
      'apt:itstool',
      'apt:libatk-bridge2.0-dev',
      'apt:libatspi2.0-dev',
      'apt:libegl-mesa0',
      'apt:libegl1',
      'apt:libgbm1',
      'apt:libgl1-mesa-dri',
      'apt:libgles2',
      'apt:libglib2.0-bin',
      'apt:libinput10',
      'apt:meson',
      'apt:orca',
      'apt:python-gi-dev',
      'apt:python3-gi',
      'apt:qml-qt6',
      'apt:qml6-module-qtqml-workerscript',
      'apt:qml6-module-qtquick',
      'apt:qml6-module-qtquick-controls',
      'apt:qml6-module-qtquick-templates',
      'apt:qml6-module-qtquick-window',
      'apt:qt6-wayland',
      'apt:speech-dispatcher',
      'apt:zenity',
      'task://package/monorepo-task/core-exec:ci.install-orca',
      'tool:electron',
      'tool:slint-viewer',
      'user-namespaces',
    ],
    reason: 'its tests start the accessibility registry, a private dbus-daemon, speech-dispatcher and Orca inside bubblewrap, load EGL, and host the windows Orca reads: a zenity dialog, a GTK 4 fixture in Python, a QML fixture, a Slint fixture in slint-viewer (which links libinput and libgbm) and an Electron window. The program and its tests need Orca 51 and Ubuntu has 50, so a task builds 51 with meson and the development packages listed; apt:orca stays for what Orca needs at run time',
  },
  {
    folder: 'package/search-shadow/cli',
    needs: ['tool:ripgrep',],
    reason: 'its tests hold its ripgrep flag lists against the installed ripgrep’s manual and a table measured on the version the lock names',
  },
  {
    folder: 'package/terminal/app',
    needs: ['tool:zig',],
    reason: 'its test task fetches the Ghostty inputs with zig and runs Cargo in a container it builds without zig',
  },
  {
    folder: 'package/wg/cli-quicker-exempt',
    needs: [
      'apt:bubblewrap',
      'user-namespaces',
    ],
    reason: 'its tests start the built program under bubblewrap',
  },
  {
    folder: 'package/zfs/request-to-openzfs-kernel-device',
    needs: [
      'crates:package/git-policy/cli.container-tests',
      'tool:cargo-shadow',
    ],
    reason: 'its test task builds the gate image through a task of package/git-policy/cli that runs cargo-shadow and builds package/git-policy/cli.container-tests offline',
  },
];
