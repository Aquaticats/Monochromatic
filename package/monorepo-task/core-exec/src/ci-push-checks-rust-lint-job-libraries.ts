#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that turns the crates of one leg of the Rust lint job into the Ubuntu
 packages the job installs before they are linted.

 The Ubuntu packages are what the Rust tests job prepares for the same crates, so a Clippy run on the runner itself has
 everything their tests install. A crate whose lint task runs `slint-viewer` also gets that repository tool and the
 shared libraries it links. It reads the plan's `PACKAGES` list and the matrix's `SHARD` value and appends
 `libraries=<space-separated names>` and `tools=<space-separated names>` to `GITHUB_OUTPUT`, so the install steps read
 the names through environment variables.

 @example
 ```bash
 PACKAGES='package/terminal/app' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job-libraries.ts
 ```
 */

import { targetsIn, } from './ci-push-checks-build-targets.ts';
import {
  lintTaskNamesRunningProgram,
  SLINT_VIEWER_TOOL,
} from './ci-push-checks-lint-tasks-run-with-their-tools.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { crateBuildText, } from './ci-push-checks-rust-lint-job-targets.ts';
import { rustLintShardFoldersOf, } from './ci-push-checks-rust-lint-shards.ts';
import { crateLegNeedsOf, } from './ci-push-checks-rust-tests-leg-needs.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 The Ubuntu packages `slint-viewer` links at run time and the crates' compiler packages do not install.
 */
const SLINT_VIEWER_RUNTIME_PACKAGES: readonly string[] = [
  'libgbm1',
  'libinput10',
  'libxkbcommon0',
];

await runStep(async function publishRustLintLibraries(): Promise<void> {
  /**
   The crates of this leg.
   */
  const folders = rustLintShardFoldersOf({
    packages: requiredEnvironment('PACKAGES',),
    shard: parsePackageShard({ text: process.env
      .SHARD
      ?? '', },),
  },);
  /**
   The Ubuntu packages this leg's crates need, from the runner needs the Rust tests job prepares the same crates with.
   */
  const { libraries, } = crateLegNeedsOf({ folders, },);
  /**
   The Ubuntu packages this leg needs, with the ones a selected tool links.
   */
  const librarySet = new Set(libraries,);
  /**
   The repository tools the selected crates' lint tasks run.
   */
  const tools = new Set<string>();
  /**
   Each selected crate's `BUILD` file text.
   */
  const buildTexts = await Promise.all(folders.map(async function buildTextOf(folder: string,): Promise<string> {
    return await crateBuildText({
      folder,
      cwd: process.cwd(),
    },);
  },),);
  for (const [at, folder,] of folders.entries()) {
    /**
     The crate's lint tasks that run the SLINT viewer.
     */
    const slintTasks = lintTaskNamesRunningProgram({
      targets: targetsIn(buildTexts[at] ?? '',),
      program: SLINT_VIEWER_TOOL,
    },);
    if (slintTasks.length === 0) continue;
    tools.add(SLINT_VIEWER_TOOL,);
    for (const packageName of SLINT_VIEWER_RUNTIME_PACKAGES) librarySet.add(packageName,);
    say(`${folder} runs ${slintTasks.join(', ',)} with ${SLINT_VIEWER_TOOL}`,);
  }
  /**
   The Ubuntu packages to install, ordered.
   */
  const allLibraries = [...librarySet,].toSorted();
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `libraries=${allLibraries.join(' ',)}\ntools=${[...tools,].join(' ',)}\n`,
  },);
  say(`The crates of this leg need ${allLibraries.length === 0 ? 'no Ubuntu package' : allLibraries.join(' ',)}`,);
},);
