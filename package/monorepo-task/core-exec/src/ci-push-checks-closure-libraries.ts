#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that turns the plan's selected Rust packages into the Ubuntu packages
 the job installs before the closure check runs.

 It reads the plan's `PACKAGES` list from the environment and appends `libraries=<space-separated names>` to
 `GITHUB_OUTPUT`, so the install step reads the names through an environment variable and never through a shell
 expression.

 @example
 ```bash
 PACKAGES='package/music-player/desktop-app' node package/monorepo-task/core-exec/src/ci-push-checks-closure-libraries.ts
 ```
 */

import {
  systemLibrariesFor,
} from './ci-push-checks-closure-system-libraries.ts';
import {
  appendToRunnerFile,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 The environment variable holding the plan's package list.
 */
const PACKAGES_VARIABLE = 'PACKAGES';

/**
 The step's output variable the install step reads.
 */
const LIBRARIES_OUTPUT = 'libraries';

/**
 Writes the selected packages' Ubuntu package names into `GITHUB_OUTPUT`.

 @param packages - the plan's space-separated package folders

 @param output - the runner output file, or an empty string when unset

 @returns the names written, for the log

 @example
 ```ts
 await publishLibraries({ packages: 'package/music-player/desktop-app', output: '/dev/null' });
 ```
 */
async function publishLibraries({
  packages,
  output,
}: {
  readonly packages: string;
  readonly output: string;
},): Promise<readonly string[]> {
  /**
   The selected folders, without empty words.
   */
  const folders = packages
    .split(' ',)
    .filter(function hasText(folder: string,): boolean {
      return folder !== '';
    },);
  /**
   The Ubuntu packages the selected folders need.
   */
  const libraries = systemLibrariesFor({ packages: folders, },);
  if (output !== '') {
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `${LIBRARIES_OUTPUT}=${libraries.join(' ',)}\n`,
    },);
  }
  return libraries;
}

/**
 Runs the step.

 @throws {@link StepExitError} With status 1 when `GITHUB_OUTPUT` is unset

 @example
 ```ts
 await runLibrariesStep();
 ```
 */
async function runLibrariesStep(): Promise<void> {
  /**
   The plan's package list.
   */
  const packages = process.env[PACKAGES_VARIABLE] ?? '';
  /**
   The runner output file, which workflow steps always set.
   */
  const output = process.env
    .GITHUB_OUTPUT
    ?? '';
  /**
   The Ubuntu packages the step published.
   */
  const libraries = await publishLibraries({
    packages,
    output,
  },);
  say(`The selected Rust packages need ${libraries.length === 0 ? 'no extra Ubuntu package' : libraries.join(' ',)}`,);
}

await runStep(runLibrariesStep,);
