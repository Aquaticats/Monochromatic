/**
 What a package's tests need of the runner before they start, one line for each package with its reason, and the packages
 the check does not build the way their own `build` target would.

 A need is one of:

 - `user-manager`: a lingering systemd user manager for the job's account
 - `user-namespaces`: unprivileged user namespaces, which Ubuntu's AppArmor setting restricts
 - `system-node`: the job's Node linked into `/usr/bin`, for programs started under a `PATH` of the system folders alone
 - `scanner`: the released `forbidden-strings` scanner installed on `PATH` for the package's tests
 - `tool:<name>`: a tool `.github/actions/repo-tools-setup` installs
 - `rust`: the locked Rust toolchain
 - `rust:<component>`: that toolchain with the component added
 - `apt:<package>`: an Ubuntu package
 - `task:<address>`: a Pants task run before the package's tests
 - `image:<reference>`: a container image pulled with Podman before the package's tests; a registry's refusal is the
   package's red, not a skip
 - `lfs:<include patterns>`: the Git LFS files the comma-separated patterns name, fetched before the package's tests;
   the job's checkout holds only their pointers
 - `env:<name>=<value>`: a variable in the environment of the package's own tests, and of nothing else the job runs

 Each entry rests on a line a run of the check printed without it, the first being run 51682254846.

 @module
 */

import type {
  PackageOwnBuild,
  PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';

/**
 What the window test of an Electron package needs: the compositor it starts is built from
 `package/nested-wayland-session/cli`, which links libwayland, libxkbcommon and libdrm, and runs headless with a private
 dbus-daemon, Mesa's software EGL and a font; Electron opens its sandbox in a user namespace. The Ubuntu packages are the
 ones the window tests of the Rust programs install for the same compositor.
 */
const ELECTRON_WINDOW_TEST_NEEDS: readonly string[] = [
  'apt:dbus',
  'apt:fonts-dejavu-core',
  'apt:libdrm-dev',
  'apt:libegl-mesa0',
  'apt:libegl1',
  'apt:libgl1-mesa-dri',
  'apt:libgles2',
  'apt:libwayland-dev',
  'apt:libxkbcommon-dev',
  'rust',
  'tool:electron',
  'user-namespaces',
];

/**
 The packages that need something of the runner.
 */
export const PACKAGE_TEST_RUNNER_NEEDS: readonly PackageRunnerNeed[] = [
  {
    folder: 'package/config/pnpr',
    needs: ['apt:pandoc',],
    reason: 'its check:docs task renders the README with pandoc',
  },
  {
    folder: 'package/config/tofu',
    needs: ['tool:tofu',],
    reason: 'its lint.tofu task checks the OpenTofu configuration with tofu, which its tests do not run',
  },
  {
    folder: 'package/electron-infra/app-counter',
    needs: ELECTRON_WINDOW_TEST_NEEDS,
    reason: 'its window test builds the nested compositor and runs the counter app in it',
  },
  {
    folder: 'package/file-manager/variant-electron',
    needs: ELECTRON_WINDOW_TEST_NEEDS,
    reason: 'its window test builds the nested compositor and runs the file manager in it',
  },
  {
    folder: 'package/monorepo-task/core-exec',
    needs: [
      'tool:dprint',
      'rust:rustfmt',
      'scanner',
      'task://package/terminal-recording/recorder:build',
    ],
    reason: 'its tests format with dprint and the locked rustfmt, drive the released scanner, and judge the built command of terminal-recorder',
  },
  {
    folder: 'package/music-player/desktop-e2e',
    needs: [
      'apt:imagemagick',
      'tool:nested-wayland-session',
    ],
    reason: 'its image tests make and read a PNG with ImageMagick\'s magick, and one test looks for the locked compositor on PATH without starting it',
  },
  {
    folder: 'package/music-player/design',
    needs: [
      'apt:fontconfig',
      'apt:imagemagick',
      'tool:agent-browser',
      'user-namespaces',
      'lfs:package/music-player/design/questions/evidence/command-md3-baseline-header-comparison.png,package/music-player/design/questions/render/command-md3-*.png,package/music-player/design/questions/render/search-cover-*.png,package/music-player/design/questions/render/search-e2-complete-*.png,package/music-player/design/questions/render/search-floating-inner-results-light-s200.png,package/music-player/design/questions/render/search-selected-*.png,package/music-player/design/questions/evidence/cover-picker-revisit-*,package/music-player/design/questions/evidence/feedback-overlay-*,package/music-player/design/questions/evidence/first-run-access-*,package/music-player/design/questions/evidence/scan-indicator-*,package/music-player/design/questions/evidence/search-filename-actual-*,package/music-player/design/questions/evidence/search-filename-comparison-*,package/music-player/design/questions/evidence/settings-pane-*,package/music-player/design/questions/evidence/template-editor-*,package/music-player/design/questions/evidence/track-menu-*,package/music-player/design/questions/evidence/gboard-*,package/music-player/design/questions/render/cover-round-cover-dark-*.png,package/music-player/design/questions/render/cover-round-cover-picker-p*.png,package/music-player/design/questions/render/fold-search-*.png,package/music-player/design/questions/render/search-rank-accent-review-*.png,package/music-player/design/questions/render/search-status-*.png,package/music-player/design/questions/render/search-word-*.png',
    ],
    reason: 'its page tests and lint tasks read screenshots with ImageMagick\'s magick, its lint task about the on-screen keyboard asks fontconfig\'s fc-match for fonts, its render test opens the offline pages with agent-browser, whose Chrome sandbox needs a user namespace, and its checks of the question pages read captures, which the repository keeps in Git LFS: the patterns name the captures a trace of those tests and lint tasks saw them open',
  },
  {
    folder: 'package/music-player/readme-gallery',
    needs: ['tool:monochromatic-lint',],
    reason: 'its tests wrap a caption document with monochromatic-lint',
  },
  {
    folder: 'package/plasma/systemtray-two-rows',
    needs: [
      'apt:qml-qt6',
      'apt:qml6-module-qtqml-workerscript',
      'apt:qml6-module-qtquick',
      'apt:qml6-module-qtquick-window',
    ],
    reason: 'its speed test loads the helper QML in an offscreen Qt QML runtime with stand-in Plasma modules',
  },
  {
    folder: 'package/pi-shared/subagent-driver',
    needs: [
      'user-manager',
      'user-namespaces',
      'system-node',
      'image:docker.io/library/node:26-slim',
      'tool:age',
      'tool:sops',
      'env:PI_SUBAGENT_GIT_WRAPPER_ABSENT_ACKNOWLEDGED=1',
    ],
    reason: 'its tests ask the user manager about the units and scopes a run starts, give a run a mount namespace of its own, start stand-ins with `#!/usr/bin/env node` under a PATH of the system folders, start a container of an image no test pulls, and its test target runs age and sops; one test of one file needs this repository\'s git wrapper as the git on PATH, which a hosted runner\'s is not, and the variable states that, so that the test is skipped and counted as skipped',
  },
  {
    folder: 'package/pnpm-override/shim-proper-lockfile',
    needs: ['user-namespaces',],
    reason: 'its tests start a lock holder in a PID namespace of its own with unshare',
  },
  {
    folder: 'package/rgffplay/cli',
    needs: [
      'apt:ffmpeg',
      'apt:ripgrep',
      'apt:xdg-user-dirs',
    ],
    reason: 'its test target runs ffplay, rg and xdg-user-dir',
  },
  {
    folder: 'package/runtime-error/bun',
    needs: ['tool:bun',],
    reason: 'its test target runs bun',
  },
  {
    folder: 'package/search-fetch/core',
    needs: [
      'tool:age',
      'tool:sops',
    ],
    reason: 'its tests read and write a sops-encrypted configuration',
  },
  {
    folder: 'package/wg/cli-quicker',
    needs: [
      'task://package/logger/core:build',
      'user-namespaces',
      'apt:wireguard-tools',
    ],
    reason: 'its start notice test starts a child that imports the built logger by a URL no scan of imports sees, and its integration tests make user and network namespaces of their own and run wg in them',
  },
  {
    folder: 'package/ssg/aquati.cat',
    needs: ['tool:caddy',],
    reason: 'its test:caddy-block task serves the checked-in site block with the locked caddy',
  },
  {
    folder: 'package/typeface/aquaticat',
    needs: ['tool:uv',],
    reason: 'its build target runs uv to build the fonts its tests convert',
  },
  {
    folder: 'package/vmsync/cli',
    needs: ['apt:qemu-utils',],
    reason: 'its tests make disk images with qemu-img',
  },
];

/**
 The packages whose own `build` target the check does not run before their tests. Every other package that declares one is
 built by it first, as its `buildAndTest` target does.
 */
export const PACKAGE_TEST_OWN_BUILDS: readonly PackageOwnBuild[] = [
  {
    folder: 'package/music-player/design',
    build: 'none',
    reason: 'its build target writes the selected question page again, and its test target checks the page as committed',
  },
  {
    folder: 'package/ssg/aquati.cat',
    build: 'build.js',
    reason: 'its build target renders the whole site and asks GitHub for commit history, which needs a token',
  },
  {
    folder: 'package/config/pnpr',
    build: 'build.js',
    reason: 'its build target also builds a container image, which its unit tests do not read',
  },
];
