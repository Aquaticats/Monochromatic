#!/usr/bin/env node

/**
 The step of the push checks that names the Actions cache key of the Git packages a Rust test leg may reuse, before the
 job restores that cache and calls the prepare-runner step.

 Reads the plan's `PACKAGES` list and the leg's `SHARD` as environment variables. Writes `key` to `GITHUB_OUTPUT`: the
 Git release the leg asks for and the Ubuntu release, or empty when the crates ask for no Git. Imports only `node:`
 modules and sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 PACKAGES='package/git-policy/cli' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-git-cache-key.ts
 ```
 */

import {
  gitPackagesCacheKey,
  ubuntuReleaseCodenameOf,
} from './ci-push-checks-rust-tests-git-packages-cache.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { crateLegNeedsOf, } from './ci-push-checks-rust-tests-leg-needs.ts';
import { rustTestsShardFoldersOf, } from './ci-push-checks-rust-tests-shards.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Names the Git package cache key of one leg, or writes an empty key when the leg asks for no Git.

 @throws {@link StepExitError} When `PACKAGES` is unset, `SHARD` is malformed, or `lsb_release` names no release
 */
async function nameGitPackagesCacheKey(): Promise<void> {
  /**
   What this leg's crates need of the runner.
   */
  const needs = crateLegNeedsOf({
    folders: rustTestsShardFoldersOf({
      packages: requiredEnvironment('PACKAGES',),
      shard: parsePackageShard({ text: process.env
        .SHARD
        ?? '', },),
    },),
  },);
  if (needs.git === '') {
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: 'key=\n',
    },);
    say('This leg asks for no Git release, so it names no Git package cache key',);
    return;
  }
  /**
   The Ubuntu release whose packages the cache holds.
   */
  const ubuntuRelease = await ubuntuReleaseCodenameOf({ cwd: process.cwd(), },);
  /**
   The cache key of those packages for the Git release this leg asks for.
   */
  const key = gitPackagesCacheKey({
    git: needs.git,
    ubuntuRelease,
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `key=${key}\n`,
  },);
  say(`The Git package cache key of this leg is ${key}`,);
}

await runStep(nameGitPackagesCacheKey,);
