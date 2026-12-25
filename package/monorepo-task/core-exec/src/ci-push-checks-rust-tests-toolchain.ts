/**
 Makes the toolchain a job installed the one every crate test task finds, and writes the Cargo settings a compile on a
 hosted runner needs. The Rust tests check of the push checks and the publish workflow's test job both run it before a
 crate's tests, so a crate is compiled the same way before its release as after its push.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  appendCargoSettings,
  cargoHomeOf,
} from './ci-push-checks-fetch-locked-crates.ts';
import {
  requiredEnvironment,
  runProgramOrEnd,
} from './github-actions-step-support.ts';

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

 @throws {@link StepExitError} With `rustup`'s own status when the toolchain cannot be made the default

 @example
 ```ts
 await settleToolchain({ cwd: process.cwd() });
 ```
 */
export async function settleToolchain({
  cwd,
  buildsOutsideCheckout = true,
}: {
  readonly cwd: string;
  readonly buildsOutsideCheckout?: boolean;
},): Promise<void> {
  if (process.env
    .GITHUB_ACTIONS
    !== 'true') return;
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'default',
      requiredEnvironment('RUSTUP_TOOLCHAIN',),
    ],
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
