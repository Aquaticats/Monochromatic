#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that turns the crates of one leg of the Rust lint job into the Ubuntu
 packages the job installs before they are linted.

 The Ubuntu packages are what the Rust tests job prepares for the same crates, so a Clippy run on the runner itself has
 everything their tests install. It reads the plan's `PACKAGES` list and the matrix's `SHARD` value and appends
 `libraries=<space-separated names>` to `GITHUB_OUTPUT`, so the install step reads the names through an environment
 variable.

 @example
 ```bash
 PACKAGES='package/terminal/app' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job-libraries.ts
 ```
 */

import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { rustLintShardFoldersOf, } from './ci-push-checks-rust-lint-shards.ts';
import { crateLegNeedsOf, } from './ci-push-checks-rust-tests-leg-needs.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';

await runStep(async function publishRustLintLibraries(): Promise<void> {
  /**
   The Ubuntu packages this leg's crates need, from the runner needs the Rust tests job prepares the same crates with.
   */
  const libraries = crateLegNeedsOf({
    folders: rustLintShardFoldersOf({
      packages: requiredEnvironment('PACKAGES',),
      shard: parsePackageShard({ text: process.env
        .SHARD
        ?? '', },),
    },),
  },).libraries;
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `libraries=${libraries.join(' ',)}\n`,
  },);
  say(`The crates of this leg need ${libraries.length === 0 ? 'no Ubuntu package' : libraries.join(' ',)}`,);
},);
