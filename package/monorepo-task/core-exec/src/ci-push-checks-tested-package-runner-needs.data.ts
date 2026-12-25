/**
 What a package's tests need of the runner before they start, one line for each package with its reason, and the packages
 the check does not build the way their own `build` target would.

 A need is one of:

 - `user-manager`: a lingering systemd user manager for the job's account
 - `user-namespaces`: unprivileged user namespaces, which Ubuntu's AppArmor setting restricts
 - `history`: the repository's whole history and a local `main` branch
 - `system-node`: the job's Node linked into `/usr/bin`, for programs started under a `PATH` of the system folders alone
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

import type { PackageOwnBuild, } from './ci-push-checks-package-tests-builds.ts';
import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';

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
      'history',
      'tool:dprint',
      'rust:rustfmt',
      'task://package/forbidden-strings/cli:build',
      'task://package/terminal-recording/recorder:build',
    ],
    reason: 'its tests replay past commits of main, format with dprint and the locked rustfmt, run the built scanner, and judge the built command of terminal-recorder',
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
      'lfs:package/music-player/design/questions/evidence/command-md3-baseline-header-comparison.png,package/music-player/design/questions/render/command-md3-*.png,package/music-player/design/questions/render/search-cover-viewport-refinement-s200.png,package/music-player/design/questions/render/search-e2-complete-*.png,package/music-player/design/questions/render/search-floating-inner-results-light-s200.png,package/music-player/design/questions/render/search-selected-*.png',
    ],
    reason: 'its checks of the selected question page, the command questionnaire and the crease floor question read captures, which the repository keeps in Git LFS',
  },
  {
    folder: 'package/music-player/readme-gallery',
    needs: ['tool:monochromatic-lint',],
    reason: 'its tests wrap a caption document with monochromatic-lint',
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
    needs: ['task://package/logger/core:build',],
    reason: 'its start notice test starts a child that imports the built logger by a URL no scan of imports sees',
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
