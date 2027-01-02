/**
 The ledger of every tracked file that names `podman` or `docker` as a program, and the check that each file that
 starts a container or builds an image carries the shared limits.

 A new file that starts a container fails the first test until it is listed here, and a listed file fails the second
 until it carries the limits (the shared helpers or, in a shell string or a workflow, the literal options).
 The third check reads each start the file writes, because a file that imports a helper and never calls it in a start's
 own argument list used to pass on the helper's name alone (`package-paused/terminal/app/BUILD` before `bbadfac560`).
 `doc/handover/container-limits-everywhere.md` is the inventory this ledger enforces.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { existsSync, readFileSync, } from 'node:fs';
import {
  basename,
  dirname,
  join,
  normalize,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { argumentTextWithBoundInitializers, } from './argument-text-with-definitions.ts';
import type { ContainerStartInvocation, } from './container-start-vocabulary.ts';
import {
  containerStartInvocations,
} from './container-starts-in-source-text.ts';
import { definedTextByName, } from './defined-text-in-source-text.ts';
import { importedModuleByName, } from './imported-module-by-name.ts';
import {
  SOURCE_LANGUAGE_BY_EXTENSION,
  stripSourceComments,
} from './source-text-without-comments.ts';
import {
  DISK_WEIGHT_OFF,
  DISK_WEIGHT_SWITCH,
  diskWeightArguments,
  LOWEST_DISK_WEIGHT,
} from './index.ts';

/**
 What a ledger entry's file does with the container tool.
 */
type Role = 'starts' | 'hosted-runner' | 'builds' | 'passes-limits' | 'reads';

/**
 Words that show a file that starts containers takes the shared weight: a helper from this package or a package that
 re-exports it, the IDE's bound, the workflows' option variable, or the literal option.
 */
const STARTS_MARKERS: readonly string[] = [
  'containerLimitArguments',
  'diskWeightArguments',
  'runLimitArguments',
  'containerBounds',
  'limitArguments',
  'containerRunArguments',
  'CONTAINER_EXTRA_OPTIONS',
  '--blkio-weight',
  // The same helpers in the Rust tools.
  'container_limit_arguments',
  'disk_weight_arguments',
  'run_limit_arguments',
];

/**
 Words that show a workflow that starts containers on a hosted runner, which cannot set the disk weight: the switch that
 turns the weight off for every task of the job, which the test below ties to a measured refusal.
 */
const HOSTED_RUNNER_MARKERS: readonly string[] = [
  DISK_WEIGHT_SWITCH,
];

/**
 Words that show a file that builds images bounds the build: a helper, the build bound of a workflow, or a literal memory.
 `podman build` has no weight option, so no weight is required.
 */
const BUILDS_MARKERS: readonly string[] = [
  'imageBuildLimitArguments',
  'buildLimitArguments',
  'boundingFlagsOf',
  'BUILD_MEMORY',
  '--memory',
  'build_limit_arguments',
];

/**
 Words that show a file hands the limits its caller built to the container tool, or takes them from a sibling module.
 */
const PASSES_MARKERS: readonly string[] = [
  'limits',
  'Limits',
  'container-arguments',
  // The two containers' bounds a sibling module prepared, on the gate's `run` lines of the rented machine.
  'prepared.bounds',
];

/**
 Paths whose start still has no bound, each waiting on a size decision the owner has not made.

 Reading each start finds these, and neither may take a number invented here (repository rule LQM).
 `doc/handover/container-limits-everywhere.md` carries the decision each waits on, under `### Open`.
 The paired test below fails when a listed path no longer has an unbounded start, so an entry leaves this list with its
 fix.
 */
const UNBOUNDED_SITE_DECISIONS: readonly { readonly path: string; readonly reason: string; }[] = [
  {
    path: 'package/monorepo-task/core-exec/src/playwright-image-logic.ts',
    reason: 'the local build of playwright.Dockerfile has no memory or CPU bound, and its size is unmeasured',
  },
  {
    path: 'package/test-harness/core-matrix/src/container-image-rebuild-on-changed-inputs.ts',
    reason: 'the build every containerImageBuild caller reaches applies only the bounds a caller passes, so a default'
      + ' needs a size the inventory lists as unmeasured',
  },
];

/**
 Argument lists that read as a start and are sample data a test hands to the code it tests, so nothing runs them and
 there is nothing to bound.

 An entry excuses one argument list of one file, not the file: any other start there is still found, and the paired test
 below fails unless exactly one start reads as the entry says, so a copy of it is found too.
 */
const SAMPLE_COMMAND_LINES: readonly {
  readonly path: string;
  readonly argvText: string;
  readonly reason: string;
}[] = [
  {
    path: 'package/podman-shadow/cli/src/lean/podman_cleanup_tests.rs',
    argvText: ', "build", "--file", "Containerfile"',
    reason: 'the command line of a made-up process, which the test writes under a scratch folder that stands for /proc',
  },
];

/**
 Absolute path of the repository root, four folders above this file.
 */
const repositoryRoot = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 The folder of the wrapper's crate, whose every source file a move of a source folder moves.
 */
const WRAPPER_CRATE = 'package/git-policy/cli';

/**
 Every file Git tracks in this repository, read once.

 The scan reads this list to find the files that name a container program, and the wrapper's three test files below are
 found in it the same way.
 */
const trackedFiles: readonly string[] = execFileSync(
  'git',
  // The index still lists the games that CI leaves out of the working tree.
  ['ls-files', '-z', '--', ':(top,exclude)package/game/',],
  {
    cwd: repositoryRoot,
    encoding: 'utf8',
    maxBuffer: 1 << 28,
  },
)
  .split('\0',)
  .filter((path,) => path !== '',);

/**
 The tracked file of the wrapper's crate a module stands in, found by the file's own name rather than by the folder the
 file stands in.

 The compiler names a module after the `.rs` file that holds it, unless a `#[path]` attribute gives that file another
 name. The crate's split moves every source folder and keeps every file's own name, so the folder is what changes. This
 reader therefore names the file a module stands in by that name, never by its folder, and refuses a name that no tracked
 file of the crate carries or that several carry, because either answer would read nothing or read another file's text.

 @param module - the file's own name without `.rs`, inside the wrapper's crate; the module's name too, unless a `#[path]`
   attribute renames the module

 @returns the file's path from the repository root

 @throws When the crate holds no tracked source file of that name, or holds several

 @example
 ```ts
 const path = sourceFileOfModule('process_start');
 ```
 */
function sourceFileOfModule(module: string,): string {
  /**
   The crate's tracked source files whose own name is the module's.
   */
  const matches = trackedFiles.filter(function isTheModule(path,) {
    return path.startsWith(`${WRAPPER_CRATE}/src/`,)
      && path.endsWith('.rs',)
      && (basename(
        path,
        '.rs',
      )
        === module);
  },);
  /**
   The one file, when the name is the crate's own.
   */
  const [only, ...others] = matches;
  if ((only === undefined) || (others.length > 0))
    throw new Error(`The wrapper's crate holds ${String(matches.length,)} tracked source files named ${module}.rs, so the container start sites ledger cannot tell which file of ${WRAPPER_CRATE}/src names the module ${module}: ${matches.join(', ')}`);
  return only;
}

/**
 Every file the scan can find, with its role.
 The comment above each group says why the role holds.
 */
const ledger: readonly { readonly path: string; readonly role: Role; }[] = [
  // Workflows on hosted runners, which refuse the disk weight (run 42447009237 of music-player-release.yml): they carry
  // a process limit and the switch that turns the weight off, and say why.
  ...[
    '.github/workflows/agent-wall-release.yml',
    '.github/workflows/ide-release.yml',
    '.github/workflows/music-player-release.yml',
  ].map((path,) => ({ path, role: 'hosted-runner' as const, }),),
  // The docker run of the two disposable registries of pnpr-publish.yml, which the runner's root docker daemon accepts
  // with `--blkio-weight`. The workflow itself only removes the containers this module starts.
  { path: 'package/config/pnpr/src/disposable-registry.ts', role: 'starts' as const, },
  { path: '.github/workflows/pnpr-publish.yml', role: 'reads' as const, },
  // The pnpr step tests' stand-in `docker`, a shell program that records its words and starts nothing.
  { path: 'package/config/pnpr/src/pnpr-step-fixture.ts', role: 'reads' as const, },
  // The music player's Alpine packaging and runtime smoke steps, which spell their container bounds from the job's
  // BUILD_* and CONTAINER_EXTRA_OPTIONS variables.
  { path: 'package/monorepo-task/core-exec/src/music-player-alpine-action-package.ts', role: 'starts' as const, },
  { path: 'package/monorepo-task/core-exec/src/music-player-alpine-action-smoke.ts', role: 'starts' as const, },
  // A release build's probe of the image that compiles it, whose run lines carry the step's memory and CPU bounds and
  // the workflow's CONTAINER_EXTRA_OPTIONS.
  { path: 'package/monorepo-task/core-exec/src/record-rust-toolchain-of-container-image.ts', role: 'starts' as const, },
  // The agent-wall release step that starts its test container with the job's BUILD_* bounds and CONTAINER_EXTRA_OPTIONS;
  // its export and publish subcommands copy from or remove that container and start none.
  { path: 'package/monorepo-task/core-exec/src/agent-wall-release-step.ts', role: 'starts' as const, },
  // The step of playwright-image.yml that starts the freshly built image before it is pushed, with the helper's bounds.
  { path: 'package/monorepo-task/core-exec/src/playwright-image-start-check.ts', role: 'starts' as const, },
  // The step that prepares a Namespace machine names `podman` as an Ubuntu package to install and starts no container.
  { path: '.github/actions/namespace-machine-setup/action.yml', role: 'reads' as const, },
  { path: 'package/monorepo-task/core-exec/src/namespace-machine-setup-machine.ts', role: 'reads' as const, },
  // Task files and scripts that start containers with the limits spelled in the file or taken from a helper.
  ...[
    'BUILD',
    'package/browserslist/core-rust/bin/regenerate-conformance.ts',
    'package/config/opensnitch-ebpf-module-rebuild/BUILD',
    'package/config/pnpr/src/container-arguments.ts',
    'package/container-limit/core/src/index.ts',
    'package/forbidden-strings/cli/bin/evidence-guard-comparison.ts',
    'package/forbidden-strings/cli/bin/observe-guards-container.ts',
    'package/forbidden-strings/cli/bin/snapshot-constants.ts',
    'package/firewall/ivpn-ipv6-rule-repair/BUILD',
    'package/ide/app/bin/check-nextest-config.ts',
    'package/ide/app/bin/container-bounds.ts',
    'package/ide/app/bin/guard-inspection-container.ts',
    'package/ide/app/bin/inspect-annotation-guards.ts',
    'package/ide/app/bin/inspect-find-guards.ts',
    'package/ide/app/bin/inspect-idle-cost.ts',
    'package/ide/app/bin/inspect-idle-cost.setup.ts',
    'package/ide/app/bin/inspect-ignored-guards.ts',
    'package/ide/app/bin/inspect-language-guards.ts',
    'package/ide/app/bin/inspect-language-lifecycle-guards.ts',
    'package/ide/app/bin/inspect-language-navigation-guards.ts',
    'package/ide/app/bin/inspect-language-reap-rate.ts',
    'package/ide/app/bin/inspect-language-reap-rate.measurement.ts',
    'package/ide/app/bin/inspect-log-stall.ts',
    'package/ide/app/bin/inspect-log-stall.build-and-variants.ts',
    'package/ide/app/bin/inspect-refresh-latency.ts',
    'package/ide/app/bin/inspect-search-guards.ts',
    'package/ide/app/bin/inspect-sidebar-guards.ts',
    'package/ide/app/bin/inspect-source-guards.ts',
    'package/ide/app/bin/inspect-theme-guards.ts',
    'package/ide/app/bin/inspect-watch-guards.ts',
    'package/ide/app/bin/inspect-watch-limit.ts',
    'package/ide/app/bin/inspect-watch-limit.setup.ts',
    'package/ide/app/bin/inspect-watch-scope.ts',
    'package/ide/app/bin/run-bounded.ts',
    'package/ide/app/bin/stress-native.containers.ts',
    'package/ide/app/bin/stress-native.ts',
    'package/ide/app/BUILD',
    'package/linter/monochromatic-lint.fuzz/bin/fuzz-constants.ts',
    'package/linter/monochromatic-lint/bin/clippy-container.ts',
    'package/linter/monochromatic-lint/bin/test-container.ts',
    'package/linter/monochromatic-lint/BUILD',
    'package/music-player/desktop-app/BUILD',
    'package/mutation-test/cli-cargo-mutants/src/container-limits.ts',
    'package/mutation-test/cli/src/host/podman.ts',
    'package/nested-wayland-session/cli/BUILD',
    'package/repository-move/cli/src/guided-cutover-stages.data.ts',
    'package/search-shadow/cli/BUILD',
    // The hooks service's container proof starts its one capped container through the podman program its helper chose.
    'package/claude-code-plugin/hooks-answered-by-one-service/src/container-test.ts',
    // The README picture command runs one asg container for each generated SVG, bounded by containerLimitArguments.
    'package/terminal-recording/readme-images/src/asg.ts',
    // The comparison of two recordings runs one asciinema container for each, bounded by containerLimitArguments.
    'package/terminal-recording/recorder/src/shown-cast-text.ts',
    'package/test-harness/core-matrix/src/container.ts',
    'package/upstream-fork/deepmerge-ts.fuzz/BUILD',
    'package/upstream-fork/deepmerge-ts.fuzz/src/campaign-container.ts',
    'package/zfs/request-to-openzfs-kernel-device/e2e/running-a-guest-test-that-restarts-on-this-runner.ts',
    'package/zfs/request-to-openzfs-kernel-device/e2e/running-the-stop-line-guest-test-on-this-runner.ts',
    'package/zfs/request-to-openzfs-kernel-device/e2e/the-gate-image-offline-check-rule.ts',
    'package/zfs/request-to-openzfs-kernel-device.fuzz/bin/container.ts',
    // The `podman run` arguments of the ZFS add tests build, which spell their memory, CPU and process bounds.
    'package/zfs/request-to-openzfs-kernel-device/e2e/fixture.build-the-zfs-add-tests-outside-the-guest.ts',
  ].map((path,) => ({ path, role: 'starts' as const, }),),
  // Files whose container commands are image builds, which have no weight option.
  ...[
    'package/forbidden-strings/core/BUILD',
    'package/monorepo-task/core-exec/src/music-player-alpine-action-images.ts',
    'package/monorepo-task/core-exec/src/playwright-image-build.ts',
    'package/mutation-test/cli/src/host/image.ts',
    'package/test-container/core/src/native-test-base.ts',
    'package/test-harness/core-matrix/src/container-image-rebuild-on-changed-inputs.ts',
    'package/zfs/request-to-openzfs-kernel-device/build-gate-image.ts',
  ].map((path,) => ({ path, role: 'builds' as const, }),),
  // Files that run a container with limits their caller or a sibling module built, the module that builds the limits the
  // gate's containers are handed, the one gate runner every one of them is started through, the gate's entry script,
  // which hands that runner the bounds a sibling module builds, and the rented gate's program, which starts its own two
  // containers from the bounds the modules beside it build.
  ...[
    'package/forbidden-strings/cli.fuzz/bin/smoke-container.ts',
    'package/forbidden-strings/cli/bin/guard-container.ts',
    'package/forbidden-strings/cli/bin/mutate-container.ts',
    // The pnpr image scripts hand podman the bounds their container-arguments sibling builds.
    'package/config/pnpr/src/build-image.ts',
    'package/config/pnpr/src/start-image.ts',
    'package/forbidden-strings/cli/bin/snapshot-image.ts',
    'package/forbidden-strings/cli/bin/test-container.ts',
    'package/linter/monochromatic-lint.fuzz/bin/fuzz-build.ts',
    'package/linter/monochromatic-lint.fuzz/bin/fuzz-run.ts',
    // The bounds of the container both restarted ZFS guest tests start, which their two driver files put on the `run`.
    'package/zfs/request-to-openzfs-kernel-device/e2e/the-limits-of-a-restarted-guest-container.ts',
    // This part of the ZFS recipe hands podman the run its sibling fixture builds.
    'package/zfs/request-to-openzfs-kernel-device/e2e/building-the-add-tests-outside-a-guest.ts',
  ].map((path,) => ({ path, role: 'passes-limits' as const, }),),
  // Files that name the tool without starting a container: allow-lists, version, inspect, tag, login, pull, copy, exec
  // and push calls, image names, stand-ins for tests, the generic runner whose callers build the arguments, and the gate's
  // own identity, ID file, fixture-root and evidence helpers, which name `podman` in prose only. The fuzz sidecars' base
  // image resolver pulls the tag it resolved and inspects the copy the host holds, and returns the `--build-arg` that
  // `package/git-policy/cli.fuzz/bin/fuzz-build.ts` hands its bounded `podman build`. The gate's syscall profile
  // and its image retention read what `podman info` and `podman images` printed, and its replaced-image removal runs
  // `podman image rm`; none of them starts a container. Its cgroup-memory reader says which files a `podman run --rm`
  // leaves behind and reads the kernel's own accounting of a container its launcher started. The linter's base-image
  // resolver pulls the tag it resolved and inspects the copy the host holds, as the fuzz sidecars' resolver does, and the
  // rented machine's preparation installs the static engine and runs `podman info` and `podman --version` to see it work.
  // mvm's OVHcloud image file names `docker` as one of the application image labels the catalogue carries,
  // which it leaves out when it picks a plain system image.
  //
  // Five of these say what the tool does in prose and run nothing: the rented gate's test filter describes the argument
  // array `podman run` receives, its timeline module says which lines `podman build` and `podman ps` print, and its
  // snapshot module says that `podman build` compares a source's time with the time it recorded; the site publishing
  // workflow's comment says the Playwright image carries no `podman`; and the vm builder says `podman run` maps container
  // root to host root (`podman-run(1)`), which is why a rootful step's files belong to root.
  //
  // Two modules stage a small build context and say in prose why `podman build` gets no larger one.
  ...[
    '.github/workflows/site-publish.yml',
    'package/claude-code-plugin/bash-output-filter/bundle/node/index.mjs',
    // The guardrail's list of programs whose start is heavy work holds both names, and its built file holds the same list;
    // neither runs a command.
    'package/claude-code-plugin/guardrail/bundle/node/index.mjs',
    // The service's bundle holds the shell analyzer that names both tools, and starts no container.
    'package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/index.mjs',
    // The hooks service's container proof helpers choose and run podman, and start no container themselves.
    'package/claude-code-plugin/hooks-answered-by-one-service/src/container-test-exec-proof.ts',
    'package/claude-code-plugin/hooks-answered-by-one-service/src/container-test-host-commands.ts',
    'package/claude-code-plugin/hooks-answered-by-one-service/src/container-test-podman-program.ts',
    'package/pi-plugin/guardrail/src/heavy-work-programs.ts',
    'package/container-limit/core/src/argument-text-of-a-container-start.ts',
    'package/container-limit/core/src/container-start-vocabulary.ts',
    'package/container-limit/core/src/container-starts-in-source-text.ts',
    'package/container-limit/core/src/positions-in-source-text.ts',
    'package/container-limit/core/src/rust-comments-in-source-text.ts',
    'package/claude-code-plugin/source/src/handler/bash-output-filter/validation.ts',
    'package/forbidden-strings/cli/bin/scanner-run.ts',
    // The stand-in program body of the started-command tests names the tool and starts no container.
    'package/forbidden-strings/cli/bin/started-test-container-stand-ins.ts',
    'package/forbidden-strings/cli/data/betterleaks-default-config.toml',
    // The pnpr image tasks call the two scripts above and name podman only in their descriptions.
    'package/config/pnpr/BUILD',
    'package/linter/monochromatic-lint/bin/base-image.ts',
    // The plan of the push checks names `podman` as what a package's tests need of a machine; these three start nothing.
    'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-runner-needs.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-runner-needs.data.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-where-the-typescript-jobs-run.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-task.ts',
    // This step moves the second `podman` of a rented machine out of the way; it starts no container.
    'package/monorepo-task/core-exec/src/ci-rented-machine-keeps-ubuntus-programs.ts',
    // The table of the quick checks looks for the word `podman` in a changed file; it starts nothing.
    'package/monorepo-task/core-exec/src/quick-checks-table.data.ts',
    'package/github-actions-step/test-fixture/src/github-actions-step-fixture-fake-tools.ts',
    'package/github-actions-step/test-fixture/src/github-actions-step-fixture.ts',
    // This stand-in names `podman` only as a provider key and a refusal label; it starts no container.
    'package/mvm/cli/src/backend/asks-each-place-in-turn/fixture.run-commit-container-child.ts',
    // The words a full provider answers with, by provider; `podman` is one of the names.
    'package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-quota-refusals.ts',
    // The refusal of an unknown backend lists every name; `podman` is one of them.
    'package/mvm/cli-rust/src/answering_commands/backend_refusal.rs',
    // The words that ask for the pinned build tools; `podman` is one of them.
    'package/run-commit/core-rust/src/what_a_command_needs/tool_words.rs',
    // The provider word table lists `podman` among the providers the dispatcher names; it starts no container.
    'package/mvm/cli-rust/src/provider_words/backend_words.rs',
    // The listing server test's world builder names the Podman stand-in fixture; it starts no container.
    'package/mvm/cli-rust/tests/every_listing_comes_from_the_server/provider_worlds.rs',
    // The dispatcher names the podman backend word and its list and destroy answers; it starts no container.
    'package/mvm/cli-rust/src/answering_commands/which_backend_answers_a_command.rs',
    // One row for each provider with what it offers; `podman` is one of them, and it starts no container.
    'package/mvm/cli-rust/src/which_provider_meets_a_need/provider_offers.rs',
    // The package-system refusal lists every provider that meets a need; `podman` is one of the names,
    // and the file starts no container.
    'package/mvm/cli/src/backend/provider-systems.ts',
    // The crate's top file names the folder of each provider; `podman` is one of them, and it starts no container.
    'package/mvm/cli-rust/src/main.rs',
    // The Podman folder's own list of its files and what each answers; it starts no container.
    'package/mvm/cli-rust/src/podman/mod.rs',
    // The Podman create answer hands the words with their limits to the runner; `podman/words.rs` makes them.
    'package/mvm/cli-rust/src/podman/podman_create_answer.rs',
    // Whether a create is answered here or by today's program; `podman` is the provider word of its records.
    'package/mvm/cli-rust/src/podman/handover_checks.rs',
    // The Podman create disk-weight probe reads the cgroup hierarchy and builds the shared weight options.
    'package/mvm/cli-rust/src/podman/podman_create_disk_weight.rs',
    // The Podman destroy answer names the provider word it removes for and its record; it starts no container.
    'package/mvm/cli-rust/src/podman/podman_destroy_answer.rs',
    // The Podman exec answer names the tool in its deadline sentence and hands one call to the runner; it starts no container.
    'package/mvm/cli-rust/src/podman/podman_exec_answer.rs',
    // The Podman list answer names the provider word it hands over and lists for; it starts no container.
    'package/mvm/cli-rust/src/podman/podman_list_answer.rs',
    // The command runner reads the Podman command variable and its default name; it runs only Podman commands.
    'package/mvm/cli-rust/src/podman/podman_command.rs',
    // The Podman exec tests run a stand-in and start no container.
    'package/mvm/cli-rust/tests/podman_exec.rs',
    // The two-command test runs two Podman stand-ins and starts no container.
    'package/mvm/cli-rust/src/podman/who_asked_tests.rs',
    // The shared caller library's control names Podman commands in its words and starts no container.
    'package/who-asked-for-a-command/core-rust/src/who_asked_tests.rs',
    // Lists every provider a machine record may name; `podman` is one of them.
    'package/mvm/cli-rust/src/files_and_records_of_this_computer/reading_provider_records.rs',
    // Lists every provider a machine record may name; `podman` is one of them.
    'package/mvm/cli-rust/src/files_and_records_of_this_computer/provider_record.rs',
    // Says for each provider whether it rents by the spot or on-demand; `podman` rents nothing.
    'package/mvm/cli/src/backend/rental-kind.ts',
    // The refusal of a normal user names `podman`, whose containers have no such account.
    'package/mvm/cli/src/backend/run-commit/normal-user.ts',
    'package/mvm/cli/src/backend/run-commit/run-commit-work-needs.ts',
    // The report of a run compares providers by key; `podman` is the key of the local containers.
    'package/mvm/cli/src/backend/run-report/run-report.ts',
    'package/mvm/cli/src/backend/run-report/run-summary-lines.ts',
    'package/mvm/cli/src/backend/ovh/images.ts',
    'package/github-actions-step/core/src/github-actions-step-support-program.ts',
    'package/monorepo-task/core-exec/src/github-actions-step-support.ts',
    'package/monorepo-task/core-exec/src/music-player-alpine-action-podman.ts',
    // The desktop app's task-definition tests compare BUILD wording and name `podman build` only in that test, starting no container.
    'package/music-player/desktop-app/src/task_definition_tests.rs',
    'package/monorepo-task/core-exec/src/playwright-build-context.ts',
    'package/monorepo-task/core-exec/src/playwright-image-logic.ts',
    'package/monorepo-task/core-exec/src/playwright-image-push.ts',
    'package/monorepo-task/core-exec/src/playwright-image.ts',
    'package/mutation-test/cli-cargo-mutants/src/constants.ts',
    'package/mutation-test/cli-cargo-mutants/src/fake-podman-fixture.ts',
    'package/mutation-test/cli-cargo-mutants/src/fake-programs.ts',
    'package/mutation-test/cli-cargo-mutants/src/podman.ts',
    'package/mutation-test/cli-cargo-mutants/src/unit-images.ts',
    'package/mutation-test/cli/src/host/image-context.ts',
    'package/test-container/core/src/command-deadline.ts',
    'package/test-container/core/src/native-fuzz-base-image.ts',
    'package/test-container/core/src/native-test-base-the-base-image.ts',
    'package/test-container/core/src/native-verification-process.ts',
    'package/test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts',
    'package/test-harness/core-matrix/src/bin/locked-rust-toolchain.ts',
    'package/test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts',
    'package/test-harness/core-matrix/src/cachyos-image-cli.ts',
    // Names images and writes the `--build-arg` that hands one to a build; the only program it runs is the dynamic loader.
    'package/cachyos-image/core/src/cachyos-image.ts',
    'package/test-harness/core-matrix/src/pnpm-store-mount.ts',
    'package/test-harness/core-matrix/src/locked-tool-build-arguments.ts',
  ].map((path,) => ({ path, role: 'reads' as const, }),),
  // What the README recordings of the two mutation tools run: a stand-in for `podman` that prints what a recording shows,
  // and the scenarios that put it on their own `PATH`. No container starts.
  ...[
    'package/mutation-test/cli-cargo-mutants/asset/readme/files/standin-podman-and-systemd-run.ts',
    'package/mutation-test/cli-cargo-mutants/asset/readme/launch-campaigns.scenario.ts',
    'package/mutation-test/cli-cargo-mutants/asset/readme/refuse-missing-image-tag.scenario.ts',
    'package/mutation-test/cli-cargo-mutants/asset/readme/unit-start-refused.scenario.ts',
    'package/mutation-test/cli/asset/readme/files/standin-podman.ts',
    'package/mutation-test/cli/asset/readme/preview-mutants.scenario.ts',
    'package/mutation-test/cli/asset/readme/run-a-package.scenario.ts',
  ].map((path,) => ({ path, role: 'reads' as const, }),),
  // Files that name the tool without starting a container: the container-limit chained-call reader names `podman` only in
  // its doc examples, the subagent driver's build config names its handler entry, its name and summary modules name or
  // describe the run's `podman` link, its cleanup runs only `podman ps` and `podman rm`, and its handler passes a run's
  // `podman` command to the account's manager without adding or removing limits; the matrix cell command runner takes the
  // program and arguments from its caller, which builds them from `containerLimitArguments` in `container.ts`.
  ...[
    // The chained-call reader names the program only in its doc examples.
    'package/container-limit/core/src/argument-text-of-chained-calls.ts',
    // The build config names the entry the run's `podman` link points at, in a comment and an input path.
    'package/pi-shared/subagent-driver/rolldown.node.config.ts',
    // This module names the program in prose while naming a run's container.
    'package/pi-shared/subagent-driver/src/a-container-name-of-a-run.ts',
    // This module names the program in prose while it finds the storage and sockets a run's container service needs; it runs no command.
    'package/pi-shared/subagent-driver/src/container-service-environment.ts',
    // This module names `podman start`, `run` and `cp` in prose while it sets how the manager ends a container service; it starts none.
    'package/pi-shared/subagent-driver/src/container-service-lifecycle.ts',
    // This module removes a run's containers with `podman ps` and `podman rm`; it starts none.
    'package/pi-shared/subagent-driver/src/containers-of-a-run-that-ended.ts',
    // This is the wrapper that hands a run's `podman` command to the account's manager; it passes the run's own words on.
    'package/pi-shared/subagent-driver/src/hand-a-podman-command-to-the-manager.ts',
    // This table holds the options podman accepts, so a command line can be read; it runs no command.
    'package/pi-shared/subagent-driver/src/options-a-podman-command-accepts.data.ts',
    // This reader finds the containers a run's `podman stop`, `kill` or `rm` names; it runs no command.
    'package/pi-shared/subagent-driver/src/reading-the-options-of-a-podman-lifecycle-command.ts',
    // This reader splits a run's `podman` command line into its words; it runs no command.
    'package/pi-shared/subagent-driver/src/reading-the-words-of-a-podman-command.ts',
    // This guard refuses a run's `podman` command that reaches the containers of others; it starts no container.
    'package/pi-shared/subagent-driver/src/refusal-of-a-podman-command-that-reaches-the-containers-of-others.ts',
    // This module asks which containers a command would reach, with `podman ps`; it starts none.
    'package/pi-shared/subagent-driver/src/the-containers-a-podman-command-reaches.ts',
    // This module names the containers a command line reaches; it starts none.
    'package/pi-shared/subagent-driver/src/the-containers-of-a-podman-command.ts',
    // This module reads the account podman path from the launcher's record and names podman in prose only.
    'package/pi-shared/subagent-driver/src/the-account-podman-of-a-run.ts',
    // This is the linter's copy of the release workflow of the music player, read as text by its tests.
    'package/linter/monochromatic-lint/fixtures/music-player-release.yml',
    // This module links the run's `podman` name and names the handler entry; it runs no command.
    'package/pi-shared/subagent-driver/src/podman-for-a-run.ts',
    // This launcher names the run's `podman` in a comment while putting it on the run's `PATH`.
    'package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts',
    // This module's request type names the `podman` its `PATH` hold, in a comment only.
    'package/pi-shared/subagent-driver/src/unit-request-of-a-start.ts',
    // This module imports the `podman` folder name and names the run's `podman` in a comment only.
    'package/pi-shared/subagent-driver/src/write-summary.ts',
    // The daily update's backend list and probes look for the `podman` executable without running it.
    'package/monorepo-task/core-exec/src/daily-update-image-backends.ts',
    'package/monorepo-task/core-exec/src/daily-update-image-machine-probe.ts',
    // The update unit runs `mvm update`, whose own files are listed here; it names `podman` in a doc example.
    'package/monorepo-task/core-exec/src/daily-update-image-unit.ts',
    // This module reads and writes failure records, and names `podman` in doc examples only.
    'package/monorepo-task/core-exec/src/daily-update-image-update-failures.ts',
    // This fixture writes a stand-in `podman` that only exits.
    'package/monorepo-task/core-exec/src/daily-update-whole-path-mvm-fixture.ts',
    // This launcher names the run's `podman` in a comment while putting it on the run's `PATH`.
    'package/pi-shared/subagent-driver/src/starting-a-pi-run-in-a-worktree.ts',
    // This check runs the ZFS recipe with a stand-in `podman`; no container starts.
    'package/zfs/request-to-openzfs-kernel-device/e2e/the-zfs-add-tests-build.check.ts',
    // This part of that check reads the calls its stand-in `podman` wrote down; no container starts.
    'package/zfs/request-to-openzfs-kernel-device/e2e/the-zfs-add-tests-build-check-build-step-claims.ts',
    // This part of that check writes the stand-in `podman`, which only records its arguments.
    'package/zfs/request-to-openzfs-kernel-device/e2e/the-zfs-add-tests-build-check-stands.ts',
    // The generic cell command runner takes the program and arguments from its caller, which bounds them.
    'package/test-harness/core-matrix/src/running-one-cell-command.ts',
    // Names the folder an image build keeps its temporary files in; it starts no program.
    'package/test-harness/core-matrix/src/image-build-temporary-folder.ts',
  ].map((path,) => ({ path, role: 'reads' as const, }),),
  // The Rust sources that name the tool. `podman-shadow lean`'s real Podman is the one place a Rust program runs it:
  // it runs `info`, `images`, `ps`, `rmi`, `volume ls`, `volume rm` and the `rm` and `inspect` of one thing through a
  // command whose arguments its callers build, and starts no container. The tests of the reader and of a whole pass
  // write a stand-in program named `podman` in a scratch folder under the build directory, so they start nothing
  // either. The cleanup's tests drive a fake Podman, hold a sample source line whose `podman build` is text and write a
  // made-up `podman build` process (`SAMPLE_COMMAND_LINES`), and the run's mechanism labels of `cargo-shadow` name no
  // start. The bounded runs under the real Podman wait for a command their callers build, `systemctl` and `loginctl` of
  // `service-install` among them.
  ...[
    'package/podman-shadow/cli/src/lean/podman_cleanup_tests.rs',
    'package/podman-shadow/cli/src/lean/podman_real.rs',
    'package/podman-shadow/cli/src/lean/podman_real_tests.rs',
    'package/podman-shadow/cli/src/lean/podman_real/stopped_containers.rs',
    'package/podman-shadow/cli/src/lean/podman_nameless_tests.rs',
    'package/podman-shadow/cli/src/lean/podman_stopped_tests.rs',
    // `podman-shadow` is started as `podman` and becomes the real one with the words of whoever called it, who bounds
    // what they start. Its own only call is `podman ps --quiet`; its tests write a stand-in `podman`.
    'package/podman-shadow/cli/Cargo.toml',
    'package/podman-shadow/cli/src/arguments_that_move_storage.rs',
    'package/podman-shadow/cli/src/cli.rs',
    'package/podman-shadow/cli/src/constants.rs',
    'package/podman-shadow/cli/src/execute.rs',
    'package/podman-shadow/cli/src/guard.rs',
    'package/podman-shadow/cli/src/guard_tests.rs',
    'package/podman-shadow/cli/src/identity.rs',
    'package/podman-shadow/cli/src/lib.rs',
    'package/podman-shadow/cli/src/lookup.rs',
    'package/podman-shadow/cli/src/main.rs',
    'package/podman-shadow/cli/src/options.rs',
    'package/podman-shadow/cli/src/podman_calls_that_leave_things.rs',
    'package/podman-shadow/cli/src/podman_calls_that_leave_things_tests.rs',
    'package/podman-shadow/cli/src/podman_option_scans.rs',
    'package/podman-shadow/cli/src/podman_words.rs',
    'package/podman-shadow/cli/src/remembered_call_on_the_persons_storage.rs',
    'package/podman-shadow/cli/src/remembered_checkout_on_its_mount.rs',
    'package/podman-shadow/cli/src/remembered_checkout_on_its_mount_tests.rs',
    'package/podman-shadow/cli/src/remembered_checkout_on_its_real_mount_tests.rs',
    'package/podman-shadow/cli/src/remembered_checkout_record.rs',
    'package/podman-shadow/cli/src/remembered_checkouts.rs',
    'package/podman-shadow/cli/src/shim.rs',
    'package/podman-shadow/cli/src/storage_of_the_person.rs',
    'package/podman-shadow/cli/src/system_commands.rs',
    // The program and its step over pause processes name the tool; the step reads `/proc` and runs no program.
    'package/podman-shadow/cli/src/lean/automatic_cleaning.rs',
    'package/podman-shadow/cli/src/lean/command.rs',
    'package/podman-shadow/cli/src/lean/pause_processes.rs',
    'package/podman-shadow/cli/src/lean/pause_processes/identity.rs',
    'package/podman-shadow/cli/src/lean/pause_processes_tests.rs',
    'package/podman-shadow/cli/src/lean/pass_tests.rs',
    // Reads `/proc` and the words of a call to tell whether Podman's pause note is out of reach; it runs no program
    // and starts no container.
    'package/podman-shadow/cli/src/pause_process_out_of_reach/reaching_the_pause_process.rs',
    'package/podman-shadow/cli/src/pause_process_out_of_reach/which_calls_need_the_pause_process.rs',
    // Runs the Podman commands its callers name, each within a time limit: it asks, lists and removes, and no
    // caller runs, creates or builds.
    'package/podman-shadow/cli/src/lean/podman_real/bounded_calls.rs',
    // Reads `/proc` to find builds that are running, `podman build` among them; it runs no program.
    'package/podman-shadow/cli/src/lean/podman_cleanup/running_builds.rs',
  ].map((path,) => ({ path, role: 'reads' as const, }),),
  // The container tools that moved from TypeScript to Rust, `cargo-shadow`'s container test run and mvm's Podman route.
  // These build a `run` or `create` line and take the shared limits themselves.
  ...[ 
    // Starts one disposable container with the systemd user manager of the contained scenarios, bounded by its own
    // cpus, memory, pids and disk weight.
    'package/podman-shadow/cli/tests/support/service_manager_container.rs',
    'package/cargo-shadow/cli/bin/test-suite.ts',
    'package/mvm/cli/src/backend/podman/create.ts',
    // Answers the plain Podman create and hands the create words with the shared disk-weight options to its runner.
    'package/mvm/cli-rust/src/podman/words.rs',
    // Runs a compile in a container on a machine rented for it alone, bounded by what the machine was asked to have.
    'package/mvm/cli/src/dev-tools-compiled-program-build-providers.ts',
    'package/terminal-recording/recorder/src/environment-arguments.ts',
    'package/git-policy/cli.container-tests/src/base_image_command_build_test_image.rs',
    'package/git-policy/cli.container-tests/src/base_image_command_download_control.rs',
    'package/git-policy/cli.container-tests/src/concurrent_image_actions.rs',
    'package/git-policy/cli.container-tests/src/gate_checks_test_base_download_control.rs',
    // Builds the image of the gate's program and compiles the program in it, on the computer the gate is started on.
    'package/git-policy/cli.container-tests/src/remote_ready_program_build.rs',
    // Its own start runs `true` with the disk weight and no other bound, on purpose: it asks whether the machine's
    // kernel takes the weight, so the weight is what may make it fail.
    'package/git-policy/cli.container-tests/src/remote_verdict_preparation.rs',
    'package/git-policy/cli.container-tests/src/service_manager_proof_machine.rs',
    'package/git-policy/cli.e2e/src/check_guest_forced_act_libtest_binary.rs',
  ].map((path,) => ({ path, role: 'starts' as const, }),),
  // These build images and bound the build.
  ...[
    'package/git-policy/cli.container-tests/src/base_image_command_derived.rs',
    'package/git-policy/cli.container-tests/src/gate_checks_test_base_image.rs',
    'package/git-policy/cli.container-tests/src/gate_live_build_test_image.rs',
    'package/git-policy/cli.container-tests/src/remote_prepare_gate_images.rs',
    'package/git-policy/cli.container-tests/src/remote_prepare_gate_images_derived.rs',
    'package/git-policy/cli.container-tests/src/test_container_workflow_image.rs',
    'package/mvm/cli/src/backend/podman/dev-tools-image.ts',
  ].map((path,) => ({ path, role: 'builds' as const, }),),
  // These compute the limits, or put the limits their caller computed on a `run`, `create` or `build` line.
  ...[
    'package/git-policy/cli.container-tests/src/container_image_gate_limits.rs',
    'package/git-policy/cli.container-tests/src/fuzz_command_bounds.rs',
    'package/git-policy/cli.container-tests/src/fuzz_command_build.rs',
    'package/git-policy/cli.container-tests/src/fuzz_command_compile.rs',
    'package/git-policy/cli.container-tests/src/fuzz_command_run.rs',
    'package/git-policy/cli.container-tests/src/fuzz_command_run_image.rs',
    'package/git-policy/cli.container-tests/src/fuzz_options_images.rs',
    'package/git-policy/cli.container-tests/src/gate_child_container.rs',
    'package/git-policy/cli.container-tests/src/gate_git_release_line.rs',
    'package/git-policy/cli.container-tests/src/remote_prepare_gate_images_bounds.rs',
    'package/git-policy/cli.container-tests/src/remote_verdict_program.rs',
    'package/git-policy/cli.container-tests/src/test_container_workflow.rs',
    'package/git-policy/cli.mutation/src/planted_guards_commands.rs',
    'package/mutation-test/cli-cargo-mutants/src/container_options_limits.rs',
    'package/terminal-recording/recorder/src/environment.ts',
  ].map((path,) => ({ path, role: 'passes-limits' as const, }),),
  // These start no new container: they inspect, pull, tag, list, copy, stop or remove, run a command in a container that
  // another file started, start one another file already created with its limits, stand in for the tool in a test, or
  // name it in a message or a comment.
  ...[
    'package/async-prompt/cli/src/reading_what_is_known_at_once/reading_the_container_name.rs',
    'package/cargo-shadow/cli/src/test_task_endings_tests.rs',
    'package/git-policy/cli.container-tests/src/base_image_command_fuzz.rs',
    'package/git-policy/cli.container-tests/src/base_image_command_process.rs',
    'package/git-policy/cli.container-tests/src/base_image_command_store.rs',
    'package/git-policy/cli.container-tests/src/bin/base_image_command_podman_stand_in.rs',
    'package/git-policy/cli.container-tests/src/bin/concurrent_image_program_stand_in.rs',
    'package/git-policy/cli.container-tests/src/bin/fuzz_command_stand_in.rs',
    'package/git-policy/cli.container-tests/src/bin/gate_live_build_stand_in.rs',
    'package/git-policy/cli.container-tests/src/bin/gate_live_pair_stand_in.rs',
    'package/git-policy/cli.container-tests/src/bin/gate_live_wrapper_stand_in.rs',
    'package/git-policy/cli.container-tests/src/bin/gate_scope_stand_in.rs',
    'package/git-policy/cli.container-tests/src/bin/remote_verification_program_stand_in.rs',
    'package/git-policy/cli.container-tests/src/bin/test_container_workflow_library_probe.rs',
    'package/git-policy/cli.container-tests/src/concurrent_image_request.rs',
    'package/git-policy/cli.container-tests/src/fuzz_command_base_image.rs',
    'package/git-policy/cli.container-tests/src/fuzz_command_process.rs',
    'package/git-policy/cli.container-tests/src/gate_checks_test_base_layers.rs',
    'package/git-policy/cli.container-tests/src/gate_checks_test_base_layers_tests.rs',
    // Names the podman build option in an error sentence while mounting the shared wrapper; it starts nothing.
    'package/git-policy/cli.container-tests/src/pacman_mirror_retry_wrapper_mount.rs',
    'package/git-policy/cli.container-tests/src/gate_child_container_id_file.rs',
    'package/git-policy/cli.container-tests/src/gate_live_build_image_cleanup.rs',
    'package/git-policy/cli.container-tests/src/gate_live_build_types.rs',
    'package/git-policy/cli.container-tests/src/gate_live_wrapper_configuration.rs',
    'package/git-policy/cli.container-tests/src/gate_live_wrapper_evidence.rs',
    'package/git-policy/cli.container-tests/src/gate_live_wrapper_image.rs',
    'package/git-policy/cli.container-tests/src/gate_live_wrapper_tests.rs',
    'package/git-policy/cli.container-tests/src/gate_manifest.rs',
    'package/git-policy/cli.container-tests/src/gate_manifest_fixture_root.rs',
    'package/git-policy/cli.container-tests/src/gate_podman_shadow_record.rs',
    'package/git-policy/cli.container-tests/src/gate_podman_shadow_record_tests.rs',
    'package/git-policy/cli.container-tests/src/gate_profile_constants.rs',
    'package/git-policy/cli.container-tests/src/gate_profile_podman_command.rs',
    'package/git-policy/cli.container-tests/src/gate_profile_podman_report.rs',
    'package/git-policy/cli.container-tests/src/gate_profile_records.rs',
    'package/git-policy/cli.container-tests/src/gate_profile_syscall_profile.rs',
    'package/git-policy/cli.container-tests/src/gate_scope_image_retention.rs',
    'package/git-policy/cli.container-tests/src/gate_scope_replaced_image.rs',
    'package/git-policy/cli.container-tests/src/image_retention_container_id_file.rs',
    'package/git-policy/cli.container-tests/src/image_retention_image_names.rs',
    'package/git-policy/cli.container-tests/src/remote_prepare_gate_images_context.rs',
    'package/git-policy/cli.container-tests/src/remote_prepare_gate_images_failed_build.rs',
    'package/git-policy/cli.container-tests/src/remote_prepare_gate_images_pull.rs',
    'package/git-policy/cli.container-tests/src/remote_prepare_podman_shadow_lines.rs',
    // Reads the command lines the program's build records; it starts nothing.
    'package/git-policy/cli.container-tests/src/remote_ready_program_build_tests.rs',
    // Removes the build container of a gate that ended early.
    'package/git-policy/cli.container-tests/src/remote_ready_program_thread.rs',
    'package/git-policy/cli.container-tests/src/remote_verdict_production_program.rs',
    'package/git-policy/cli.container-tests/src/remote_verdict_program_operations.rs',
    'package/git-policy/cli.container-tests/src/service_manager_proof_command_runner.rs',
    'package/git-policy/cli.container-tests/src/service_manager_proof_constants.rs',
    'package/git-policy/cli.container-tests/src/service_manager_proof_context.rs',
    'package/git-policy/cli.container-tests/src/service_manager_proof_install_parts.rs',
    'package/git-policy/cli.container-tests/src/service_manager_proof_scenario.rs',
    'package/git-policy/cli.container-tests/src/stand_in_program_that_only_exits.rs',
    'package/git-policy/cli.container-tests/src/stand_in_program_that_only_exits_tests.rs',
    'package/git-policy/cli.container-tests/src/test_container_workflow_base_layers.rs',
    'package/git-policy/cli.container-tests/src/test_container_workflow_driver.rs',
    'package/git-policy/cli.container-tests/src/test_container_workflow_standin_other_roles.rs',
    'package/git-policy/cli.container-tests/src/test_container_workflow_standin_podman.rs',
    'package/git-policy/cli.e2e/src/bin/check_guest_forced_act_stand_in.rs',
    'package/git-policy/cli.mutation/src/bin/run_parallel_git_commands_inert_program.rs',
    'package/git-policy/cli.mutation/src/lib.rs',
    'package/git-policy/cli.mutation/src/planted_controls_command_host.rs',
    'package/git-policy/cli.mutation/src/planted_guards_host.rs',
    'package/git-policy/cli.mutation/src/planted_guards_run_control.rs',
    'package/git-policy/cli.mutation/src/run_parallel_git_commands_shared_launcher.rs',
    'package/mutation-test/cli-cargo-mutants/src/bin/mutation_launcher_fixture.rs',
    'package/mutation-test/cli-cargo-mutants/src/mutation_units_images.rs',
    'package/mutation-test/cli-cargo-mutants/src/mutation_units_podman.rs',
    'package/mvm/cli/src/backend/container-routes/unsupported-clone.ts',
    'package/mvm/cli/src/backend/disk-size-providers.ts',
    'package/mvm/cli/src/backend/asks-each-place-in-turn/chain-types.ts',
    'package/mvm/cli/src/backend/asks-each-place-in-turn/create-container-local-step.ts',
    'package/mvm/cli/src/backend/asks-each-place-in-turn/create-failure-kinds.ts',
    'package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-chain.ts',
    'package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-disk-providers.ts',
    'package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-local-admission.ts',
    'package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-ports.ts',
    'package/mvm/cli/src/backend/local-container-toolchain.ts',
    'package/mvm/cli/src/backend/podman/config.ts',
    'package/mvm/cli/src/backend/podman/index.ts',
    'package/mvm/cli/src/backend/podman/lifecycle.ts',
    'package/mvm/cli/src/backend/podman/runner.ts',
    'package/mvm/cli/src/backend/provider-record-types.ts',
    'package/mvm/cli/src/backend/run-commit/backend-run-commit-port.ts',
    'package/mvm/cli/src/backend/run-commit/no-machine-refusal.ts',
    'package/mvm/cli/src/backend/types.ts',
    'package/mvm/cli/src/backend/podman/default-image.ts',
    'package/mvm/cli/src/backend/podman/dev-tools-image-bake-start.ts',
    'package/mvm/cli/src/backend/podman/image-of-a-name.ts',
    'package/mvm/cli/src/dev-tools-exports.ts',
    'package/mvm/cli/src/dev-tools-podman-image.unit.test.ts',
    'package/mvm/cli/src/dev-tools-template-releases.ts',
    'package/mvm/dev-tools-recipe/src/dev-tools-recipe-guest-lines.ts',
    'package/mvm/dev-tools-recipe/src/toolchain-pins.ts',
    'package/mvm/cli/src/fixture.fake-podman.ts',
    'package/mvm/cli/src/image-private-material-scan.ts',
    'package/mvm/cli/src/priority-of-an-image-bake.ts',
    'package/pi-shared/subagent-driver/src/the-run-unit-of-a-hand-over.ts',
    'package/terminal-recording/recorder/src/environment-process.ts',
    // Commands inside the container of a recording that needs a service manager. Its start gets the arguments that
    // `environment-arguments.ts` built, limits included.
    'package/terminal-recording/recorder/src/container-service-manager-commands.ts',
    'package/terminal-recording/recorder/src/container-service-manager-run.ts',
    // The arguments and the tag of the recording image. The shared image builder starts the build with the limits that
    // the `image.build` task hands it.
    'package/terminal-recording/recorder/src/recording-image-build-arguments.ts',
    'package/terminal-recording/recorder/src/recording-image.ts',
  ].map((path,) => ({ path, role: 'reads' as const, }),),
  // The wrapper crate's three test files, each named by its own file's name rather than by its folder: the crate's split
  // moves the folder of every source file and a file keeps its name through that move.
  ...[
    'earlier_service_process_look_tests',
    'the_never_end_set_tests',
    'the_unit_a_two_force_removal_reads_tests',
  ].map((module,) => ({ path: sourceFileOfModule(module,), role: 'reads' as const, }),),
];

/**
 Package task files that run cargo clippy in a container, with the words that show each hands the lint the repository
 root `clippy.toml`.

 Clippy starts its configuration lookup in `CLIPPY_CONF_DIR`, else `CARGO_MANIFEST_DIR`, and walks up the directories
 from there (`doc/troubleshooting/clippy-toml-unstable-note.md`). A container that mounts only the package directory at
 `/work` therefore finds no `clippy.toml`, and the fleet-wide `disallowed-methods` ban, which lives only in the root
 file, silently stops applying: each crate's `[lints.clippy] disallowed_methods = "deny"` only switches that ban on
 (issue 1756).
 */
const CONTAINER_LINT_CONFIG_SITES: readonly { readonly path: string; readonly markers: readonly string[]; }[] = [
  // The IDE's task file hands the path to `bin/run-bounded.ts`, which mounts it read-only at `/clippy-conf/clippy.toml`
  // and names it in the container's environment; each file is where the path is resolved, so that is its word.
  { path: 'package/ide/app/BUILD', markers: ['../../../clippy.toml',], },
  { path: 'package/music-player/desktop-app/BUILD', markers: ['../../../clippy.toml',], },
  { path: 'package/nested-wayland-session/cli/BUILD', markers: ['CLIPPY_CONF_DIR=/clippy-conf',], },
];

/**
 Package task files whose container cargo lint reads the repository root `clippy.toml` from an image that a build stages
 it into, with the words that show the staging.

 The linter's Clippy runs against a mount-free snapshot image, so a bind mount cannot reach it: `bin/test-container.ts`
 copies the root file into the build context and `test.Containerfile` copies it to `/work/clippy.toml`, where Clippy
 finds it above the crate it lints.
 */
const IMAGE_STAGED_LINT_CONFIG_SITES: readonly {
  readonly path: string;
  readonly stager: string;
  readonly image: string;
  readonly marker: string;
}[] = [
  {
    path: 'package/linter/monochromatic-lint/BUILD',
    stager: 'package/linter/monochromatic-lint/bin/test-container.ts',
    image: 'package/linter/monochromatic-lint/test.Containerfile',
    marker: 'COPY clippy.toml /work/clippy.toml',
  },
];

/**
 Folders the scan skips: documents, paused packages, and this package's own fixtures for the readers it tests.

The fixture folder holds Rust sources that state one answer each for the reader (`rust-sources-in-the-scan.unit.test.ts`);
a fixture is not a program of this repository, so the ledger lists none of them.
 */
const SKIPPED_FOLDERS: readonly string[] = [
  'doc/',
  'package-paused/',
  'package/container-limit/core/src/rust-source-fixtures/',
];

/**
 Path fragments of tests, goldens and fixtures the scan skips.
 */
const SKIPPED_FRAGMENTS: readonly string[] = [
  '/golden/',
  '/tests/',
  '.test.ts',
];

/**
 The retired package task mirror file name, skipped until those files are deleted.
 */
const RETIRED_PACKAGE_TASK_FILE_NAME = ['task', '.ts',].join('',);

/**
 Extensions of files that can hold a command: those whose comment syntax the scan knows.
 */
const SCANNED_EXTENSIONS: readonly string[] = [...SOURCE_LANGUAGE_BY_EXTENSION.keys(),];

/**
 Quote characters that can wrap a program name.
 */
const QUOTES: readonly string[] = [
  '\'',
  '"',
  '`',
];

/**
 Words that show a cargo clippy argument list, quoted as a program argument.
 */
const CLIPPY_ARGUMENT_WORDS: readonly string[] = QUOTES.map((quote,) => `${quote}clippy${quote}`,);

/**
 Container programs the scan looks for.
 */
const PROGRAMS: readonly string[] = [
  'podman',
  'docker',
];

/**
 Verbs after a program name that start a container or build an image.
 */
const VERBS: readonly string[] = [
  'run',
  'create',
  'build',
];

/**
 Whether a path is one the scan skips.

 @param path - repository-relative path

 @returns true for documents, paused packages, tests, goldens, Containerfiles and files whose extension holds no command

 @example
 ```ts
 const skip = isSkipped('doc/x.md');
 ```
 */
function isSkipped(path: string,): boolean {
  if (SKIPPED_FOLDERS.some((folder,) => path.startsWith(folder,),))
    return true;
  if (SKIPPED_FRAGMENTS.some((fragment,) => path.includes(fragment,),))
    return true;
  if (basename(path,) === RETIRED_PACKAGE_TASK_FILE_NAME)
    return true;
  if ((path.split('/',).at(-1,) ?? '').startsWith('Containerfile',))
    return true;
  return !SCANNED_EXTENSIONS.some((extension,) => path.endsWith(extension,),);
}

/**
 Whether a text names `podman` or `docker` as a program: quoted as an argument, as a command line, or as a helper call.

 @param text - file text

 @returns true when a program is named

 @example
 ```ts
 const names = namesProgram("spawn('podman', ['run'])");
 ```
 */
function namesProgram(text: string,): boolean {
  return PROGRAMS.some((program,) => {
    if (QUOTES.some((quote,) => text.includes(`${quote}${program}${quote}`,),))
      return true;
    if (text.includes(`${program}([`,))
      return true;
    return VERBS.some((verb,) => text.includes(`${program} ${verb}`,),);
  },);
}

/**
 Texts already read, so the checks that read the same file do not read it again.

 The scan reads a file once per test and once more for each name it follows into a module, and the repository holds
 files of a megabyte.
 */
const textsRead = new Map<string, string>();

/**
 The text each name of a file declares, keyed by path, so the starts of one file share one pass over it.
 */
const definitionsRead = new Map<string, ReadonlyMap<string, string>>();

/**
 The text each name a file declares stands for, computed once per file.

 @param parameters - the repository-relative path of the file

 @returns one entry per declared name, mapped to the text of its initializer or body

 @example
 ```ts
 const definitions = definitionsOf({ path: 'BUILD' });
 ```
 */
function definitionsOf({ path, }: {
  readonly path: string;
},): ReadonlyMap<string, string> {
  /**
   The index computed for this file earlier in the run, when it was computed already.
   */
  const earlier = definitionsRead.get(path,);
  if (earlier !== undefined)
    return earlier;
  /**
   The language whose comment syntax the file holds, when its extension holds one.
   */
  const language = SOURCE_LANGUAGE_BY_EXTENSION.get(extensionOf(path,),);
  /**
   The index itself, which stays empty for a path no start can be written in.
   */
  const definitions = language === undefined
    ? new Map<string, string>()
    : definedTextByName({
      blankedSourceText: stripSourceComments({ text: textOf(path,), language, },),
    },);
  definitionsRead.set(path, definitions,);
  return definitions;
}

/**
 Text of a tracked file.

 @param path - repository-relative path

 @returns the file's text

 @throws When the path names no file

 @example
 ```ts
 const text = textOf('BUILD');
 ```
 */
function textOf(path: string,): string {
  /**
   Text read earlier in this run, when the file has been read already.
   */
  const earlier = textsRead.get(path,);
  if (earlier !== undefined)
    return earlier;
  /**
   The file's text, kept for the reads that follow.
   */
  const text = readFileSync(
    join(
      repositoryRoot,
      path,
    ),
    'utf8',
  );
  textsRead.set(path, text,);
  return text;
}

/**
 Tracked files that name a container program.

 @returns repository-relative paths

 @example
 ```ts
 const files = filesNamingAContainerProgram();
 ```
 */
function filesNamingAContainerProgram(): readonly string[] {
  return trackedFiles
    .filter((path,) => !isSkipped(path,),)
    .filter((path,) => namesProgram(textOf(path,),),);
}

/**
 The words each role requires one of; `reads` requires none.
 */
const markersByRole: Readonly<Record<Role, readonly string[]>> = {
  'starts': STARTS_MARKERS,
  'hosted-runner': HOSTED_RUNNER_MARKERS,
  'builds': BUILDS_MARKERS,
  'passes-limits': PASSES_MARKERS,
  'reads': [],
};

/**
 The words a role requires one of.

 @param role - the entry's role

 @returns the words, or an empty list when the role requires none

 @example
 ```ts
 const words = markersOf('starts');
 ```
 */
function markersOf(role: Role,): readonly string[] {
  return markersByRole[role];
}

/**
 One start whose own argument list holds no word that shows where its limits come from.
 */
type UncoveredStart = {
  /**
   Repository-relative path of the file that starts the container.
   */
  readonly path: string;
  /**
   Line of the program name in that file.
   */
  readonly line: number;
  /**
   Argument text that reaches the program.
   */
  readonly argvText: string;
};

/**
 The extension a path ends with, which is the last dot and whatever follows it.

 @param path - repository-relative path

 @returns the extension, dot included, or the empty string when the path holds no dot

 @example
 ```ts
 const extension = extensionOf('BUILD');
 ```
 */
function extensionOf(path: string,): string {
  for (let index = path.length - 1; index >= 0; index -= 1) {
    if (path[index] === '.')
      return path.slice(index,);
  }
  return '';
}

/**
 Words that show a start's own argument list takes the limits.

 A start whose arguments a builder returns has no verb here, so either bound answers for it.

 @param start - the start to find the words for

 @returns the words, any one of which shows where the start's limits come from

 @example
 ```ts
 const markers = markersReaching(start);
 ```
 */
function markersReaching(start: ContainerStartInvocation,): readonly string[] {
  if (start.verb === 'build')
    return [...BUILDS_MARKERS, ...PASSES_MARKERS,];
  if ((start.verb === 'run') || (start.verb === 'create'))
    return [...STARTS_MARKERS, ...PASSES_MARKERS,];
  return [...STARTS_MARKERS, ...BUILDS_MARKERS, ...PASSES_MARKERS,];
}

/**
 The definitions a file's imports give its names, read one module deep into the file each import names.

 A start can spread a builder an adjacent module exports (`...buildBounds`), so a name the file does not declare
 itself is read from the module its import names. A package specifier is not followed: this ledger reads the
 repository's own files.

 @param path - the repository-relative path of the importing file

 @returns the text each imported name stands for in the module its import names, for the names this repository's files
   answer

 @example
 ```ts
 const imported = importedDefinitionsOf({ path: 'package/x/bin/build.ts' });
 ```
 */
function importedDefinitionsOf({ path, }: {
  readonly path: string;
},): ReadonlyMap<string, string> {
  const imported = new Map<string, string>();
  /**
   The importing file's own language, when its extension holds one.
   */
  const language = SOURCE_LANGUAGE_BY_EXTENSION.get(extensionOf(path,),);
  if (language === undefined)
    return imported;
  /**
   Each imported name of the file, with the module its import names.
   */
  const modules = importedModuleByName({ text: textOf(path,), language, },);
  for (const [name, specifier,] of modules) {
    if (!specifier.startsWith('.',))
      continue;
    /**
     Repository-relative path of the module the import names.
     */
    const modulePath = normalize(join(dirname(path,), specifier,),);
    /**
     Whether the module is a file of this repository that a start can be written in.
     */
    const readable = SOURCE_LANGUAGE_BY_EXTENSION.has(extensionOf(modulePath,),)
      && existsSync(join(repositoryRoot, modulePath,),);
    if (!readable)
      continue;
    /**
     The text the module gives that name.
     */
    const text = definitionsOf({ path: modulePath, },).get(name,);
    if (text !== undefined)
      imported.set(name, text,);
  }
  return imported;
}

/**
 Each start in the repository whose own argument list holds no word that shows where its limits come from.

 @returns one entry per such start, in ledger order then line order

 @example
 ```ts
 const uncovered = uncoveredStarts();
 ```
 */
function uncoveredStarts(): readonly UncoveredStart[] {
  const uncovered: UncoveredStart[] = [];
  for (const { path, } of ledger) {
    /**
     The language whose comment syntax the file holds, when its extension holds one.
     */
    const language = SOURCE_LANGUAGE_BY_EXTENSION.get(extensionOf(path,),);
    if (language === undefined)
      continue;
    /**
     The file's text.
     */
    const text = textOf(path,);
    /**
     The definitions the file's imports give its names, from the modules beside it.
     */
    const importedDefinitions = importedDefinitionsOf({ path, },);
    /**
     The text each name the file declares stands for.
     */
    const definitions = definitionsOf({ path, },);
    for (const start of containerStartInvocations({ text, language, importedDefinitions, },)) {
      /**
       The start's own argument text, with the text of every binding and builder it names.
       */
      const reaching = argumentTextWithBoundInitializers({ argumentText: start.argvText, definitions, importedDefinitions, },);
      if (markersReaching(start,).some((marker,) => reaching.includes(marker,),))
        continue;
      uncovered.push({
        path,
        line: start.line,
        argvText: start.argvText,
      },);
    }
  }
  return uncovered;
}

/**
 One uncovered start, written for a failure message.

 @param start - the start to describe

 @returns the file, the line and the argument text that reaches the program

 @example
 ```ts
 const line = describeUncoveredStart(start);
 ```
 */
function describeUncoveredStart({ path, line, argvText, }: UncoveredStart,): string {
  return `${path}:${String(line,)} ${argvText.trim().replaceAll('\n', ' ',).slice(0, 160,)}`;
}

/**
 Whether a start is the one a sample command line entry names.

 @param start - the start the scan found

 @param sample - the entry to hold it against

 @returns true when both the file and the argument list are the entry's

 @example
 ```ts
 const excused = SAMPLE_COMMAND_LINES.some((sample,) => isSampleCommandLine({ start, sample, },),);
 ```
 */
function isSampleCommandLine({ start, sample, }: {
  readonly start: UncoveredStart;
  readonly sample: { readonly path: string; readonly argvText: string; };
},): boolean {
  return (start.path === sample.path) && (start.argvText.trim() === sample.argvText);
}

/**
 Package task files the ledger lists that pass a cargo clippy argument to a container program.

 @returns repository-relative paths

 @example
 ```ts
 const files = packageTaskFilesRunningAContainerLint();
 ```
 */
function packageTaskFilesRunningAContainerLint(): readonly string[] {
  return ledger
    .map((entry,) => entry.path,)
    .filter((path,) => path.endsWith('/BUILD',))
    .filter((path,) => textOf(path,)
      .split('\n',)
      .some((line,) => namesProgram(line,)
        && CLIPPY_ARGUMENT_WORDS.some((word,) => line.includes(word,),)),);
}

await describe({
  name: 'the container start sites ledger',
  children: [
    it({
      name: 'lists every tracked file that names podman or docker as a program',
      fn: async () => {
        /**
         Listed paths.
         */
        const listed = new Set(ledger.map((entry,) => entry.path,),);
        expect(filesNamingAContainerProgram().filter((path,) => !listed.has(path,),),).toEqual([],);
      },
    },),
    it({
      name: 'lists only files that exist',
      fn: async () => {
        for (const { path, } of ledger)
          expect(() => textOf(path,),).not.toThrow();
      },
    },),
    it({
      name: 'lists no file twice',
      fn: async () => {
        expect(new Set(ledger.map((entry,) => entry.path,),).size,).toBe(ledger.length,);
      },
    },),
    it({
      name: 'shows the limits in every file that starts a container, builds an image or hands limits on',
      fn: async () => {
        /**
         Entries whose role requires a marker and whose file lacks it.
         */
        const missing = ledger.filter(({ path, role, },) => {
          /**
           Words of the role.
           */
          const markers = markersOf(role,);
          /**
           Text of the entry's file.
           */
          const text = textOf(path,);
          if (markers.length === 0)
            return false;
          return !markers.some((marker,) => text.includes(marker,),);
        },).map((entry,) => entry.path,);
        expect(missing,).toEqual([],);
      },
    },),
    it({
      name: 'shows the limits in each start the file writes, not only somewhere in the file',
      fn: async () => {
        /**
         Paths whose unbounded start waits on a size decision of the owner.
         */
        const waitingOnADecision = new Set(UNBOUNDED_SITE_DECISIONS.map((entry,) => entry.path,),);
        expect(
          uncoveredStarts()
            .filter((start,) => !waitingOnADecision.has(start.path,),)
            .filter((start,) => !SAMPLE_COMMAND_LINES.some((sample,) => isSampleCommandLine({ start, sample, },),),)
            .map(describeUncoveredStart,),
        ).toEqual([],);
      },
    },),
    it({
      name: 'keeps a listed size decision only while a start there still has no bound',
      fn: async () => {
        /**
         Starts whose own argument list holds no word that shows where their limits come from.
         */
        const uncovered = uncoveredStarts();
        for (const { path, } of UNBOUNDED_SITE_DECISIONS)
          expect(uncovered.some((start,) => start.path === path,),).toBe(true,);
      },
    },),
    it({
      name: 'keeps a sample command line entry only while exactly one start reads as it says',
      fn: async () => {
        /**
         Starts whose own argument list holds no word that shows where their limits come from.
         */
        const uncovered = uncoveredStarts();
        for (const sample of SAMPLE_COMMAND_LINES)
          expect(uncovered.filter((start,) => isSampleCommandLine({ start, sample, },),).length,).toBe(1,);
      },
    },),
    it({
      name: 'spells the weight of the docker run of pnpr-publish.yml\'s disposable registries as the shared weight',
      fn: async () => {
        /**
         The module that writes the run; docker has `--blkio-weight` and no `--cgroup-conf`, and the job that imports the
         module installs no dependency to take the constant from.
         */
        const module = textOf('package/config/pnpr/src/disposable-registry.ts',);
        expect(module,).toContain(`--blkio-weight=${String(LOWEST_DISK_WEIGHT,)}`,);
        expect(LOWEST_DISK_WEIGHT,).toBe(10,);
      },
    },),
    it({
      name: 'turns the weight off in every workflow job that starts containers on a hosted runner, and says why',
      fn: async () => {
        for (const workflow of [
          '.github/workflows/agent-wall-release.yml',
          '.github/workflows/git-wrapper-zfs-worktree-tests.yml',
          '.github/workflows/ide-release.yml',
          '.github/workflows/music-player-release.yml',
          '.github/workflows/playwright-image.yml',
          '.github/workflows/push-checks.yml',
        ]) {
          /**
           Text of the workflow.
           */
          const text = textOf(workflow,);
          expect(text,).toContain(`${DISK_WEIGHT_SWITCH}: '${DISK_WEIGHT_OFF}'`,);
          expect(text,).toContain('run 42447009237',);
          expect(text,).toContain("crun: opening file 'io.weight' for writing",);
        }
      },
    },),
    it({
      name: 'hands the repository root clippy.toml to every container cargo lint in a package task file',
      fn: async () => {
        /**
         Paths covered by either list: a bind mount in the task file, or an image that stages the file.
         */
        const listed = new Set([
          ...CONTAINER_LINT_CONFIG_SITES.map((site,) => site.path,),
          ...IMAGE_STAGED_LINT_CONFIG_SITES.map((site,) => site.path,),
        ],);
        expect(packageTaskFilesRunningAContainerLint().filter((path,) => !listed.has(path,),),).toEqual([],);
        /**
         Sites whose file lacks every word that would hand the lint the root file.
         */
        const withoutMarker = CONTAINER_LINT_CONFIG_SITES
          .filter((site,) => !site.markers.some((marker,) => textOf(site.path,).includes(marker,),),)
          .map((site,) => site.path,);
        expect(withoutMarker,).toEqual([],);
      },
    },),
    it({
      name: 'stages the repository root clippy.toml into the image that carries the linter container lint',
      fn: async () => {
        for (const site of IMAGE_STAGED_LINT_CONFIG_SITES) {
          expect(textOf(site.stager,),).toContain('../../../clippy.toml',);
          expect(textOf(site.image,),).toContain(site.marker,);
        }
      },
    },),
    it({
      name: 'keeps a process limit and no weight option in the option variable of the hosted-runner workflows',
      fn: async () => {
        for (const workflow of [
          '.github/workflows/agent-wall-release.yml',
          '.github/workflows/ide-release.yml',
          '.github/workflows/music-player-release.yml',
        ]) {
          /**
           Value lines of the option variable.
           */
          const values = textOf(workflow,)
            .split('\n',)
            .filter((line,) => line.trimStart().startsWith('CONTAINER_EXTRA_OPTIONS:',),);
          expect(values.length,).toBeGreaterThan(0,);
          for (const line of values) {
            expect(line,).toContain('--pids-limit=',);
            for (const option of diskWeightArguments({ environment: {}, },))
              expect(line,).not.toContain(option,);
          }
        }
      },
    },),
  ],
},);

await describe({
  name: 'the source file of a module',
  children: [
    it({
      name: 'refuses a module name that no tracked source file of the wrapper carries',
      fn: async () => {
        expect(() => sourceFileOfModule('a_module_name_no_file_of_the_crate_carries',),)
          .toThrow('tracked source files named a_module_name_no_file_of_the_crate_carries.rs',);
      },
    },),
    it({
      name: 'refuses a module name that several tracked source files of the wrapper carry',
      fn: async () => {
        /**
         The tracked source files of the wrapper whose own name is `mod`, which the crate carries many of.
         */
        const modFiles = trackedFiles.filter(function isAModuleIndex(path,) {
          return path.startsWith(`${WRAPPER_CRATE}/src/`,)
            && (basename(
              path,
              '.rs',
            )
              === 'mod');
        },);
        expect(modFiles.length,).toBeGreaterThan(1,);
        expect(() => sourceFileOfModule('mod',),).toThrow(`holds ${String(modFiles.length,)} tracked source files named mod.rs`,);
      },
    },),
  ],
},);
