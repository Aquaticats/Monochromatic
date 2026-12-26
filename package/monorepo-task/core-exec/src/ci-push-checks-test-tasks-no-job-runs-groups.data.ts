/**
 The test, lint and inspection tasks no job runs, one group for each thing that keeps tasks out.

 The quick job fails for a task that no job runs and no group names, for a member of a group that a job runs or that names
 no task any more, and for a program entry whose text is gone. The package tests job runs every test, check and verify
 task of a package that does no work with Cargo, that no group names and that the container tests job does not run, so
 this file is where one is left out. A crate test task that the Rust tests check leaves out by name stands in
 `ci-push-checks-rust-tests-exemptions.data.ts` with its reason, and counts as listed.

 A member is a Pants address or a glob over addresses: `*` stands for any characters but `/`, and `{a,b}` for either.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import type { TestTasksNoJobRuns, } from './ci-push-checks-test-tasks-no-job-runs.ts';

//region The tasks no job runs

/**
 The groups.
 */
export const TEST_TASKS_NO_JOB_RUNS_GROUPS: readonly TestTasksNoJobRuns[] = [
  {
    reason: 'builds or runs a container image of its own, which no job does for it yet',
    tasks: [
      '//package/ide/app:test.nextest-config',
      '//package/forbidden-strings/cli:lint.clippy.container',
      '//package/forbidden-strings/cli.fuzz:lint.clippy.container',
      '//package/ide/app:inspect.find-regex',
      '//package/ide/app:inspect.language',
      '//package/ide/app:inspect.language-confinement',
      '//package/ide/app:inspect.language-lifecycle',
      '//package/ide/app:inspect.language-toolchain',
      '//package/ide/app:inspect.listview-algorithm',
      '//package/ide/app:inspect.search-runtime',
      '//package/ide/app:inspect.server-watches',
      '//package/ide/app:lint.release',
      '//package/linter/monochromatic-lint:lint.container',
      '//package/linter/monochromatic-lint:lint.processors',
      '//package/linter/monochromatic-lint:lint.rust-style',
      '//package/music-player/desktop-app:lint.clippy.container',
      '//package/nested-wayland-session/cli:lint.clippy.container',
      '//package/terminal/app:lint.clippy.container',
    ],
  },
  {
    reason: 'needs arguments that no job gives it',
    tasks: [
      '//package/git-policy/cli:test.service-manager',
      '//package/git-policy/cli:test.service-manager.install',
    ],
  },
  {
    reason: 'needs sudo for its container, which a hosted runner\'s job does not give',
    tasks: ['//package/vm-builder/cli:image.check',],
  },
  {
    reason: 'needs a KWin that can draw, which takes a graphics render node or /dev/udmabuf; the link timing target also holds the owner budget and needs KWin 6, while the desktop app\'s relative link speed test runs as a step of its test.wayland target',
    tasks: [
      '//package/browser-selector/desktop-app:test.link-timing',
      '//package/hidden-kwin-session/starting-a-program-in-a-test-rust:test.kwin',
    ],
  },
  {
    reason: 'needs root, active swap and a writable memory controller of its own; no job sets them up yet',
    tasks: ['//package/browser-selector/desktop-app:test.memory-taken',],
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
    reason: 'a fuzz run that needs an argument no job gives it',
    tasks: ['//package/upstream-fork/deepmerge-ts.fuzz:fuzz.declared-types',],
  },
  {
    reason: 'runs its campaign until someone stops it',
    tasks: ['//package/upstream-fork/deepmerge-ts.fuzz:fuzz',],
  },
  {
    reason: 'its instrumented build needs more memory than a hosted runner has',
    tasks: ['//package/git-policy/cli.fuzz:smoke',],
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
      '//package/ide/app:{test.annotations-native,test.native,test.native.stress}',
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
      '//package/git-policy/cli:{e2e.*,native.check,native.lock.check,native.test.{archive,binary.host,host,host.btrfs,prepare-archive},native.rented.*,test.e2e.*}',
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
      // Each runs its package's test.unit and test.wayland, which the package tests job runs.
      '//package/electron-infra/app-counter:test',
      '//package/file-manager/variant-electron:test',
      '//package/intellij-plugin/islands-black:test',
      '//package/monorepo-task/core-exec:test',
      '//package/music-player/android-app:{test.file-details,test.heading}',
      // The unit test runner takes the one test file this target runs.
      '//package/ssg/aquati.cat:test.cloudfront-function',
      '//package/agent-harness-shared/qwen-token-plan-individual-listing:lint.types.check',
      '//package/async-prompt/cli:lint',
      '//package/before-enter/cli:lint',
      '//package/browser-selector/shared-by-client-and-server:lint',
      '//package/browserslist/core-rust:lint',
      '//package/cargo-shadow/cli:lint',
      '//package/catalog-specifier/core-rust:lint',
      '//package/chromapm/cli:lint',
      '//package/common-folder/core-rust:lint',
      '//package/debounced-folder-watch/core-rust:lint',
      '//package/dependency-catalog/core-native:lint',
      '//package/dependent-version-bump-check/core-rust:lint',
      '//package/desktop-notification/c-library:lint',
      '//package/disk-stored-names/core-rust:lint',
      '//package/disposable-test-folders/core-rust:lint',
      '//package/drive-answer/core-rust:lint',
      '//package/drive-unmount-notice/core-rust:lint',
      '//package/dsh-plugin/qwen-token-plan-individual:lint.types.check',
      '//package/file-enforcer/cli:lint',
      '//package/file-enforcer/core-rust:lint',
      '//package/file-manager/app:lint',
      '//package/file-manager/variant-gtk-sticky:lint',
      '//package/file-manager/variant-qt:lint',
      '//package/file-read-ahead/core-rust:lint',
      '//package/fix-packages-after-copying-a-folder/core-rust:lint',
      '//package/forbidden-strings/core.bench:lint',
      '//package/forbidden-strings/core.fuzz:lint',
      '//package/forbidden-strings/core:lint',
      '//package/fs-id/c-library:lint',
      '//package/fs-id/core-rust:lint',
      '//package/hidden-kwin-session/starting-a-program-in-a-test-rust:lint',
      '//package/ide/app:lint.rustfmt',
      '//package/installing-a-user-unit/core-rust:lint',
      '//package/jsonc-edit/core-rust:lint',
      '//package/linter/monochromatic-lint-closure:lint.rustfmt',
      '//package/linter/monochromatic-lint:lint.rustfmt',
      '//package/media-controls/core-rust:lint',
      '//package/mounted-volumes/core-rust:lint',
      '//package/music-player/android-app/uniffi-bindgen:lint',
      '//package/music-player/desktop-app:lint',
      '//package/music-player/search-core:lint',
      '//package/music-player/sound-output-recovery:lint',
      '//package/music-player/truepeak-core.bench:lint',
      '//package/music-player/truepeak-core:lint',
      '//package/nearest-vectors/core-rust:lint',
      '//package/nested-wayland-session/cli:lint',
      '//package/nested-wayland-session/starting-a-program-in-a-test-rust:lint',
      '//package/old-leftover-removal/core-rust:lint',
      '//package/opened-files/core-rust:lint',
      '//package/parallel-work-within-a-budget/core-rust:lint',
      '//package/pi-plugin/openference:lint.types.check',
      '//package/pi-plugin/qwen-token-plan-individual:lint.types.check',
      '//package/pi-plugin/vercel-token-pass:lint.types.check',
      '//package/pnpm-shadow/cli:lint',
      '//package/podman/lean:lint',
      '//package/search-shadow/cli:lint',
      '//package/secret-store/cli:lint',
      '//package/sound-engine/core-rust:lint',
      '//package/speed-comparison-in-turns/core-rust:lint',
      '//package/starting-and-watching-programs/core-rust:lint',
      '//package/system-monitor/app:lint',
      '//package/system-monitor/core-rust:lint',
      '//package/terminal/app:lint',
      '//package/time-growth-with-input-size/core-rust:lint',
      '//package/trash-and-put-back/core-rust:lint',
      '//package/wg/cli-quicker-exempt:lint',
      '//package/windows-firewall/command-app:lint',
      '//package/windows-firewall/rule-core-rust:lint',
      '//package/windows-firewall/service-app:lint',
      '//package/windows-firewall/service-messages-rust:lint',
      '//package/xml-edit/core-rust:lint',
      '//package/zfs/request-to-openzfs-kernel-device:lint',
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
