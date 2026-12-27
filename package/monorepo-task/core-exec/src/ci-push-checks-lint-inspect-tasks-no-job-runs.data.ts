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
    reason: 'sweeps the whole tree when a rule changes, where the Oxlint job lints each package a push changed; it alone reads the TypeScript of the root, .changeset/changelog.ts, .pnpmfile.mjs and oxlint.config.ts',
    tasks: [
      '//:lint.oxlint',
    ],
  },
  {
    reason: 'no job runs it yet',
    tasks: [
      '//package/ide/app:inspect.find-reference',
      '//package/ide/app:inspect.layout-constraints',
      '//package/ide/app:inspect.search-accessibility',
      '//package/linter/kotlin:lint',
    ],
    needs: {
      '//package/ide/app:inspect.find-reference': 'agent-browser',
      '//package/ide/app:inspect.layout-constraints': 'slint-viewer',
      '//package/ide/app:inspect.search-accessibility': 'slint-viewer',
      '//package/linter/kotlin:lint': 'JDK and Gradle',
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
    reason: 'needs a graphics card: inspect.headless checks the dmabuf v4 path and client dmabuf buffers, and inspect.headless-gpu runs a session on every render node and expects auto to keep a GPU default on a host that has one',
    tasks: [
      '//package/nested-wayland-session/cli:inspect.headless',
      '//package/nested-wayland-session/cli:inspect.headless-gpu',
    ],
  },
  {
    reason: 'waits in vain on a Namespace machine for the first configure in the client\'s protocol log, in run 52025319159, where GitHub\'s machine shows it; ci/nested-wayland-session-cli-why-the-resize-inspection-sees-no-configure looks for the cause',
    tasks: [
      '//package/nested-wayland-session/cli:inspect.resize-callbacks',
    ],
  },
  {
    reason: 'needs a running Plasma session to compare the fake services with the live host\'s D-Bus interfaces; it skips when the host session bus has no org.kde.kuiserver owner, and tests/fake_services/contract.rs compares the same interfaces with Plasma 6.7.5\'s XML fixtures on every push',
    tasks: [
      '//package/nested-wayland-session/cli:inspect.plasma-host-contract',
    ],
  },
];

//endregion The tasks no job runs
