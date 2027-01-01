/**
 What a package's tests need of the runner before they start, one line for each package with its reason, and the packages
 the check does not build the way their own `build` target would.

 A need is one of:

 - `user-manager`: a lingering systemd user manager for the job's account
 - `user-namespaces`: unprivileged user namespaces, which Ubuntu's AppArmor setting restricts
 - `system-node`: the job's Node linked into `/usr/bin`, for programs started under a `PATH` of the system folders alone
 - `own-control-group`: a cgroup of the process's own rather than the root group, which a Namespace machine puts every
   process in
 - `hwmon`: the hardware monitoring sysfs folder `/sys/class/hwmon`
 - `mount-proc`: a fresh `/proc` mount in a PID namespace of its own
 - `podman`: Podman and the privileged container feature its container tasks need
 - `jar`: a JDK's `jar` on `PATH`, which GitHub's image carries and the Namespace image lacks
 - `android-sdk`: the Android SDK's tools, which GitHub's image carries and the Namespace image lacks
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
 The packages that need something of the runner.
 */
export const PACKAGE_TEST_RUNNER_NEEDS: readonly PackageRunnerNeed[] = [
  {
    folder: 'package/agent-wall/cli',
    needs: ['podman',],
    reason: 'its test.image and lint.clippy tasks build and run a Podman container of the package',
  },
  {
    folder: 'package/claude-cpu-cap/daemon',
    needs: ['hwmon',],
    reason: 'its install test starts the built watcher, which lists /sys/class/hwmon and fails when the folder is missing',
  },
  {
    folder: 'package/compose-from-slint/cli.conformance',
    needs: [
      'android-sdk',
      'apt:dbus',
      'apt:fonts-dejavu-core',
      'apt:libdrm-dev',
      'apt:libegl-mesa0',
      'apt:libegl1',
      'apt:libgbm1',
      'apt:libgl1-mesa-dri',
      'apt:libgles2',
      'apt:libinput10',
      'apt:libwayland-dev',
      'apt:libxkbcommon-dev',
      'apt:libxkbcommon0',
      'jar',
      'tool:nested-wayland-session',
      'tool:slint-viewer',
    ],
    reason: 'its test.unit draws the Compose side through the music player\'s Gradle wrapper, which needs the Android SDK and a JDK\'s jar, and the Slint side in a headless software monochromatic-nested-wayland-session with slint-viewer, which links Mesa\'s EGL and GL, libgbm1, libinput10 and libxkbcommon0',
  },
  {
    folder: 'package/config/pnpr',
    needs: ['apt:pandoc',],
    reason: 'its check:docs task renders the README with pandoc',
  },
  {
    folder: 'package/config/sudo-request-notice',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its tests start bash, fish, zsh and pwsh to read the notice command as each shell would',
  },
  {
    folder: 'package/config/tofu',
    needs: ['tool:tofu',],
    reason: 'its lint.tofu task checks the OpenTofu configuration with tofu, which its tests do not run',
  },
  {
    folder: 'package/mvm/cli',
    needs: [
      'own-control-group',
      'tool:bun',
      'tool:pwsh',
    ],
    reason: 'its libvirt placement tests read `/proc/<pid>/cgroup` and refuse a listener whose control group is the root group `/`, which is the group every process stands in on a Namespace machine, its Windows recipe tests run a function of the recipe in pwsh, and its Windows machine tests run the ssh stand-in under bun, which starts it about five times faster than node',
  },
  {
    folder: 'package/monorepo-task/core-exec',
    needs: [
      'tool:dprint',
      'rust:rustfmt',
      'jar',
      'scanner',
      'task://package/terminal-recording/recorder:build',
    ],
    reason: 'its tests format with dprint and the locked rustfmt, make an archive with the JDK\'s jar, drive the released scanner, and judge the built command of terminal-recorder',
  },
  {
    folder: 'package/gradle/switch-library-sites',
    needs: ['jar',],
    reason: 'its tests run the Android app and Kotlin linter Gradle wrappers, which need a JDK\'s java, javac and jar',
  },
  {
    folder: 'package/gradle/write-library-checksums',
    needs: ['jar',],
    reason: 'its tests run Gradle, which needs a JDK\'s java and jar',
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
      'lfs:package/music-player/design/_ds/**,package/music-player/design/candidates/_ds/**,package/music-player/design/questions/evidence/command-md3-baseline-header-comparison.png,package/music-player/design/questions/render/command-md3-*.png,package/music-player/design/questions/render/search-cover-*.png,package/music-player/design/questions/render/search-e2-complete-*.png,package/music-player/design/questions/render/search-floating-inner-results-light-s200.png,package/music-player/design/questions/render/search-selected-*.png,package/music-player/design/questions/evidence/cover-picker-revisit-*,package/music-player/design/questions/evidence/feedback-overlay-*,package/music-player/design/questions/evidence/first-run-access-*,package/music-player/design/questions/evidence/scan-indicator-*,package/music-player/design/questions/evidence/search-filename-actual-*,package/music-player/design/questions/evidence/search-filename-comparison-*,package/music-player/design/questions/evidence/settings-pane-*,package/music-player/design/questions/evidence/template-editor-*,package/music-player/design/questions/evidence/track-menu-*,package/music-player/design/questions/evidence/gboard-*,package/music-player/design/questions/render/cover-round-cover-dark-*.png,package/music-player/design/questions/render/cover-round-cover-picker-p*.png,package/music-player/design/questions/render/fold-search-*.png,package/music-player/design/questions/render/search-rank-accent-review-*.png,package/music-player/design/questions/render/search-status-*.png,package/music-player/design/questions/render/search-word-*.png',
    ],
    reason: 'its page tests and lint tasks read screenshots with ImageMagick\'s magick, its lint task about the on-screen keyboard asks fontconfig\'s fc-match for fonts, its render test opens the offline pages with agent-browser, whose Chrome sandbox needs a user namespace, and proves that their fonts load, and its checks of the question pages read captures; the repository keeps the fonts and captures in Git LFS: the patterns name the captures a trace of those tests and lint tasks saw them open',
  },
  {
    folder: 'package/music-player/readme-gallery',
    needs: ['tool:monochromatic-lint',],
    reason: 'its tests wrap a caption document with monochromatic-lint',
  },
  {
    folder: 'package/pi-plugin/bash-poke',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its tests start bash, fish, zsh and pwsh',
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
      'apt:fish',
      'apt:zsh',
      'tool:age',
      'tool:pwsh',
      'tool:sops',
      'env:PI_SUBAGENT_GIT_WRAPPER_ABSENT_ACKNOWLEDGED=1',
    ],
    reason: 'its tests ask the user manager about the units and scopes a run starts, give a run a mount namespace of its own, start stand-ins with `#!/usr/bin/env node` under a PATH of the system folders, start a container of an image no test pulls, start fish, zsh and pwsh to check start-file values, and its test target runs age and sops; one test of one file needs this repository\'s git wrapper as the git on PATH, which a hosted runner\'s is not, and the variable states that, so that the test is skipped and counted as skipped',
  },
  {
    folder: 'package/pnpm-override/shim-proper-lockfile',
    needs: [
      'user-namespaces',
      'mount-proc',
    ],
    reason: 'its tests start a lock holder in a PID namespace of its own with unshare and mount a proc filesystem in it',
  },
  {
    folder: 'package/terminal-recording/readme-images',
    needs: ['podman',],
    reason: 'its test.unit task builds and runs the asg container image with Podman',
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
    folder: 'package/search-fetch/core',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:age',
      'tool:pwsh',
      'tool:sops',
    ],
    reason: 'its tests read and write a sops-encrypted configuration and start bash, zsh, fish and pwsh to check the migrated start files',
  },
  {
    folder: 'package/shell-argument/core',
    needs: [
      'apt:fish',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its tests start bash, fish, zsh and pwsh to check the quoting of each shell',
  },
  {
    folder: 'package/wg/cli-quicker',
    needs: [
      'task://package/logger/core:build',
      'user-namespaces',
      'apt:fish',
      'apt:wireguard-tools',
      'apt:zsh',
      'tool:pwsh',
    ],
    reason: 'its start notice test starts a child that imports the built logger by a URL no scan of imports sees, its integration tests make user and network namespaces of their own and run wg in them, and its shell quoting and teardown tests start bash, fish, zsh and pwsh',
  },
  {
    folder: 'package/ssg/aquati.cat',
    needs: [
      'lfs:package/ssg/aquati.cat/fonts-source/inter.woff2,package/ssg/aquati.cat/public/*.woff2',
      'tool:caddy',
    ],
    reason: 'its font test cuts the full Inter font down and reads the fonts the site ships, which the repository keeps in Git LFS, and its test:caddy-block task serves the checked-in site block with the locked caddy',
  },
  {
    folder: 'package/typeface/aquaticat',
    needs: ['tool:uv',],
    reason: 'its build target runs uv to build the fonts its tests convert',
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
