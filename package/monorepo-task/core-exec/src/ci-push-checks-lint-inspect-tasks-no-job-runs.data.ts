/**
 The lint, inspection and other tasks no job runs, one group for each thing that keeps them out.

 The group that no job runs yet keeps a `needs` entry for each member saying what it would need to run in a job: its
 tools, and its time where a record gives one.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import type { TestTasksNoJobRuns, } from './ci-push-checks-test-tasks-no-job-runs.ts';

//region The tasks no job runs

/**
 The groups.
 */
export const TEST_TASKS_NO_JOB_RUNS_LINT_AND_INSPECT: readonly TestTasksNoJobRuns[] = [
  {
    reason: 'checks nothing: the package holds only dprint configuration and no TypeScript sources to lint',
    tasks: [
      '//package/config/dprint:lint',
    ],
  },
  {
    reason: 'no job runs it yet',
    tasks: [
      '//:lint.agents-rules',
      '//:lint.chromapm-cache-folder-names',
      '//:lint.dprint',
      '//:lint.forced-removal-record-amendments',
      '//:lint.oxlint',
      '//:lint.pnpm-overrides',
      '//:lint.skills',
      '//package/config/tofu:lint.tofu',
      '//package/git-policy/cli:lint.sidecar-compiles',
      '//package/git-policy/cli:lint.sidecar-locks',
      '//package/ide/app:inspect.find-reference',
      '//package/ide/app:inspect.layout-constraints',
      '//package/ide/app:inspect.search-accessibility',
      '//package/ide/app:lint.slint',
      '//package/linter/kotlin:lint',
      '//package/linter/kotlin:lint.detekt',
      '//package/music-player/desktop-app:lint.slint',
      '//package/terminal/app:lint.slint',
    ],
    needs: {
      '//:lint.agents-rules': 'Node',
      '//:lint.chromapm-cache-folder-names': 'Node and Git',
      '//:lint.dprint': 'dprint',
      '//:lint.forced-removal-record-amendments': 'Node',
      '//:lint.oxlint': 'Node, the pnpm install and the built Oxlint config',
      '//:lint.pnpm-overrides': 'Node and the pnpm install',
      '//:lint.skills': 'Node',
      '//package/config/tofu:lint.tofu': 'tofu',
      '//package/git-policy/cli:lint.sidecar-compiles': 'Cargo with the locked Rust toolchain and the sibling container-tests crate',
      '//package/git-policy/cli:lint.sidecar-locks': 'Cargo with the locked Rust toolchain and the sibling container-tests crate',
      '//package/ide/app:inspect.find-reference': 'agent-browser',
      '//package/ide/app:inspect.layout-constraints': 'slint-viewer',
      '//package/ide/app:inspect.search-accessibility': 'slint-viewer',
      '//package/ide/app:lint.slint': 'slint-viewer',
      '//package/linter/kotlin:lint': 'JDK and Gradle',
      '//package/linter/kotlin:lint.detekt': 'JDK and Gradle',
      '//package/music-player/desktop-app:lint.slint': 'slint-viewer',
      '//package/terminal/app:lint.slint': 'slint-viewer',
    },
  },
  {
    reason: 'runs the source navigator\'s bundle checks on a built release executable and runtime, and their window checks need the nested compositor on a Wayland session with a hardware Vulkan GPU',
    tasks: [
      '//package/ide/app:inspect.bundle',
      '//package/ide/app:inspect.bundle-guards',
    ],
  },
  {
    reason: 'builds the source navigator in a bounded Podman container and drives it or observes committed guards in the nested compositor, which needs Podman, the built debug executable and runtime, and a graphics card or desktop session',
    tasks: [
      '//package/ide/app:inspect.annotation-guards',
      '//package/ide/app:inspect.cadence',
      '//package/ide/app:inspect.find-guards',
      '//package/ide/app:inspect.idle-cost',
      '//package/ide/app:inspect.ignored-guards',
      '//package/ide/app:inspect.language-guards',
      '//package/ide/app:inspect.language-lifecycle-guards',
      '//package/ide/app:inspect.language-navigation-guards',
      '//package/ide/app:inspect.language-reap-rate',
      '//package/ide/app:inspect.log-stall',
      '//package/ide/app:inspect.native',
      '//package/ide/app:inspect.refresh-latency',
      '//package/ide/app:inspect.search-guards',
      '//package/ide/app:inspect.sidebar-guards',
      '//package/ide/app:inspect.source-guards',
      '//package/ide/app:inspect.theme-guards',
      '//package/ide/app:inspect.watch-guards',
      '//package/ide/app:inspect.watch-limit',
      '//package/ide/app:inspect.watch-scope',
    ],
  },
  {
    reason: 'runs the nested Wayland session\'s release binary in a nested compositor, which needs a graphics card or desktop session, and the slint-viewer, D-Bus or bwrap tools its checks use',
    tasks: [
      '//package/nested-wayland-session/cli:inspect.accent-color',
      '//package/nested-wayland-session/cli:inspect.cli',
      '//package/nested-wayland-session/cli:inspect.clipboard',
      '//package/nested-wayland-session/cli:inspect.color-scheme',
      '//package/nested-wayland-session/cli:inspect.headless',
      '//package/nested-wayland-session/cli:inspect.headless-gpu',
      '//package/nested-wayland-session/cli:inspect.input',
      '//package/nested-wayland-session/cli:inspect.launcher',
      '//package/nested-wayland-session/cli:inspect.notifications',
      '//package/nested-wayland-session/cli:inspect.plasma-host-contract',
      '//package/nested-wayland-session/cli:inspect.plasma-jobs',
      '//package/nested-wayland-session/cli:inspect.pointer-title',
      '//package/nested-wayland-session/cli:inspect.resize-callbacks',
      '//package/nested-wayland-session/cli:inspect.scale',
      '//package/nested-wayland-session/cli:inspect.stalled-parent',
    ],
  },
];

//endregion The tasks no job runs
