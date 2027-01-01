/**
 Makes one toolchain rustup's default on a GitHub Actions runner, so that Pants tasks compile with it.

 A job names its toolchain in `RUSTUP_TOOLCHAIN`, and Pants hands a task no such variable: the task then runs rustup's
 default, which on a hosted runner is the stable Rust of the image. The first builds of the system monitor's release
 wrote the notices of that Rust into a program another one had compiled (trial run 51922346514).

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { runProgramOrEnd, } from './github-actions-step-support.ts';

/**
 Makes an installed toolchain rustup's default. Outside a GitHub Actions runner it does nothing, so no developer's own
 default is changed.

 @param toolchain - toolchain the job has installed

 @param cwd - checkout root

 @throws {@link StepExitError} With `rustup`'s own status when the toolchain cannot be made the default

 @example
 ```ts
 await makeToolchainTheDefaultOfARunner({ toolchain: 'nightly-2026-12-26', cwd: process.cwd(), });
 ```
 */
export async function makeToolchainTheDefaultOfARunner({
  toolchain,
  cwd,
}: {
  readonly toolchain: string;
  readonly cwd: string;
},): Promise<void> {
  if (process.env
    .GITHUB_ACTIONS
    !== 'true') return;
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'default',
      toolchain,
    ],
    cwd,
  },);
}
