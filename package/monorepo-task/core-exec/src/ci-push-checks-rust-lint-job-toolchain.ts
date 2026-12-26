#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that readies the locked toolchain for the Pants tasks of one leg of the
 Rust lint job.

 Pants runs each task without `RUSTUP_TOOLCHAIN`, so the locked toolchain becomes rustup's default, and the compiler
 targets the leg's Clippy commands name (`--target`) are added to it, with those the job runs Clippy for itself because
 a crate has code Linux does not compile.

 @example
 ```bash
 PACKAGES='package/fs-id/cli' SHARD='1/1' RUSTUP_TOOLCHAIN=nightly-2026-12-24 \
   node package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job-toolchain.ts
 ```
 */

import {
  appendCargoSettings,
  cargoHomeOf,
} from './ci-push-checks-cargo-runner-settings.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { otherSystemLintsOfCrate, } from './ci-push-checks-rust-lint-job-other-systems.ts';
import {
  crateBuildText,
  crateLintTargetsOf,
} from './ci-push-checks-rust-lint-job-targets.ts';
import { rustLintShardFoldersOf, } from './ci-push-checks-rust-lint-shards.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

await runStep(async function readyRustLintToolchain(): Promise<void> {
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  /**
   The toolchain the lock names, which the setup action installed.
   */
  const toolchain = requiredEnvironment('RUSTUP_TOOLCHAIN',);
  /**
   The crates this leg lints.
   */
  const folders = rustLintShardFoldersOf({
    packages: requiredEnvironment('PACKAGES',),
    shard: parsePackageShard({ text: process.env
      .SHARD
      ?? '', },),
  },);
  /**
   The compiler targets their Clippy commands name, and those of the runs for another system.
   */
  const compilerTargets = [
    ...new Set((await Promise.all(folders.map(async function targetsOfCrate(folder: string,) {
      /**
       The crate's lint targets.
       */
      const targets = crateLintTargetsOf({
        folder,
        buildText: await crateBuildText({
          folder,
          cwd,
        },),
      },);
      /**
       What the job does about the code Linux does not compile.
       */
      const otherSystems = await otherSystemLintsOfCrate({
        folder,
        cwd,
        targets,
      },);
      return [
        ...targets.compilerTargets,
        ...otherSystems.filter(function isRun(lint,): boolean {
          return lint.kind === 'run';
        },)
          .map(function tripleOf({ system, },): string {
            return system.triple;
          },),
      ];
    },),))
      .flat(),),
  ];
  if (compilerTargets.length > 0) {
    await runProgramOrEnd({
      file: 'rustup',
      args: [
        'target',
        'add',
        ...compilerTargets,
        '--toolchain',
        toolchain,
      ],
      cwd,
    },);
  }
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'default',
      toolchain,
    ],
    cwd,
  },);
  // No incremental cache and no debugging data, which a runner's lint needs neither of and which fill its disk. A file
  // carries them because Pants hands a task only the environment variables its target names.
  await appendCargoSettings({
    cargoHome: cargoHomeOf({
      cargoHome: process.env
        .CARGO_HOME
        ?? '',
      home: process.env
        .HOME
        ?? '',
    },),
  },);
  // Fontconfig's sys crate makes Cargo watch the system library folder, whose mtime every job's package install changes;
  // loading the library at run time keeps its build script from watching that folder.
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: 'RUST_FONTCONFIG_DLOPEN=1\n',
  },);
  say(`The Pants tasks of this leg run ${toolchain}${compilerTargets.length === 0 ? '' : ` with ${compilerTargets.join(' ',)}`}`,);
},);
