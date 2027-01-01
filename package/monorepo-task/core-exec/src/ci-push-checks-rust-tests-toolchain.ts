/**
 What a hosted runner is set to before a crate's tests: the toolchain the job installed made the one every task finds, the
 Cargo settings a compile there needs, and Ubuntu's global zsh completions kept from stopping a shell. The Rust tests
 check of the push checks and the publish workflow's test job both run these, so a crate is tested the same way before its
 release as after its push.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  availableParallelism,
} from 'node:os';

import {
  appendCargoSettings,
  appendRunnerWorkspaceCargoSettings,
  cargoHomeOf,
  parallelFrontendBuildLinesOf,
} from './ci-push-checks-cargo-runner-settings.ts';
import {
  pathFacts,
  requiredEnvironment,
  runProgramOrEnd,
} from './github-actions-step-support.ts';
import { makeToolchainTheDefaultOfARunner, } from './rustup-default-toolchain-of-a-runner.ts';

/**
 Where Cargo puts what it builds on the way: a folder of each workspace's own under Cargo's home, outside the checkout, as
 the developers' machine has it. A test's temporary folder then lies in no repository and under no folder that names its
 package, which tests that search upwards or compare printed paths need.
 */
const BUILD_FOLDER_LINE = 'build-dir = "{cargo-cache-home}/build/{workspace-path-hash}"';

/**
 Makes the toolchain the job installed the one every task finds, and writes the Cargo settings a runner's compile needs.
 Outside a GitHub Actions runner it does nothing, so no developer's own toolchain or Cargo settings are changed.

 A crate another check covers keeps Cargo's build folder where that check has it, inside the checkout: a setting of the
 runner's Cargo home also reaches a Cargo that a test starts below that home, over the test's own setting, which failed
 cargo-shadow's `a_folder_cargo_named_is_known_after_a_real_build` in run 51702285246.

 @param cwd - the checkout root

 @param buildsOutsideCheckout - whether Cargo builds into a folder below its home, as for the crates of the Rust tests
 check

 @param parallelFrontend - whether the Cargo settings give the compiler parallel front-end threads on GitHub's runners

 @throws {@link StepExitError} With `rustup`'s own status when the toolchain cannot be made the default

 @example
 ```ts
 await settleToolchain({ cwd: process.cwd() });
 ```
 */
export async function settleToolchain({
  cwd,
  buildsOutsideCheckout = true,
  parallelFrontend = false,
}: {
  readonly cwd: string;
  readonly buildsOutsideCheckout?: boolean;
  readonly parallelFrontend?: boolean;
},): Promise<void> {
  if (process.env
    .GITHUB_ACTIONS
    !== 'true') return;
  await makeToolchainTheDefaultOfARunner({
    toolchain: requiredEnvironment('RUSTUP_TOOLCHAIN',),
    cwd,
  },);
  // What a task finds: the same question with the job's own variable taken away.
  await runProgramOrEnd({
    file: 'env',
    args: [
      '--unset=RUSTUP_TOOLCHAIN',
      'rustc',
      '--version',
    ],
    cwd,
  },);
  if (parallelFrontend) await appendRunnerWorkspaceCargoSettings({
    runnerWorkspace: process.env
      .RUNNER_WORKSPACE
      ?? '',
    buildLines: parallelFrontendBuildLinesOf({
      githubActions: process.env
        .GITHUB_ACTIONS
        ?? '',
      runnerName: process.env
        .RUNNER_NAME
        ?? '',
      processors: availableParallelism(),
    },),
  },);
  await appendCargoSettings({
    buildLines: buildsOutsideCheckout ? [BUILD_FOLDER_LINE,] : [],
    cargoHome: cargoHomeOf({
      cargoHome: process.env
        .CARGO_HOME
        ?? '',
      home: process.env
        .HOME
        ?? '',
    },),
  },);
}

/**
 The file every zsh on the runner reads first.
 */
const GLOBAL_ZSH_ENVIRONMENT_FILE = '/etc/zsh/zshenv';

/**
 Keeps Ubuntu's global zshrc from loading completions, which it does before a test's own. On the hosted image that stops
 a shell with a question about folders it holds to be insecure, and the developers' machine has no such global step. The
 variable is the one the comment in Ubuntu's zshrc names.

 @param cwd - the checkout root

 @example
 ```ts
 await skipGlobalZshCompletions(process.cwd());
 ```
 */
export async function skipGlobalZshCompletions(cwd: string,): Promise<void> {
  if (process.env
    .GITHUB_ACTIONS
    !== 'true') return;
  /**
   Whether zsh's global folder is there, which the install step makes when a crate of this leg needs zsh.
   */
  const facts = await pathFacts(GLOBAL_ZSH_ENVIRONMENT_FILE,);
  if (!facts.exists) return;
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'sh',
      '-c',
      `echo skip_global_compinit=1 >> ${GLOBAL_ZSH_ENVIRONMENT_FILE}`,
    ],
    cwd,
  },);
}
