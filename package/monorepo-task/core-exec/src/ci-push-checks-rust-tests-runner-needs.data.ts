/**
 What a crate's tests need of the runner beyond the Ubuntu packages its compile needs, which `rust-ubuntu-packages.ts`
 holds, one line for each crate with its reason.

 A need is `user-manager`, a lingering systemd user manager for the job's account, `tool:<name>`, a tool the
 repository-tools step installs from `chromapm.lock.json`, `apt:<package>`, an Ubuntu package, `task:<address>`, a
 Pants task the step runs before the crate's tests, `firefox`, Mozilla's Firefox package when `PATH` has none,
 `git:<release>`, a Git at least that new with the page of its hooks, installed when the runner's own is older,
 `crates:<folder>`, another crate whose locked dependencies the step fetches because a task the tests start builds it
 offline, `crates-without-lock:<folder>`, a fixture manifest with no tracked `Cargo.lock` whose dependencies the step
 fetches for a test that resolves it offline, or `runs-alone`, that its tests run while no other crate's tests run. A
 crate is also tested again when a tool it names moves in the lock.

 A crate with a window test also needs what `WINDOW_TEST_NEEDS` names, because its test starts the built program in the
 nested compositor.

 @module
 */

import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';

/**
 What every window test needs beyond its crate's compile: the libraries the nested compositor
 (`package/nested-wayland-session/cli`) is built with, Mesa's EGL and OpenGL ES with its software rasterizer, which draws
 on a runner that has no graphics card, `dbus-daemon` for the session bus and a font.
 */
const WINDOW_TEST_NEEDS: readonly string[] = [
  'apt:dbus',
  'apt:fonts-dejavu-core',
  'apt:libdrm-dev',
  'apt:libegl-mesa0',
  'apt:libegl1',
  'apt:libgl1-mesa-dri',
  'apt:libgles2',
  'apt:libwayland-dev',
  'apt:libxkbcommon-dev',
];

/**
 Why a crate with a window test needs `WINDOW_TEST_NEEDS`.
 */
const WINDOW_TEST_REASON = 'its window test starts the built program in the nested compositor';

/**
 The need that says a crate's tests start Firefox, which the preparing step installs when `PATH` has none.
 */
export const FIREFOX_NEED = 'firefox';

/**
 The start of a need that names the oldest Git a crate's tests can be compared with, such as `git:2.56.0`.
 */
export const GIT_NEED_MARK = 'git:';

/**
 The crates that need something of the runner.
 */
export const CRATE_TEST_RUNNER_NEEDS: readonly PackageRunnerNeed[] = [
  {
    folder: 'package/async-prompt/cli',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its tests start fish, zsh and pwsh',
  },
  {
    folder: 'package/before-enter/cli',
    needs: [
      'apt:dbus',
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its tests start fish, zsh, pwsh and a private dbus-daemon',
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
    folder: 'package/browser-selector/desktop-app',
    needs: [
      ...WINDOW_TEST_NEEDS,
      'apt:at-spi2-core',
      'apt:fontconfig',
      'apt:kwin-wayland',
      'apt:libgbm1',
      'apt:libinput10',
      'apt:strace',
      'tool:slint-viewer',
    ],
    reason: 'its window tests start the built program in the nested compositor and read the text of its window through the accessibility registry, those about a slow file delay one system call of the server with strace, and its link speed test runs the picker and the smallest Slint window (slint-viewer) in a hidden KWin',
  },
  {
    folder: 'package/chromapm/cli',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its tests start bash, fish, pwsh and zsh with the shell hooks it writes',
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
      'apt:strace',
      'task://package/nested-wayland-session/cli:build.debug',
    ],
    reason: 'its tests run under the notification recorder, a program of package/nested-wayland-session/cli that starts a dbus-daemon and that its test task does not build, and its disk work test counts one plain check start under strace',
  },
  {
    folder: 'package/file-enforcer/core-rust',
    needs: ['apt:fish',],
    reason: 'its tests start fish',
  },
  {
    folder: 'package/folder-variables/cli',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its tests type into fish, zsh and pwsh',
  },
  {
    folder: 'package/fs-id/cli',
    needs: ['apt:strace',],
    reason: 'its disk work test counts one plain question of the program under strace',
  },
  {
    folder: 'package/git-policy/cli.container-tests',
    needs: ['apt:strace',],
    reason: 'its wrapper speed test counts a Git command through the wrapper and through real Git under strace',
  },
  {
    folder: 'package/fy/cli-rust',
    needs: [
      'crates:package/fs-id/core-rust',
      'crates-without-lock:package/fy/cli-rust/tests/runner-registry-prefetch',
    ],
    reason: 'its tests resolve disposable crates offline with the registry crates its fixture manifest names, and call the fs-id crate whose locked dependencies they build',
  },
  {
    folder: 'package/git-policy/cli',
    needs: [
      'apt:git-lfs',
      'apt:strace',
      // The oldest Git the wrapper runs with, MINIMUM_GIT_VERSION in its git_version.rs.
      'git:2.56.0',
      'user-namespaces',
    ],
    reason: 'its upload controls prove against git-lfs, its fault controls run under strace, its private-namespace tests re-execute under unshare, and many of its tests compare it with Git',
  },
  {
    folder: 'package/ide/app',
    needs: [
      ...WINDOW_TEST_NEEDS,
      'apt:fonts-noto-cjk',
      'apt:fonts-noto-core',
      'apt:fonts-noto-extra',
      'apt:libgbm1',
      'apt:libinput10',
      'apt:libvulkan1',
      'apt:mesa-vulkan-drivers',
      'tool:agent-browser',
      'tool:cargo-about',
      'tool:ripgrep',
      'tool:slint-viewer',
      'user-namespaces',
    ],
    reason: 'its tests and window test build the source navigator on the runner, where the notices task runs cargo-about, the tests search through ripgrep, and its program tests and window test draw through Mesa\'s llvmpipe CPU Vulkan adapter, the window test timing its first picture against an empty Slint window run by slint-viewer; its inspections check Slint layout constraints and accessible roles with slint-viewer, and its find-reference inspection drives agent-browser, whose Chrome sandbox needs a user namespace',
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
    folder: 'package/music-player/desktop-app',
    needs: [
      ...WINDOW_TEST_NEEDS,
      'apt:fontconfig',
      'apt:fonts-noto-cjk',
      'apt:kwin-wayland',
      'apt:libgbm1',
      'apt:libinput10',
    ],
    reason: 'its window tests start the built player in a hidden KWin session, one at a 150 percent display scale and one that checks a copied song name through the session helper\'s ext data-control clipboard reader, and its list tests draw Japanese names, which the font it brings does not hold',
  },
  {
    folder: 'package/nested-wayland-session/cli',
    needs: [
      'apt:at-spi2-core',
      'apt:bubblewrap',
      'apt:dbus',
      'apt:fcitx5',
      'apt:fcitx5-chinese-addons',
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
      'apt:wl-clipboard',
      'apt:zenity',
      FIREFOX_NEED,
      'runs-alone',
      'task://package/monorepo-task/core-exec:ci.install-orca',
      'tool:electron',
      'tool:slint-viewer',
      'user-namespaces',
    ],
    reason: 'its tests start the accessibility registry, a private dbus-daemon, speech-dispatcher, Firefox and Orca inside bubblewrap, load EGL, and host the windows Orca reads: a zenity dialog, a GTK 4 fixture in Python, a QML fixture, a Slint fixture in slint-viewer (which links libinput and libgbm) and an Electron window. Its tests of typing Chinese start fcitx with Pinyin and Shuangpin. Its inspections drive wl-copy and wl-paste too. The Firefox browser test needs Mozilla\'s Firefox package where PATH has none, because Ubuntu\'s firefox package is the snap and a Namespace container has no snapd. The program and its tests need Orca 51 and Ubuntu has 50, so a task builds 51 with meson and the development packages listed; apt:orca stays for what Orca needs at run time. It runs alone because beside other crates its Orca test of a Slint window heard nothing within 30 s (run 51985617526)',
  },
  {
    folder: 'package/pnpm-shadow/cli',
    needs: ['apt:strace',],
    reason: 'its disk work test counts one plain pnpm start under strace',
  },
  {
    folder: 'package/nearest-vectors/core-rust',
    needs: ['runs-alone',],
    reason: 'its search speed test compares wall-clock times, and beside other crates one of its two controls took 10.2 ms in each of its turns where the other took 1.7, so the comparison said nothing (run 51992088245)',
  },
  {
    folder: 'package/podman-shadow/cli',
    needs: [
      'apt:catatonit',
      'runs-alone',
      'user-namespaces',
    ],
    reason: 'its tests of the note of a pause process start catatonit, the program Podman runs as one, its tests of a folder that Podman cannot see mount one inside a user namespace of their own, its automatic cleaning test starts one bounded container with its own systemd user manager from the CachyOS image it chooses for the processor and lets Podman fetch, and its cleanup speed test compares the processor time of one pass with that of a program that does nothing, which took 8 ms alone (run 51989568214) and 34 beside other crates (run 51992088245), over its bound',
  },
  {
    folder: 'package/putting-a-hook-into-every-shell/core-rust',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its tests start fish, bash, zsh and pwsh with the start lines it writes',
  },
  {
    folder: 'package/reading-a-shells-screen/core-rust',
    needs: [],
    reason: 'its tests start bash on a pseudo-terminal and read its screen',
  },
  {
    folder: 'package/search-shadow/cli',
    needs: ['tool:ripgrep',],
    reason: 'its tests hold its ripgrep flag lists against the installed ripgrep’s manual and a table measured on the version the lock names',
  },
  {
    folder: 'package/secret-store/cli',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
      'user-namespaces',
    ],
    reason: 'its tests start fish, zsh and pwsh, and tests that stand for a container start unshare with a user namespace',
  },
  {
    folder: 'package/show-in-file-manager/core-rust',
    needs: ['apt:dbus',],
    reason: 'its tests start a private dbus-daemon',
  },
  {
    folder: 'package/nested-wayland-session/starting-a-program-in-a-test-rust',
    needs: [...WINDOW_TEST_NEEDS,],
    reason: WINDOW_TEST_REASON,
  },
  {
    folder: 'package/system-monitor/app',
    needs: [
      ...WINDOW_TEST_NEEDS,
      'apt:libvulkan1',
      'apt:mesa-vulkan-drivers',
    ],
    reason: 'its window test starts the built program in the nested compositor, and the program draws with Vulkan alone, for which Mesa has a software driver',
  },
  {
    folder: 'package/waits-logs-and-checksums/core-rust',
    needs: [
      'apt:fish',
      'apt:ksh',
      'apt:zsh',
      // The oldest Git the wrapper runs with, MINIMUM_GIT_VERSION in its git_version.rs.
      'git:2.56.0',
      'tool:pwsh',
      'user-namespaces',
    ],
    reason: 'its printed-word control reads bash, zsh, ksh, fish and pwsh, its hook controls read configured hooks and `git hook list`, and its private-namespace tests re-execute under unshare',
  },
  {
    folder: 'package/wg/cli-quicker-exempt',
    needs: [
      'apt:bubblewrap',
      'user-namespaces',
    ],
    reason: 'its tests start the built program under bubblewrap',
  },
];
