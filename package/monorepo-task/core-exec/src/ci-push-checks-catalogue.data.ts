/**
 The check catalogue: every check the push-checks workflow runs, what each one reads, and the marker its record carries.

 The table is the program's answer to "which checks exist". The wiring round names each check's record step in the
 workflow as `record <id> <marker>`, and the check chooser refuses a workflow whose record steps are not these.

 Two kinds of entry decide what a check reads, and a check's coverage is their union:

 - `reads` holds glob patterns over repository paths. A pattern ending in a folder separator reads every path under that
   folder, which is how a check names the package it builds.
 - `wholeTree` says the check reads every tracked path. No pattern can miss a path, so this is the honest spelling of a
   task that walks the tree, and it selects the check on any change at all.

 A folder named in `reads` brings in the dependency graph: the check chooser adds every package and crate folder that
 folder declares through `workspace:*` entries and Cargo `path =` entries, closing over the whole graph.

 @module
 */

import { CLOSURE_RUST_SHARED_INPUT_PATTERNS, } from './ci-push-checks-closure-rust-inputs.data.ts';
import { DESKTOP_INPUTS, } from './release-platform-inputs.ts';
import { OXLINT_SHARED_INPUT_PATTERNS, } from './ci-push-checks-oxlint-inputs.data.ts';
import { RUST_LINT_SHARED_INPUT_PATTERNS, } from './ci-push-checks-rust-lint-inputs.data.ts';
import { WINDOWS_CRATE_TEST_GROUPS, } from './ci-push-checks-windows-crate-tests-groups.data.ts';
import { WINDOWS_CRATE_TESTS_JOB_INPUT_PATTERNS, } from './ci-push-checks-windows-crate-tests-job-inputs.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';

//region The shared inputs every check reads

/**
 The masthead the catalogue is versioned by, written into each marker.

 A change to how the check chooser decides coverage is a change to what every check covers, so it bumps every marker at
 once and no record written before the change can satisfy a record step after it.
 */
const MARKER_MASTHEAD = 'ci-push-checks';

/**
 The workflows folder: every workflow file, the push-checks one included.

 A workflow decides which jobs run, so a change to any of them is a change to what every check covers.
 */
const WORKFLOW_FOLDER = '.github/workflows/';

/**
 The composite actions folder, which the jobs of every workflow use for their setup.

 An action's steps run inside the jobs of the check that uses it, so a change here changes what those jobs do.
 */
const ACTIONS_FOLDER = '.github/actions/';

/**
 The shared Pants task helpers and the programs that run the composite actions.

 A change here reaches every job, which is why the check chooser names this package a shared input rather than following
 each task's dependency on it.
 */
export const MONOREPO_TASK_FOLDER = 'package/monorepo-task/';

/**
 The packages `link:` overrides of `pnpm-workspace.yaml` put in place of others, inputs of every sandboxed task.

 No lock file entry changes with their files, so only naming them here starts what loads them.
 */
export const PNPM_OVERRIDE_FOLDER = 'package/pnpm-override/';

/**
 The repository's root configuration and lock files: what a build, a lint, an install or the toolchain reads before it
 reads any package.

 These are files, not folders, so each one is written out. A change to any of them can change what every check does, and
 a new root configuration file belongs in this list beside the checks it reaches. The catalogue's coverage suite fails on
 an entry that names no tracked file, and on a root file a check's task declares in its `BUILD` file and this list lacks.

 The root `BUILD` and `sandbox-deps.json` are generated and change often. Over the 5,628 push ranges of `main` from
 2026-12-10 to 2026-12-24, `BUILD` changed in 92 and `sandbox-deps.json` in 133, of which 16 and 12 changed no other
 shared input, so naming them here starts little that would not have started anyway.
 */
const ROOT_CONFIGURATION_FILES: readonly string[] = [
  '.browserslistrc',
  '.gitignore',
  '.pnpmfile.mjs',
  '.pnpmfile.policies.json',
  'BUILD',
  'browserslist-data.lock.json',
  'bunfig.toml',
  'clippy.toml',
  'dprint.json',
  'file-enforcer.config.jsonc',
  'pants.toml',
  'monochromatic-git-policy-cli.config.jsonc',
  'node.config.json',
  'oxlint.config.ts',
  'package.json',
  'playwright.Dockerfile',
  'playwright.browser.config.ts',
  'playwright.e2e.config.ts',
  'pnpm-lock.yaml',
  'pnpm-workspace.yaml',
  'rustfmt.toml',
  'sandbox-deps.json',
  'socket.json',
  'chromapm.lock.json',
  'chromapm.plan.jsonc',
  'tsconfig.json',
  'speed_test_entries.json',
  'unit_test_exempt_packages.json',
];

/**
 Every path pattern that selects every check: the shared inputs of the plan.

 @example
 ```ts
 sharedInputSelectionOf('package/monorepo-task/core-exec/src/run.ts'); // true
 ```
 */
export const SHARED_INPUT_PATTERNS: readonly string[] = [
  WORKFLOW_FOLDER,
  ACTIONS_FOLDER,
  MONOREPO_TASK_FOLDER,
  PNPM_OVERRIDE_FOLDER,
  ...ROOT_CONFIGURATION_FILES,
];

//endregion The shared inputs every check reads

//region The jobs of the heavy Linux checks

/**
 The heavy Linux job of the fast-subset tasks that fit in ten minutes, the cargo fuzz and lockfile checks and the terminal
 suites, which the publish to the private registry waits for among them.
 */
export const HEAVY_LINUX_JOB = 'heavy-linux';

/**
 The job of the cargo-shadow suite, which alone needs a lingering user manager and the systemd and namespace setup that
 goes with it.
 */
export const CARGO_SHADOW_SUITE_JOB = 'cargo-shadow-suite';

/**
 Every job the heavy Linux checks run in. The heavy checks ran in one job until it took twice as long as every other job
 of a run, then in three jobs by hand, and `ci-push-checks-heavy-linux-times.data.ts` holds what each takes now.
 */
export const HEAVY_LINUX_JOBS: readonly string[] = [
  HEAVY_LINUX_JOB,
  CARGO_SHADOW_SUITE_JOB,
];

//endregion The jobs of the heavy Linux checks

//region One task of the fast subsets, per check

/**
 One task of the two fast subsets `.github/workflows/advisory-core.yml` ran, as the entry it becomes.

 The workflow was deleted on 2026-12-06, when `.github/workflows/push-checks.yml` replaced it; its two steps are the order
 this list keeps.

 The check chooser selects among these tasks and no others (owner, 2026-12-06: "Later proposal (Recommended)"), so each
 one is its own check with its own record: a red build of one package must not hold back the unit test of another.
 */
type FastSubsetTask = {
  /**
   The check's id, which is also the name the check chooser writes its outputs under.
   */
  readonly id: string;
  /**
   Plain words for a reason line.
   */
  readonly title: string;
  /**
   The folder whose change, or whose dependencies' change, selects the task.
   */
  readonly folder: string;
  /**
   Every path pattern the check reads, when that is more than its folder: files outside the folder its tests read too.

   Absent means the folder alone, with its declared dependencies and the shared inputs.
   */
  readonly reads?: readonly string[];
  /**
   The Pants target the job runs.
   */
  readonly task: string;
  /**
   Whether the check chooser starts the task on every push, whatever changed.
   */
  readonly alwaysRun: boolean;
  /**
   The job that runs the task, when it is not {@link HEAVY_LINUX_JOB}.

   The one task that reads every tracked file runs in the quick job: it reads the whole tree whatever the push touched, so
   a documents-only push must not start a second job for it (the check chooser's own list of the quick job's work, and
   the owner's "about 1 billed minute" for a documents push). The tasks that compile large crates run in the heavy Linux
   job of their subject.
   */
  readonly job?: string;
};

/**
 What the toml-edit package's tasks read: the package, and the fixtures its unit tests read by a relative path, which no
 manifest declares.
 */
const TOML_EDIT_CORE_READS: readonly string[] = [
  'package/toml-edit/core/',
  'package/test-fixture/toml-edit/',
];

/**
 The tasks of the fast subsets, as the checks the check chooser selects among.

 The build tasks come from the `Build fast subset` step and the unit tasks from the `Unit fast subset` step of
 `.github/workflows/advisory-core.yml`, in the order those steps named them before the workflow was deleted on 2026-12-06.
 `//package/container-limit/core:test:unit`
 runs on every push because the ledger it tests reads every tracked file (owner, 2026-12-06, the check chooser's own
 selection rule).
 The scanner's, the linter's and the Git wrapper's tests, and the Git wrapper fuzz sidecar's type check and the scanner's
 release build, run in the Rust tests and Rust lint checks, so their own checks are gone.
 The linter's release build stays among these tasks because no Rust check builds that profile, in a job of its own since
 it would stretch `heavy-linux` past ten minutes.
 */
const FAST_SUBSET_TASKS: readonly FastSubsetTask[] = [
  {
    id: 'build-logger-core',
    title: 'build the logger runtime package',
    folder: 'package/logger/core/',
    task: '//package/logger/core:build',
    alwaysRun: false,
  },
  {
    id: 'build-p-map',
    title: 'build the p-map fork',
    folder: 'package/upstream-fork/p-map/',
    task: '//package/upstream-fork/p-map:build',
    alwaysRun: false,
  },
  {
    id: 'build-toml-edit-core',
    title: 'build the toml-edit package',
    folder: 'package/toml-edit/core/',
    task: '//package/toml-edit/core:build',
    alwaysRun: false,
    reads: TOML_EDIT_CORE_READS,
  },
  {
    id: 'unit-logger-core',
    title: 'run the logger runtime unit tests',
    folder: 'package/logger/core/',
    task: '//package/logger/core:test:unit',
    alwaysRun: false,
  },
  {
    id: 'unit-p-map',
    title: 'run the p-map fork unit tests',
    folder: 'package/upstream-fork/p-map/',
    task: '//package/upstream-fork/p-map:test:unit',
    alwaysRun: false,
  },
  {
    id: 'unit-toml-edit-core',
    title: 'run the toml-edit unit tests',
    folder: 'package/toml-edit/core/',
    task: '//package/toml-edit/core:test:unit',
    alwaysRun: false,
    reads: TOML_EDIT_CORE_READS,
  },
  {
    id: 'unit-container-limit-core',
    title: 'run the container-limit unit tests',
    folder: 'package/container-limit/core/',
    task: '//package/container-limit/core:test:unit',
    alwaysRun: true,
    job: 'quick',
  },
];

/**
 The check one fast-subset task becomes.

 @param task - the task as the fast subset names it

 @returns the check the check chooser selects

 @example
 ```ts
 checkOfFastSubsetTask({ id: 'build-logger-core', title: '', folder: 'package/logger/core/', task: '', alwaysRun: false });
 ```
 */
function checkOfFastSubsetTask(task: FastSubsetTask,): PushCheck {
  /**
   The job that runs the task: the quick job for the one task that reads every tracked file, and a heavy Linux job for
   the rest.
   */
  const job = task.job ?? HEAVY_LINUX_JOB;
  return {
    id: task.id,
    title: task.title,
    tier: job === 'quick' ? 'quick' : 'heavy',
    platform: 'linux',
    job,
    marker: `${MARKER_MASTHEAD}-task-v1`,
    reads: task.reads ?? [task.folder,],
    wholeTree: false,
    alwaysRun: task.alwaysRun,
    task: task.task,
  };
}

//endregion One task of the fast subsets, per check

//region The quick checks

/**
 The drift checks of the push-checks workflow: those `.github/workflows/advisory-core.yml` ran before this workflow
 replaced it on 2026-12-06, and the sandbox dependency manifest check. A plain merge skips the quick checks of a landing,
 and one of 2026-12-31 brought a changed `pnpm-lock.yaml` to `main` without its `sandbox-deps.json`.

 Each but the last reads committed outputs rather than a range: `file-enforcer` renders the files it owns,
 `chromapm` compares the plan with the lock, `pnpr` renders its own configuration, and the local pass reads the tree after
 the install. The gate read of the plan put scoping them to rest: a drift check that skips the tree it should have
 compared proves nothing, so they run at every head and their range is only what the reader is told. The sandbox
 dependency manifest check runs only when the lock, the manifest, its generator or a shared input changed.
 */
const DRIFT_CHECKS: readonly PushCheck[] = [
  {
    id: 'committed-file-drift',
    title: 'check the committed file-enforcer outputs',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-committed-outputs-v1`,
    reads: ['file-enforcer.config.jsonc',],
    wholeTree: true,
    alwaysRun: true,
  },
  {
    id: 'toolchain-lock-drift',
    title: 'check the toolchain plan against the toolchain lock',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-plan-lock-v1`,
    reads: [
      'chromapm.plan.jsonc',
      'chromapm.lock.json',
    ],
    wholeTree: false,
    alwaysRun: true,
  },
  {
    id: 'local-file-drift',
    title: 'check the local file-enforcer outputs',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-local-outputs-v1`,
    reads: ['file-enforcer.config.jsonc',],
    wholeTree: true,
    alwaysRun: true,
  },
  {
    id: 'pnpr-config-drift',
    title: 'check the pnpr server configuration',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-pnpr-config-v1`,
    reads: ['package/config/pnpr/',],
    wholeTree: false,
    alwaysRun: true,
  },
  {
    id: 'sandbox-deps-drift',
    title: 'check the sandbox dependency manifest against pnpm-lock.yaml',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-sandbox-deps-v1`,
    reads: [
      'pnpm-lock.yaml',
      'sandbox-deps.json',
      'package/monorepo-task/pants-build/src/',
    ],
    wholeTree: false,
    alwaysRun: false,
  },
];

/**
 The quick checks: the work the one job holding the checkout does, before any dependency install and any task code.

 The forbidden-strings scan reads the whole tree when no record exists, so its own step decides nothing here; the lint
 reads the files the range names; `catalog-specifiers` reads the manifests and the settings its check reads.
 */
const QUICK_CHECKS: readonly PushCheck[] = [
  {
    id: 'forbidden-strings',
    title: 'scan for forbidden strings',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-changed-tree-v1`,
    reads: [],
    wholeTree: true,
    alwaysRun: true,
  },
  {
    id: 'lint',
    title: 'lint the changed Markdown, Rust and workflow files',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-static-changed-v6`,
    reads: [
      '**/*.md',
      '**/*.mdx',
      '**/*.rs',
      '**/*.yml',
      '**/*.yaml',
      '**/monochromatic-lint.config.jsonc',
      '**/layout-allow-list/*.txt',
      'chromapm.lock.json',
    ],
    wholeTree: false,
    alwaysRun: true,
  },
  {
    id: 'oxlint-packages',
    title: 'lint the changed TypeScript packages and root files with Oxlint',
    tier: 'quick',
    platform: 'linux',
    job: 'oxlint-packages',
    marker: `${MARKER_MASTHEAD}-oxlint-packages-v6`,
    reads: [
      'package/',
    ],
    wholeTree: false,
    alwaysRun: false,
    sharedInputs: OXLINT_SHARED_INPUT_PATTERNS,
  },
  {
    id: 'closure-rust',
    title: 'check the changed Rust packages with the closure rule',
    tier: 'quick',
    platform: 'linux',
    job: 'closure-rust',
    marker: `${MARKER_MASTHEAD}-closure-rust-v2`,
    reads: [
      'package/linter/monochromatic-lint-closure/',
      'monochromatic-lint.config.jsonc',
      '**/Cargo.toml',
      '**/Cargo.lock',
      '**/*.rs',
    ],
    wholeTree: false,
    alwaysRun: false,
    sharedInputs: CLOSURE_RUST_SHARED_INPUT_PATTERNS,
  },
  ...DRIFT_CHECKS,
  {
    // The root lint tasks: each reads the files its task checks, and the whole-tree cache-folder check runs on every push.
    id: 'lint-agents-rules',
    title: 'check the tagged rules of AGENTS.md, the skills and the package docs',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-lint-agents-rules-v1`,
    reads: [
      'AGENTS.md',
      '.agents/skills/',
      'package/**/README.md',
      'package/**/doc/**',
      'forbidden-strings.append.txt',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//:lint.agents-rules',
  },
  {
    id: 'lint-chromapm-cache-folder-names',
    title: 'check that no tracked file names an old chromapm cache folder',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-lint-chromapm-cache-folder-names-v1`,
    reads: [],
    wholeTree: true,
    alwaysRun: true,
    task: '//:lint.chromapm-cache-folder-names',
  },
  {
    id: 'lint-forced-removal-record-amendments',
    title: 'check the amended forced-removal rules against the record and the build lines',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-lint-forced-removal-record-amendments-v1`,
    reads: [
      'doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md',
      'doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md',
      'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/holder_endings.rs',
      'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_never_end_set.rs',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//:lint.forced-removal-record-amendments',
  },
  {
    id: 'lint-pnpm-overrides',
    title: 'check each parent-scoped pnpm override against the installed dependency graph',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-lint-pnpm-overrides-v1`,
    reads: [
      'pnpm-workspace.yaml',
      'pnpm-lock.yaml',
      '**/package.json',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//:lint.pnpm-overrides',
  },
  {
    id: 'lint-skills',
    title: 'check every SKILL.md frontmatter block against strict YAML and the Agent Skills fields',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-lint-skills-v1`,
    reads: [
      '.agents/skills/',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//:lint.skills',
  },
  {
    // Every package is judged, so a change anywhere under `package/` starts it: a new package is what it exists for.
    // It reads the root `BUILD`, the workflows and the list of excused packages too, which are shared inputs.
    id: 'package-test-kinds',
    title: 'check that every package has the tests its kind needs, every test task is run or listed, and Pants reads every BUILD file',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-package-test-kinds-v2`,
    reads: ['package/',],
    wholeTree: false,
    alwaysRun: true,
  },
  {
    id: 'catalog-specifiers',
    title: 'check every tracked manifest against the catalog policy',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-manifests-v1`,
    reads: [
      '**/package.json',
      '**/package.json5',
      '**/package.yaml',
      '**/package.yml',
      'pnpm-workspace.yaml',
      'monochromatic-git-policy-cli.config.jsonc',
      'chromapm.lock.json',
      '.github/actions/repo-tools-setup/',
      'package/monorepo-task/core-exec/src/repo-tools-setup.ts',
      'package/monorepo-task/core-exec/src/repo-tools-setup-archives.ts',
      'package/monorepo-task/core-exec/src/cargo-binstall-run.ts',
      'package/monorepo-task/core-exec/src/repo-tools-setup-cargo-installs.ts',
      'package/monorepo-task/core-exec/src/repo-tools-setup-lock-rows.ts',
      'package/monorepo-task/core-exec/src/repo-tools-setup-npm-installs.ts',
      'package/download-retry/core/src/**',
      'package/monorepo-task/core-exec/src/load-download-retry.ts',
      'package/monorepo-task/core-exec/src/locked-tool-archive-download.ts',
      'package/monorepo-task/core-exec/src/zig-community-mirror-download.ts',
      'package/github-actions-step/core/src/**',
      'package/monorepo-task/core-exec/src/github-actions-step-support.ts',
      'package/monorepo-task/core-exec/src/catalog-specifiers-negative-control.ts',
    ],
    wholeTree: false,
    alwaysRun: false,
  },
  {
    id: 'plugin-bundles',
    title: 'build every committed bundle and compare it with its commit',
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: `${MARKER_MASTHEAD}-plugin-bundles-v2`,
    reads: [
      'package/claude-code-plugin/',
      'package/claude-code-plugin/source/',
      'package/config/rolldown/',
      '.browserslistrc',
      '**/bundle/node/**',
      '**/dist/**',
    ],
    wholeTree: false,
    alwaysRun: false,
  },
];

//endregion The quick checks

//region The package tests check

/**
 The type check and the unit tests of every TypeScript package, found from the packages' own `BUILD` files.

 Its packages are selected one by one, so its `reads` names every package folder and the check chooser's own selection
 decides the rest; it runs in its own job, which the check chooser splits into shards.
 */
const PACKAGE_TEST_CHECKS: readonly PushCheck[] = [
  {
    id: 'package-tests',
    title: 'type check and test the changed TypeScript packages',
    tier: 'heavy',
    platform: 'linux',
    job: 'package-tests',
    marker: `${MARKER_MASTHEAD}-package-tests-v2`,
    reads: [
      'package/',
    ],
    wholeTree: false,
    alwaysRun: false,
  },
];

//endregion The package tests check

//region The browser tests check

/**
 The browser and end-to-end tests of every package that holds some, found from the tracked test files.

 Its packages are selected one by one, so its `reads` names every package folder and the harness server's, and the plan's
 own selection decides the rest; it runs in its own job, because it pulls an image of several gigabytes that no unit test
 should wait for.
 */
const BROWSER_TEST_CHECKS: readonly PushCheck[] = [
  {
    id: 'browser-tests',
    title: 'run the browser tests of the changed packages',
    tier: 'heavy',
    platform: 'linux',
    job: 'browser-tests',
    marker: `${MARKER_MASTHEAD}-browser-tests-v1`,
    reads: [
      'package/',
      'playwright/',
    ],
    wholeTree: false,
    alwaysRun: false,
  },
];

//endregion The browser tests check

//region The Rust lint check

/**
 Clippy and rustfmt of every Rust crate, each run through the crate's own `BUILD` targets.

 Its crates are selected one by one, so its `reads` names every package folder and the check chooser's own selection
 decides the rest; it runs in its own job, which the check chooser splits into shards. It reads its own shared inputs,
 because a run of every crate takes several shards' worth of runner time.
 */
const RUST_LINT_CHECKS: readonly PushCheck[] = [
  {
    id: 'rust-lint',
    title: 'run Clippy and rustfmt over the changed Rust crates',
    tier: 'heavy',
    platform: 'linux',
    job: 'rust-lint',
    marker: `${MARKER_MASTHEAD}-rust-lint-v1`,
    reads: [
      'package/',
      'chromapm.lock.json',
      // An entry that leaves a crate's code for another system unlinted, so removing it lints that crate again.
      'unit_test_exempt_packages.json',
    ],
    wholeTree: false,
    alwaysRun: false,
    sharedInputs: RUST_LINT_SHARED_INPUT_PATTERNS,
  },
];

//endregion The Rust lint check

//region The Rust tests check

/**
 The tests of every Rust crate, found from the crates' own `BUILD` files.

 Its crates are selected one by one, so its `reads` names every package folder and the files every crate reads, and the
 plan's own selection decides the rest; it runs in its own job, which the check chooser splits into shards.
 */
const RUST_TEST_CHECKS: readonly PushCheck[] = [
  {
    id: 'rust-tests',
    title: 'run the tests of the changed Rust crates',
    tier: 'heavy',
    platform: 'linux',
    job: 'rust-tests',
    marker: `${MARKER_MASTHEAD}-rust-tests-v3`,
    reads: [
      'package/',
      '.cargo/config.toml',
      'chromapm.lock.json',
      'pants.toml',
    ],
    wholeTree: false,
    alwaysRun: false,
  },
];

//endregion The Rust tests check

//region The container tests check

/**
 The test tasks that need nothing but Podman, found from the packages' own `BUILD` files and run at night.

 Its tasks are selected one by one (`ci-push-checks-container-tests-check.ts`), so its `reads` names every package folder;
 it runs in its own job, which the check chooser splits into shards. No push starts it, so its record is the daily
 runs'.
 */
const CONTAINER_TEST_CHECKS: readonly PushCheck[] = [
  {
    id: 'container-tests',
    title: 'run the container tests that read something changed since their last pass',
    tier: 'heavy',
    platform: 'linux',
    job: 'container-tests',
    marker: `${MARKER_MASTHEAD}-container-tests-v1`,
    reads: ['package/',],
    wholeTree: false,
    alwaysRun: false,
    nightly: true,
  },
];

//endregion The container tests check

//region The fuzz check

/**
 The fuzz and smoke tasks of the `.fuzz` packages, found from the packages' own `BUILD` files and run at night.

 Its tasks are selected one by one (`ci-push-checks-fuzz-check.ts`), so its `reads` names every package folder; it runs
 in its own job, which the check chooser splits into shards. No push starts it, so its record is the daily runs'.
 */
const FUZZ_CHECKS: readonly PushCheck[] = [
  {
    id: 'fuzz',
    title: 'run the fuzz and smoke tasks that read something changed since their last pass',
    tier: 'heavy',
    platform: 'linux',
    job: 'fuzz',
    marker: `${MARKER_MASTHEAD}-fuzz-v1`,
    reads: ['package/',],
    wholeTree: false,
    alwaysRun: false,
    nightly: true,
  },
];

//endregion The fuzz check

//region The guard inspections check

/**
 The guard inspections of the source navigator, found from the case lists of `package/ide/app/bin` and run at night.

 Its cases are selected one by one (`ci-push-checks-guard-inspections.ts`), so its `reads` names every package folder;
 it runs in its own sharded job. No push starts it, so its record is the daily runs'.
 */
const GUARD_INSPECTION_CHECKS: readonly PushCheck[] = [
  {
    id: 'guard-inspections',
    title: 'run the guard inspections that read something changed since their last pass',
    tier: 'heavy',
    platform: 'linux',
    job: 'guard-inspections',
    marker: `${MARKER_MASTHEAD}-guard-inspections-v1`,
    reads: ['package/',],
    wholeTree: false,
    alwaysRun: false,
    nightly: true,
  },
];

//endregion The guard inspections check

//region The mvm unit tests under Node check

/**
 The unit tests of `package/mvm/cli` with every TypeScript stand-in forced under Node, run at night.

 No push starts it, so its record is the daily runs'.
 */
const MVM_CLI_UNIT_TESTS_UNDER_NODE_CHECKS: readonly PushCheck[] = [
  {
    id: 'mvm-cli-unit-tests-under-node',
    title: 'run the mvm unit tests with every TypeScript stand-in under node',
    tier: 'heavy',
    platform: 'linux',
    job: 'mvm-cli-unit-tests-under-node',
    marker: `${MARKER_MASTHEAD}-mvm-cli-unit-tests-under-node-v1`,
    reads: [
      'package/mvm/cli/',
      'package/desktop-notification/c-library/',
      'package/desktop-notification/core-rust/',
    ],
    wholeTree: false,
    alwaysRun: false,
    nightly: true,
  },
];

//endregion The mvm unit tests under Node check

//region The heavy checks on Linux

/**
 The heavy checks the Linux jobs run outside the fast-subset loop, plus the two other operating systems the two
 host-evidence workflows use.

 Each entry keeps at least its own replaced workflow's `paths:` list, and the pin test reads those lists out of the
 workflows themselves so a path dropped here fails the test rather than quietly stopping a check.
 */
const HEAVY_LINUX_CHECKS: readonly PushCheck[] = [
  {
    id: 'rust-frozen-lockfile',
    title: 'check every Cargo lock against its manifests',
    tier: 'heavy',
    platform: 'linux',
    job: 'heavy-linux',
    marker: `${MARKER_MASTHEAD}-cargo-and-catalog-v1`,
    reads: [
      '**/Cargo.toml',
      '**/Cargo.lock',
      'rust-catalog.toml',
      'chromapm.lock.json',
    ],
    wholeTree: false,
    alwaysRun: false,
  },
  {
    id: 'cargo-shadow-suite',
    title: 'run the cargo-shadow Rust test suite',
    tier: 'heavy',
    platform: 'linux',
    job: CARGO_SHADOW_SUITE_JOB,
    marker: `${MARKER_MASTHEAD}-cargo-shadow-suite-v1`,
    reads: [
      'package/cargo-shadow/cli/',
      'package/pnpm-shadow/cli/src/shadow_identity/',
      'package/pnpm-shadow/cli/src/shadow_identity.rs',
      'package/pnpm-shadow/cli/src/shadow_identity_tests.rs',
      'package/pnpm-shadow/cli/tests/shadow_identity_copies.rs',
      'package/search-shadow/cli/src/shadow_identity/',
      'package/search-shadow/cli/src/shadow_identity.rs',
      'package/search-shadow/cli/src/shadow_identity_tests.rs',
      'package/search-shadow/cli/tests/shadow_identity_copies.rs',
      // The counter the suite's disk work test runs from its source. Its log lines come from logger-core, which is not
      // listed: a change there must not start this suite.
      'package/test-harness/core-expect/src/disk-work.ts',
      'package/test-harness/core/src/allowances-beside-the-once-rule.ts',
      'package/test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts',
      'package/test-harness/core/src/count-disk-work-in-a-trace.ts',
      'package/test-harness/core/src/count-disk-work-of-a-run.ts',
      'package/test-harness/core/src/disk-work-of-system-calls.data.ts',
      'package/test-harness/core/src/expect-disk-work-of-a-run.ts',
      'package/test-harness/core/src/read-one-line-of-strace.ts',
      'package/test-harness/core/src/scratch-root.ts',
      'package/git-policy/cli.container-tests/src/bin/run_test_container.rs',
      'package/git-policy/cli.container-tests/src/bin/build_test_image.rs',
      'package/git-policy/cli/BUILD',
      'package/git-policy/cli.fuzz/BUILD',
      'package/linter/monochromatic-lint/BUILD',
      'package/linter/monochromatic-lint.fuzz/BUILD',
      'package/forbidden-strings/cli/BUILD',
      'package/forbidden-strings/cli.fuzz/BUILD',
      'package/forbidden-strings/core/BUILD',
      'package/git-policy/cli.mutation/src/bin/run_git_container_campaign.rs',
      'package/git-policy/cli.mutation/src/bin/check_planted_controls.rs',
      'package/git-policy/cli.container-tests/src/bin/run_fuzz_container.rs',
      'package/git-policy/cli.container-tests/src/bin/run_fuzz_controls.rs',
      'package/linter/monochromatic-lint/bin/mutate-container.ts',
      'package/linter/monochromatic-lint/bin/mutate-processors.ts',
      'package/linter/monochromatic-lint.fuzz/bin/container.ts',
      'package/linter/monochromatic-lint.fuzz/bin/planted-controls.ts',
      'package/forbidden-strings/cli/bin/test-container.ts',
      'package/forbidden-strings/cli/bin/guard-container.ts',
      'package/forbidden-strings/cli/bin/observe-guards-container.ts',
      'package/forbidden-strings/cli/bin/mutate-container.ts',
      'package/forbidden-strings/cli.fuzz/bin/smoke-container.ts',
      'package/forbidden-strings/core/bin/mutate-container.ts',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//package/cargo-shadow/cli:test:push-check',
  },
  {
    id: 'logger-fuzz',
    title: 'run the logger burst-capacity guard, fuzz smoke and its coverage gate',
    tier: 'heavy',
    platform: 'linux',
    job: 'heavy-linux',
    marker: `${MARKER_MASTHEAD}-logger-fuzz-v2`,
    reads: [
      'package/logger/core/',
      'package/logger/core.fuzz/',
      'doc/decision/logger-fuzzing.md',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//package/logger/core.fuzz:test:unit',
  },
  {
    id: 'toml-edit-fuzz',
    title: 'run the toml-edit fuzz smoke and the toml-test conformance suite',
    tier: 'heavy',
    platform: 'linux',
    job: 'heavy-linux',
    marker: `${MARKER_MASTHEAD}-toml-edit-fuzz-v1`,
    reads: [
      'package/toml-edit/core/',
      'package/toml-edit/core.conformance/',
      'package/toml-edit/core.fuzz/',
      'package/test-fixture/toml-edit/',
      'doc/decision/toml-edit-fuzzing.md',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//package/toml-edit/core.fuzz:fuzz',
  },
  {
    id: 'expensive-unit-tests',
    title: 'run the expensive unit suites that need neither a rented machine nor an account',
    tier: 'heavy',
    platform: 'linux',
    job: 'heavy-linux',
    marker: `${MARKER_MASTHEAD}-expensive-unit-tests-v1`,
    reads: [
      'package/monorepo-task/core-exec/',
      'package/pi-plugin/bash-poke/',
      'package/desktop-notification/',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//package/monorepo-task/core-exec:test:expensive-unit-tests',
  },
];

/**
 The host-evidence checks: the jobs `.github/workflows/readonly-semantic-bridge.yml` and `.github/workflows/fs-id.yml`
 ran on Linux, macOS and Windows, before `.github/workflows/push-checks.yml` replaced them on 2026-12-06.

 Each operating system is its own check with its own record, because one system's red must not hold back another's green,
 and because the plan's rule for an unreadable record names "a heavy check on another operating system" rather than a
 host-evidence workflow.
 */
const HOST_EVIDENCE_CHECKS: readonly PushCheck[] = [
  ...([
    'linux',
    'macos',
    'windows',
  ] as const).map(function semanticBridge(platform,) {
    return {
      id: `semantic-bridge-${platform}`,
      title: `run the readonly semantic bridge host evidence on ${platform}`,
      tier: 'heavy',
      platform,
      job: platform === 'linux' ? 'host-evidence-linux' : `semantic-bridge-${platform}`,
      marker: `${MARKER_MASTHEAD}-semantic-bridge-v3`,
      reads: [
        'package/ownership-marker/foreign-borrowed/',
        'package/oxlint-plugin/prefer-readonly-parameter-type/',
        'package/oxlint-plugin/shared/',
        'package/test-fixture/oxlint-no-restricted-syntax/',
        'pnpm-lock.yaml',
      ],
      wholeTree: false,
      alwaysRun: false,
      task: '//package/oxlint-plugin/prefer-readonly-parameter-type:test:semantic-bridge-host',
    } satisfies PushCheck;
  },),
  ...([
    'linux',
    'macos',
    'windows',
  ] as const).map(function fsId(platform,) {
    return {
      id: `fs-id-${platform}`,
      title: `run the filesystem identity host evidence on ${platform}`,
      tier: 'heavy',
      platform,
      job: platform === 'linux' ? 'host-evidence-linux' : `fs-id-${platform}`,
      marker: `${MARKER_MASTHEAD}-fs-id-v3`,
      reads: [
        'package/fs-id/',
      ],
      wholeTree: false,
      alwaysRun: false,
    } satisfies PushCheck;
  },),
];

/**
 The env-local-json checks: the host job and the container job `.github/workflows/env-local-json.yml` ran, before
 `.github/workflows/push-checks.yml` replaced them on 2026-12-06.

 The container check proves the same readers inside Ubuntu as root and as a non-root user, so it has its own record: a
 container-only failure must not force the host check to run again, and the other way round.

 The four small Linux checks of the former host-evidence workflows share one job, `host-evidence-linux`, and keep one
 record each: on 2026-12-16 their files still changed on 201 to 237 of 325 pushes, so each paid its own checkout and
 setup on most pushes while sharing one job costs that once per push.
 */
const ENV_LOCAL_JSON_CHECKS: readonly PushCheck[] = [
  {
    id: 'env-local-json-host',
    title: 'run the env-local-json reader tests against real sops and age',
    tier: 'heavy',
    platform: 'linux',
    job: 'host-evidence-linux',
    marker: `${MARKER_MASTHEAD}-env-local-json-host-v1`,
    reads: [
      'package/env-local-json/core/',
      'package/test-harness/core-matrix/',
      'package/search-fetch/core/',
      'package/search-fetch/mcp/',
      'package/search-fetch/pi-plugin/',
      'package/search-fetch/cli/',
      'pnpm-lock.yaml',
      'pnpm-workspace.yaml',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//package/env-local-json/core:test:unit',
  },
  {
    id: 'env-local-json-container',
    title: 'run the env-local-json reader container matrix',
    tier: 'heavy',
    platform: 'linux',
    job: 'host-evidence-linux',
    marker: `${MARKER_MASTHEAD}-env-local-json-container-v1`,
    reads: [
      'package/env-local-json/core/',
      'package/test-harness/core-matrix/',
      'package/search-fetch/core/',
      'package/search-fetch/mcp/',
      'package/search-fetch/pi-plugin/',
      'package/search-fetch/cli/',
      'pnpm-lock.yaml',
      'pnpm-workspace.yaml',
    ],
    wholeTree: false,
    alwaysRun: false,
    task: '//package/env-local-json/core:test:container',
  },
];

//endregion The heavy checks on Linux

//region The Android app

/**
 What builds or runs the Android app's host checks, in place of the shared inputs: the job's definition and setup actions,
 the programs its steps run, and the toolchain.

 The job takes many runner minutes, and it starts when the app, a shared crate or its toolchain changed
 (`doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`), not on every change to another
 workflow or to another check's program. A change this list misses is checked by the daily run, which starts every Linux
 check over the whole tree. `ci-push-checks-android-app-selection.unit.test.ts` holds the list against the imports of the
 job's programs.
 */
const ANDROID_APP_SHARED_INPUTS: readonly string[] = [
  '.github/workflows/push-checks.yml',
  '.github/actions/pants-setup/',
  '.github/actions/repo-tools-setup/',
  'package/monorepo-task/core-exec/src/ci-push-checks-android-app*',
  'package/monorepo-task/core-exec/src/android-ndk-highest-on-github.ts',
  'package/monorepo-task/core-exec/src/chromapm-*',
  'package/monorepo-task/core-exec/src/cache-folder-paths.ts',
  'package/github-actions-step/core/src/**',
  'package/monorepo-task/core-exec/src/github-actions-step-support*',
  'package/monorepo-task/core-exec/src/repo-tools-setup*',
  'package/monorepo-task/core-exec/src/cargo-binstall-run.ts',
  'package/download-retry/core/src/**',
  'package/monorepo-task/core-exec/src/load-download-retry.ts',
  'package/monorepo-task/core-exec/src/locked-tool-archive-download.ts',
  'package/monorepo-task/core-exec/src/zig-community-mirror-download.ts',
  'package/monorepo-task/core-exec/src/pants-task-invocation.ts',
  'package/monorepo-task/core-exec/src/pants-target-kind-of-build.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-per-package-shards.ts',
  // The unit test runner reads the list of excused packages through this.
  'package/monorepo-task/core-exec/src/package-test-kinds-excuses.ts',
  // The unit test runner leaves the quick-check test files to the quick check through this.
  'package/monorepo-task/core-exec/src/package-test-kinds-quick-checks.ts',
  'package/monorepo-task/core-exec/src/processor-allowance.ts',
  'package/monorepo-task/core-exec/src/root-unit-test-discovery.ts',
  'package/monorepo-task/core-exec/src/root-unit-test-discovery-workers.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-measured-time.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-measured-times-config.data.json',
  'package/monorepo-task/core-exec/src/namespace-machine-setup-inputs.ts',
  // The unit test runner ends a file with everything it started and passes its output on in whole lines through these.
  'package/monorepo-task/core-exec/src/end-a-process-and-everything-below-it.ts',
  'package/monorepo-task/core-exec/src/pass-a-stream-on-in-whole-lines.ts',
  'package/monorepo-task/core-exec/src/run-one-test-file-under-a-limit.ts',
  // The unit test runner starts every file with the preload that refuses a file that ran no test.
  'package/test-harness/core/src/async-failure-runtime-key.ts',
  'package/test-harness/core/src/mark-the-process-of-a-test-file.ts',
  'package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts',
  'package/monorepo-task/core-exec/src/rust-closure-preparation-repository.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-types.ts',
  // The key reads the lock rows the two cached Rust tasks use through this reader.
  'package/monorepo-task/core-exec/src/ci-push-checks-tool-lock-rows-digest.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tool-lock-rows.ts',
  // The job follows the app's crates through these to hold the list its Rust cache key is made of.
  'package/monorepo-task/core-exec/src/ci-push-checks-cargo-tables.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-error.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-manifests.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-paths.ts',
  'chromapm.plan.jsonc',
  'chromapm.lock.json',
  'pants.toml',
  // Cargo and Clippy read these from the folders above the native crate.
  '.cargo/config.toml',
  'clippy.toml',
];

/**
 The Android music player's host checks, in a job of their own: an Android SDK, a JDK and a cross compiler are what no
 other check needs.

 The dependency graph adds the crates the app's native library is built from. Beside them it reads the desktop player's
 manifest, whose version the app's Gradle build takes, and detekt's rules.
 */
/**
 What builds or runs the Android music player's device tests: the host-check job's inputs and the program that
 drives the emulator.
 */
const ANDROID_DEVICE_TESTS_SHARED_INPUTS: readonly string[] = [
  ...ANDROID_APP_SHARED_INPUTS,
  'package/monorepo-task/core-exec/src/ci-push-checks-android-app-device-tests*',
  'package/monorepo-task/core-exec/src/ci-push-checks-bounded-program.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-task-list-logic.ts',
];

/**
 What the compose-from-slint Kotlin suites read: the generator, its support code and fixtures, the compile-test module, the
 player's `.slint` files and embedded icon, the shared fonts and the Gradle script both builds apply.
 */
const COMPOSE_FROM_SLINT_KOTLIN_TESTS_READS: readonly string[] = [
  'package/compose-from-slint/cli/',
  'package/compose-from-slint/compose-support/',
  'package/compose-from-slint/compile-test/',
  'package/music-player/desktop-app/ui/',
  'package/music-player/desktop-app/asset/icon.svg',
  'package/ide/app/asset/font/InterVariable.ttf',
  'package/font/roboto-flex/',
  'package/gradle/switch-library-sites/switch-library-sites.gradle.kts',
];

/**
 What builds or runs the compose-from-slint Kotlin suites: the Android app's job's files and the step program that runs the
 two Pants tasks.
 */
const COMPOSE_FROM_SLINT_KOTLIN_TESTS_SHARED_INPUTS: readonly string[] = [
  ...ANDROID_APP_SHARED_INPUTS,
  'package/monorepo-task/core-exec/src/ci-push-checks-check-tasks.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-task-list-logic.ts',
  'package/monorepo-task/core-exec/src/shell-word-as-printf-q.ts',
];

/**
 The Android music player's checks: its host checks in one job, and its instrumented tests on an emulator in another,
 because the emulator takes a rented machine minute for itself.

 The host checks start on a push or a request; the device tests run only at night and in a manual run that names them, when
 something they read changed since their last green night. The daily run writes and reads their record.

 The dependency graph adds the crates the app's native library is built from. Beside them it reads the desktop player's
 manifest, whose version the app's Gradle build takes, and detekt's rules.
 */
const ANDROID_APP_CHECKS: readonly PushCheck[] = [
  {
    id: 'music-player-android-app',
    title: 'run the Android music player host checks',
    tier: 'heavy',
    platform: 'linux',
    job: 'music-player-android-app',
    marker: `${MARKER_MASTHEAD}-music-player-android-app-v1`,
    reads: [
      'package/music-player/android-app/',
      'package/compose-from-slint/cli/',
      'package/compose-from-slint/compose-support/support/src/',
      'package/music-player/desktop-app/ui/',
      'package/music-player/desktop-app/asset/icon.svg',
      'package/music-player/desktop-app/Cargo.toml',
      'package/linter/kotlin/',
      'package/gradle/switch-library-sites/switch-library-sites.gradle.kts',
    ],
    wholeTree: false,
    alwaysRun: false,
    sharedInputs: ANDROID_APP_SHARED_INPUTS,
  },
  {
    id: 'compose-from-slint-kotlin-tests',
    title: 'run the compose-from-slint Kotlin tests',
    tier: 'heavy',
    platform: 'linux',
    job: 'music-player-android-app',
    marker: `${MARKER_MASTHEAD}-compose-from-slint-kotlin-tests-v1`,
    reads: COMPOSE_FROM_SLINT_KOTLIN_TESTS_READS,
    wholeTree: false,
    alwaysRun: false,
    sharedInputs: COMPOSE_FROM_SLINT_KOTLIN_TESTS_SHARED_INPUTS,
  },
  {
    id: 'music-player-android-device-tests',
    title: 'run the Android music player device tests on an emulator',
    tier: 'heavy',
    platform: 'linux',
    job: 'music-player-android-device-tests',
    marker: `${MARKER_MASTHEAD}-music-player-android-device-tests-v1`,
    task: '//package/music-player/android-app:test:instrumented',
    reads: [
      'package/music-player/android-app/',
      'package/compose-from-slint/cli/',
      'package/compose-from-slint/compose-support/support/src/',
      'package/music-player/desktop-app/ui/',
      'package/music-player/desktop-app/asset/icon.svg',
      'package/font/roboto-flex/',
      'package/music-player/desktop-app/Cargo.toml',
      'package/linter/kotlin/',
      'package/gradle/switch-library-sites/switch-library-sites.gradle.kts',
    ],
    wholeTree: false,
    alwaysRun: false,
    nightly: true,
    sharedInputs: ANDROID_DEVICE_TESTS_SHARED_INPUTS,
  },
];

//endregion The Android app

//region The desktop player's Windows and Mac tests

/**
 What runs or changes what the desktop player's Windows and macOS tests read: the desktop inputs the release uses,
 the workflow and composite actions the tests call, their step programs and the root toolchain inputs.
 */
const MUSIC_PLAYER_DESKTOP_TESTS_READS: readonly string[] = [
  ...DESKTOP_INPUTS,
  'package/monorepo-task/core-exec/src/release-platform-inputs.ts',
  '.github/workflows/push-checks.yml',
  '.github/workflows/music-player-tests-on-windows-and-mac.yml',
  '.github/actions/music-player-desktop/',
  '.github/actions/music-player-windows-tests/',
  '.github/actions/pants-setup/',
  'package/monorepo-task/core-exec/src/music-player-app-packages-tests*',
  'package/monorepo-task/core-exec/src/music-player-desktop-action*',
  'package/monorepo-task/core-exec/src/music-player-windows-tests-action*',
  'package/monorepo-task/core-exec/src/music-player-windows-tests-*.py',
  'package/monorepo-task/core-exec/src/music-player-release-action-support.ts',
  'package/monorepo-task/core-exec/src/rustc-host.ts',
  'package/monorepo-task/core-exec/src/two-program-pipeline.ts',
  'package/monorepo-task/core-exec/src/nextest-release-from-lock.ts',
  'package/monorepo-task/core-exec/src/windows-nextest-install.ts',
  'package/monorepo-task/core-exec/src/pants-setup.ts',
  'package/monorepo-task/core-exec/src/pants-setup-node.ts',
  'package/monorepo-task/core-exec/src/pants-setup-pnpm.ts',
  'package/monorepo-task/core-exec/src/pants-setup-pants.ts',
  'package/monorepo-task/core-exec/src/pants-setup-download.ts',
  'package/monorepo-task/core-exec/src/pants-setup-values.ts',
  'package/monorepo-task/core-exec/src/pants-setup-versions.ts',
  'package/github-actions-step/core/src/**',
  'package/monorepo-task/core-exec/src/github-actions-step-support*',
  'package/monorepo-task/core-exec/src/load-download-retry.ts',
  'package/download-retry/core/src/',
  'chromapm.lock.json',
  '.cargo/config.toml',
];

/**
 The desktop player's Windows and macOS tests, started at night when something they read changed since their last
 green night.

 The check's job waits for the called workflow's two jobs and records their shared result, so the status job sees one
 answer and a red night is named like every other daily check.
 */
const MUSIC_PLAYER_DESKTOP_TESTS_CHECKS: readonly PushCheck[] = [
  {
    id: 'music-player-desktop-tests',
    title: 'run the desktop player\'s Windows and macOS tests',
    tier: 'heavy',
    platform: 'linux',
    job: 'music-player-desktop-tests',
    marker: `${MARKER_MASTHEAD}-music-player-desktop-tests-v1`,
    reads: MUSIC_PLAYER_DESKTOP_TESTS_READS,
    wholeTree: false,
    alwaysRun: false,
    nightly: true,
    sharedInputs: [],
  },
];

//endregion The desktop player's Windows and Mac tests

//region The desktop player's keyboard end-to-end check

/**
 What the desktop player's keyboard end-to-end check reads: the program and crates the desktop build compiles, the
 keyboard runner, and the crates the task's declared inputs name beyond the release desktop inputs.
 */
const MUSIC_PLAYER_DESKTOP_E2E_READS: readonly string[] = [
  ...DESKTOP_INPUTS,
  'package/music-player/desktop-e2e/',
  'package/nested-wayland-session/starting-a-program-in-a-test-rust/',
  'package/starting-and-watching-programs/core-rust/',
  'package/parallel-work-within-a-budget/core-rust/',
  'package/disposable-test-folders/core-rust/',
  'package/waiting-in-tests/core-rust/',
];

/**
 What builds or runs the desktop player's keyboard end-to-end check, in place of the shared inputs: the job's workflow,
 the composite actions its steps use, its step programs, and the lock and root configuration files the build and suite
 read. The job compiles the desktop program and runs the whole keyboard suite, so a change to another workflow or
 another check's program starts nothing.
 */
const MUSIC_PLAYER_DESKTOP_E2E_SHARED_INPUTS: readonly string[] = [
  '.github/workflows/push-checks.yml',
  '.github/actions/pants-setup/',
  '.github/actions/rust-toolchain-setup/',
  '.github/actions/repo-tools-setup/',
  'package/monorepo-task/core-exec/src/music-player-desktop-e2e-*',
  'package/monorepo-task/core-exec/src/music-player-desktop-action-system-libraries.ts',
  'package/monorepo-task/core-exec/src/apt-get-update-arguments-for-ubuntu-package-lists.ts',
  'package/github-actions-step/core/src/**',
  'package/monorepo-task/core-exec/src/github-actions-step-support*',
  'package/monorepo-task/core-exec/src/pants-task-invocation.ts',
  'package/monorepo-task/core-exec/src/pants-target-kind-of-build.ts',
  'package/monorepo-task/core-exec/src/music-player-flatpak-job-background.ts',
  'package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',
  'package/monorepo-task/core-exec/src/rustup-default-toolchain-of-a-runner.ts',
  'package/monorepo-task/core-exec/src/pants-setup*.ts',
  'package/monorepo-task/core-exec/src/repo-tools-setup*',
  'package/monorepo-task/core-exec/src/cargo-binstall-run.ts',
  'package/monorepo-task/core-exec/src/locked-tool-archive-download.ts',
  'package/monorepo-task/core-exec/src/zig-community-mirror-download.ts',
  'package/monorepo-task/core-exec/src/load-download-retry.ts',
  'package/caught-value/core/',
  'package/download-retry/core/',
  'chromapm.lock.json',
  'chromapm.plan.jsonc',
  '.cargo/config.toml',
  'clippy.toml',
  'pants.toml',
  'pnpm-lock.yaml',
  'pnpm-workspace.yaml',
];

/**
 What builds or runs the desktop player's sound-output check, beside the shared inputs above: its own step program.
 */
const MUSIC_PLAYER_DESKTOP_SOUND_SHARED_INPUTS: readonly string[] = [
  ...MUSIC_PLAYER_DESKTOP_E2E_SHARED_INPUTS,
  'package/monorepo-task/core-exec/src/music-player-desktop-sound-*',
];

/**
 The desktop player's keyboard end-to-end and sound-output checks, in one job: both install the same desktop player
 packages and build the same program, while the keyboard suite runs in a nested compositor with software rendering and
 the sound tests start their own private sound servers.

 They run only at night and in a manual run that names them, never for a push or a request. A night starts one only when
 something it reads changed since its last green night; a red night writes no record, so the next night runs it again.
 */
const MUSIC_PLAYER_DESKTOP_E2E_CHECKS: readonly PushCheck[] = [
  {
    id: 'music-player-desktop-e2e',
    title: 'run the desktop player\'s keyboard end-to-end checks',
    tier: 'heavy',
    platform: 'linux',
    job: 'music-player-desktop-e2e',
    marker: `${MARKER_MASTHEAD}-music-player-desktop-e2e-v2`,
    reads: MUSIC_PLAYER_DESKTOP_E2E_READS,
    wholeTree: false,
    alwaysRun: false,
    nightly: true,
    task: '//package/music-player/desktop-app:test:e2e',
    sharedInputs: MUSIC_PLAYER_DESKTOP_E2E_SHARED_INPUTS,
  },
  {
    id: 'music-player-desktop-sound',
    title: 'run the desktop player\'s sound-output tests against a private sound server',
    tier: 'heavy',
    platform: 'linux',
    job: 'music-player-desktop-e2e',
    marker: `${MARKER_MASTHEAD}-music-player-desktop-sound-v2`,
    reads: MUSIC_PLAYER_DESKTOP_E2E_READS,
    wholeTree: false,
    alwaysRun: false,
    nightly: true,
    task: '//package/music-player/desktop-app:test:sound',
    sharedInputs: MUSIC_PLAYER_DESKTOP_SOUND_SHARED_INPUTS,
  },
];

//endregion The desktop player's keyboard end-to-end check

//region The Kotlin linter

/**
 What builds or runs the Kotlin linter's tests, in place of the shared inputs: they run in the Android app's job, so what
 builds or runs that job, and their own programs.
 */
const LINTER_KOTLIN_SHARED_INPUTS: readonly string[] = [
  ...ANDROID_APP_SHARED_INPUTS,
  'package/monorepo-task/core-exec/src/ci-push-checks-linter-kotlin*',
];

/**
 The Kotlin linter's own tests, as a second check of the Android app's job: that job installs the JDK, restores a Gradle
 cache and builds the linter for its `detekt` check anyway, so a change to the app that selects these tests pays for
 their step alone. A change to the app with no Kotlin source and no change to its `BUILD` file starts no step of theirs.

 Most of what the tests open lies outside the linter's package, so `reads` names it:

 - Both builds apply `package/gradle/switch-library-sites`' script from their settings files, so a change to the script
   starts both checks.
 - `IdeKotlinCompilerVersionTest` holds `.idea/kotlinc.xml` to the linter's Kotlin version.
 - `KotlinSourceCoverageTest` reads the `BUILD` file of each package that runs detekt, and holds every Kotlin source of
   that package against the paths the file gives detekt. The list names the `BUILD` files of the packages that run
   detekt today, not every package's, which would start the job on most pushes.
   `ci-push-checks-linter-kotlin-selection.unit.test.ts` fails when a package that runs detekt is missing here.
 */
const LINTER_KOTLIN_CHECKS: readonly PushCheck[] = [
  {
    id: 'linter-kotlin',
    title: 'run the Kotlin linter\'s tests',
    tier: 'heavy',
    platform: 'linux',
    job: 'music-player-android-app',
    marker: `${MARKER_MASTHEAD}-linter-kotlin-v1`,
    task: '//package/linter/kotlin:test',
    reads: [
      'package/linter/kotlin/',
      'package/gradle/switch-library-sites/switch-library-sites.gradle.kts',
      '.idea/kotlinc.xml',
      'package/music-player/android-app/BUILD',
      'package/**/*.kt',
    ],
    wholeTree: false,
    alwaysRun: false,
    sharedInputs: LINTER_KOTLIN_SHARED_INPUTS,
  },
];

//endregion The Kotlin linter

//region The Windows crate-test checks

/**
 The tests of each check's crates on Windows, in a job of its own, because their Windows code compiles and runs nowhere
 else.

 The check chooser selects the crates one by one (`ci-push-checks-windows-crate-tests-selection.ts`), so a push starts a
 job although it runs on Windows, and the daily run does not. A job takes many minutes of a Windows runner, so each
 job's own parts stand in place of the shared inputs, and of the workflow and the tool lock only what the job reads
 counts.
 */
const WINDOWS_CRATE_TEST_CHECKS: readonly PushCheck[] = WINDOWS_CRATE_TEST_GROUPS.map(function checkOf(
  group,
): PushCheck {
  return {
    id: group.id,
    title: group.title,
    tier: 'heavy',
    platform: 'windows',
    job: group.id,
    marker: `${MARKER_MASTHEAD}-${group.id}-v1`,
    reads: group.reads,
    wholeTree: false,
    alwaysRun: false,
    sharedInputs: WINDOWS_CRATE_TESTS_JOB_INPUT_PATTERNS,
  };
},);

//endregion The Windows crate-test checks

//region The catalogue

/**
 Every check the push-checks workflow runs, sorted by id so the plan's output order is stable.

 @example
 ```ts
 CHECK_CATALOGUE.filter((check) => check.tier === 'quick');
 ```
 */
export const CHECK_CATALOGUE: readonly PushCheck[] = [
  ...QUICK_CHECKS,
  ...PACKAGE_TEST_CHECKS,
  ...BROWSER_TEST_CHECKS,
  ...RUST_TEST_CHECKS,
  ...CONTAINER_TEST_CHECKS,
  ...FUZZ_CHECKS,
  ...GUARD_INSPECTION_CHECKS,
  ...MVM_CLI_UNIT_TESTS_UNDER_NODE_CHECKS,
  ...FAST_SUBSET_TASKS.map(checkOfFastSubsetTask,),
  ...HEAVY_LINUX_CHECKS,
  ...HOST_EVIDENCE_CHECKS,
  ...ENV_LOCAL_JSON_CHECKS,
  ...ANDROID_APP_CHECKS,
  ...MUSIC_PLAYER_DESKTOP_TESTS_CHECKS,
  ...MUSIC_PLAYER_DESKTOP_E2E_CHECKS,
  ...RUST_LINT_CHECKS,
  ...LINTER_KOTLIN_CHECKS,
  ...WINDOWS_CRATE_TEST_CHECKS,
].toSorted(function byId(
  left: PushCheck,
  right: PushCheck,
): number {
  return left.id
    .localeCompare(right.id,);
},);

//endregion The catalogue
