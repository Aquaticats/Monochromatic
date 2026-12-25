/**
 The test tasks no job runs, one group for each thing that keeps tasks out, and the test tasks a job runs without naming
 them.

 The quick job fails for a test task that no job runs and no group names, for a member of a group that a job runs or that
 names no test task any more, and for a program entry whose text is gone. The package tests job runs every test, check and
 verify task of a package that does no work with Cargo and no group names, so this file is where one is left out. A crate
 test task that the Rust tests check leaves out by name stands in `ci-push-checks-rust-tests-exemptions.data.ts` with its
 reason, and counts as listed.

 A member is a Pants address or a glob over addresses: `*` stands for any characters but `/`, and `{a,b}` for either.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import type {
  TestTaskRunAsAProgram,
  TestTasksNoJobRuns,
} from './ci-push-checks-test-tasks-no-job-runs.ts';

//region The tasks no job runs

/**
 The groups.
 */
export const TEST_TASKS_NO_JOB_RUNS: readonly TestTasksNoJobRuns[] = [
  {
    reason: 'starts its program in a Wayland compositor, which no job starts yet; the window tests of Rust crates are being added to the Rust tests job on the branch feat/monorepo-task-core-exec-push-checks-start-the-window-programs',
    tasks: [
      '//package/*/*:test.wayland',
      // Their own work is the unit tests, which the package tests job runs; they run test.wayland after them.
      '//package/electron-infra/app-counter:test',
      '//package/file-manager/variant-electron:test',
    ],
  },
  {
    reason: 'runs the end-to-end suites in the Playwright container, which no job does: the browser tests job runs browser test files alone, and the npm publish run starts this only for a package with end-to-end files, which none of its choices has',
    tasks: ['//:test.e2e',],
  },
  {
    reason: 'builds or runs a container image of its own, which no job does for it yet',
    tasks: [
      '//package/dependency-catalog/cli-tighten.matrix:test.matrix',
      '//package/forbidden-strings/cli:*container*',
      '//package/forbidden-strings/cli.fuzz:smoke.embedding.container',
      '//package/git-policy/cli:{test.download-control,test.git-image,test.service-manager,test.service-manager.install,native.test.container}',
      '//package/ide/app:test.{annotations,annotations-native,cli,find,fonts,ignored,language,minimap,native,native.stress,nextest-config,open,reader-lifecycle,search,syntax,tree,wrap}',
      '//package/linter/monochromatic-lint:test.{container,inferred-constants,layout.container,markdown,processors,processors.anchor-control,processors.slice,rust-style}',
      '//package/music-player/desktop-app:{test.alpine,test.container,test.release,test.windows-gnu,verify.container}',
      '//package/mutation-test/cli:test.integration',
      '//package/nested-wayland-session/cli:{test.all,test.cli.container,test.container,verify.container}',
      '//package/search-shadow/cli:test.container',
      '//package/terminal-recording/recorder:test.container',
      '//package/terminal/app:{test.container,verify.container}',
      '//package/upstream-fork/conf:test.container',
      '//package/vm-builder/cli:image.check',
    ],
  },
  {
    reason: 'checks the evidence folders that the container test tasks of its package write, so without them it has nothing to check',
    tasks: ['//package/forbidden-strings/cli:verify.evidence',],
  },
  {
    reason: 'a mutation campaign, which takes far longer than a push may; no schedule runs one yet',
    tasks: [
      '//package/*/*:mutation*',
      '//package/*/*:test.mutation*',
      '//package/git-policy/cli:native.mutation*',
    ],
  },
  {
    reason: 'a fuzz run with a time budget; no schedule runs it yet',
    tasks: [
      '//package/{css/core-edit.fuzz,jsonc-edit/core-ts.fuzz}:fuzz*',
      '//package/upstream-fork/*.fuzz:fuzz*',
      '//package/*/*.fuzz:smoke*',
      '//package/git-policy/cli.fuzz:test.planted',
      '//package/linter/monochromatic-lint.fuzz:test.planted',
    ],
  },
  {
    reason: 'spends money or needs a credential that no job holds',
    tasks: [
      '//package/llm/image-diff:test.live',
      '//package/mvm/cli:test.{gcloud,hetzner,ovh}',
      '//package/pi-plugin/openai-fast:verify.live',
      '//package/pi-plugin/rate-limit-fallback:verify.quota-deadline',
    ],
  },
  {
    reason: 'judges what the readers make of caches that Git ignores, which only a machine that has run the resolvers holds',
    tasks: ['//package/config/tofu:test.external-caches',],
  },
  {
    reason: 'asks a service outside the repository, so an outage there would turn a push red for no change of ours',
    tasks: [
      '//package/browserslist/core-rust:test.live',
      '//package/config/lfs-r2-worker:check.markdown-urls',
      '//package/config/tofu:test.*.network',
    ],
  },
  {
    reason: 'needs an attached Android device or an emulator, which no job has',
    tasks: ['//package/music-player/android-app:{test.instrumented,test.instrumented.device}',],
  },
  {
    reason: 'judges what is installed on a developer\'s machine (units, rules, plugins), which a hosted runner does not hold',
    tasks: [
      '//package/*/*:check.installed*',
      '//package/firewall/ivpn-ipv6-rule-repair:check',
      '//package/pi-plugin/openai-fast:verify.installed',
    ],
  },
  {
    reason: 'refuses to run where a system manager is reachable, which a hosted runner has: it wants a container without one, which no job gives it',
    tasks: ['//package/wg/cli-quicker:test.integration.watcher-readiness',],
  },
  {
    reason: 'changes real network devices and routes through sudo',
    tasks: [
      '//package/wg/cli-quicker:test.integration.{bypass,route}',
      '//package/wg/cli-quicker-exempt:test.functional*',
    ],
  },
  {
    reason: 'needs a graphics card, a sound server, a virtual machine or a desktop session',
    tasks: [
      '//package/codex-plugin/bash-limit:test.host',
      '//package/music-player/desktop-app:test.e2e',
      '//package/vmsync/cli:test.e2e',
      '//package/zfs/request-to-openzfs-kernel-device:{e2e,test.guest-ownership}',
    ],
  },
  {
    reason: 'drives a program that no job installs (Claude Code, or the odytty terminal)',
    tasks: [
      '//package/claude-code-plugin/source:verify.*',
      '//package/pi-plugin/ask-user-question:verify.terminal.run',
    ],
  },
  {
    reason: 'compiles the Git wrapper and drives it against real Git, ZFS pools or a rented machine; no job runs these, and the wrapper\'s unit tests run through its test.unit task',
    tasks: [
      '//package/git-policy/cli:{e2e.*,native.check,native.lock.check,native.test.*,native.rented.*,test.e2e.*}',
    ],
  },
  {
    reason: 'a Rust task beside the crate\'s test task: the Rust tests check runs one task for each crate, so nothing runs this one',
    tasks: [
      '//package/git-policy/cli.container-tests:test.release-bins',
      '//package/linter/monochromatic-lint:test.{host,layout,property,syntax-only}',
      '//package/mutation-test/cli-cargo-mutants:rust.test',
    ],
  },
  {
    reason: 'runs again what another task that is run already runs',
    tasks: [
      '//:test',
      // The browser tests job runs the browser test files through //:test.browser, in all three engines.
      '//:test.browser.{chromium,firefox,webkit}',
      '//package/test-harness/core:test.browser',
      '//:test.unit',
      '//package/*/*:test.debug',
      '//package/advisor/pi-plugin:verify.source-lint',
      '//package/cargo-shadow/cli:{test.archive,test.prepare-archive,test.replay}',
      '//package/config/tofu:test',
      '//package/intellij-plugin/islands-black:test',
      '//package/monorepo-task/core-exec:test',
      '//package/music-player/android-app:{test.file-details,test.heading}',
      // The unit test runner takes the one test file this target runs.
      '//package/ssg/aquati.cat:test.cloudfront-function',
    ],
  },
  {
    reason: 'runs only what its arguments select, so a job has nothing to give it',
    tasks: [
      '//package/{cargo-shadow/cli,chromapm/cli,pnpm-shadow/cli}:test.filter',
      '//package/git-policy/*:test.selected',
      '//package/mutation-test/cli-cargo-mutants:rust.test.selected',
    ],
  },
  {
    reason: 'writes the conformance fixtures and asserts nothing',
    tasks: ['//package/browserslist/core-rust:conformance.regenerate',],
  },
  {
    reason: 'a check made by hand before a release: it downloads a build\'s whole dependency set, or needs a binary built on a Mac',
    tasks: [
      '//package/linter/kotlin:verify.{central,publication.consumer}',
      '//package/music-player/desktop-app:verify.signing',
    ],
  },
];

//endregion The tasks no job runs

//region The tasks a job runs as a program

/**
 The workflow that publishes the site.
 */
const SITE_PUBLISH = '.github/workflows/site-publish.yml';

/**
 The program of the drift checks of the quick job.
 */
const DRIFT_CHECKS_PROGRAM = 'package/monorepo-task/core-exec/src/ci-push-checks-drift-check-logic.ts';

/**
 Each task a job runs without naming it.
 */
export const TEST_TASKS_RUN_AS_A_PROGRAM: readonly TestTaskRunAsAProgram[] = [
  {
    task: '//:check.files',
    file: DRIFT_CHECKS_PROGRAM,
    text: 'name: \'committed-file-outputs\'',
  },
  {
    task: '//:chromapm.lock.check',
    file: DRIFT_CHECKS_PROGRAM,
    text: 'name: \'toolchain-plan-and-lock\'',
  },
  {
    task: '//package/async-prompt/cli:test.speed',
    file: '.github/workflows/async-prompt-speed.yml',
    text: '--test how_fast_a_prompt_is',
  },
  {
    task: '//package/ssg/aquati.cat:publish.verify',
    file: SITE_PUBLISH,
    text: 'package/ssg/aquati.cat/publish/verify-task.ts',
  },
  {
    task: '//package/ssg/aquati.cat:test.sweep',
    file: SITE_PUBLISH,
    text: 'package/ssg/aquati.cat/sweep/run-the-sweep-over-a-build.ts',
  },
  {
    task: '//package/ssg/aquati.cat:test.sweep.control',
    file: SITE_PUBLISH,
    text: 'package/ssg/aquati.cat/sweep/run-the-control-of-the-sweep.ts',
  },
];

//endregion The tasks a job runs as a program
