#!/usr/bin/env node

/**
 The step of the Rust tests check that says what this leg's crates need of the runner before their tests start: the Ubuntu
 packages their compile and tests need, written as the `libraries` output the install step reads, and the repository tools,
 as the `tools` output the tools step reads. It also installs Mozilla's Firefox package when a crate of the leg needs it
 and `PATH` has none, and the current Git when a crate asks for a newer one than the runner has. The test job of the publish workflow runs it too, with one crate as `PACKAGES`, so a crate's runner
 is prepared the same way before its release as after its push.

 The Ubuntu packages a crate's compile needs are the closure check's own list, and what its tests need beyond that is
 `ci-push-checks-rust-tests-runner-needs.data.ts`. Reads the plan's `PACKAGES` list and the leg's `SHARD` as environment
 variables. Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 PACKAGES='package/ide/app' node package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-prepare-runner.ts
 ```
 */

import { userInfo, } from 'node:os';

import { allowUnprivilegedUserNamespaces, } from './allow-unprivileged-user-namespaces.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { installFirefoxWithoutStoppingOtherCrates, } from './ci-push-checks-rust-tests-install-firefox.ts';
import { installGitIfNeeded, } from './ci-push-checks-rust-tests-install-git.ts';
import { GIT_PACKAGES_CACHE_FOLDER_VARIABLE, } from './ci-push-checks-rust-tests-git-packages-cache.ts';
import { crateLegNeedsOf, } from './ci-push-checks-rust-tests-leg-needs.ts';
import { rustTestsShardFoldersOf, } from './ci-push-checks-rust-tests-shards.ts';
import { publishUserManagerEnvironment, } from './ci-push-checks-user-manager.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Writes what this leg's crates need of the runner, installs Firefox or a newer Git when one asks for it, and gives them a user manager when
 one asks for it.

 @example
 ```ts
 await prepareRunner();
 ```
 */
async function prepareRunner(): Promise<void> {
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
  /**
   The tools, as the tools step takes them.
   */
  const tools = needs.tools
    .join(' ',);
  /**
   The Ubuntu packages, as the install step takes them.
   */
  const libraries = needs.libraries
    .join(' ',);
  say(`This leg needs: user manager ${String(needs.userManager,)}, user namespaces ${String(needs.userNamespaces,)}, Firefox ${String(needs.firefox,)}, Git [${needs.git}], tools [${tools}], Ubuntu packages [${libraries}]`,);
  if (needs.userNamespaces) await allowUnprivilegedUserNamespaces();
  if (needs.firefox) await installFirefoxWithoutStoppingOtherCrates();
  /**
   The cache folder the workflow restored for Git's packages, when it named one.
   */
  const gitCacheFolder = process.env[GIT_PACKAGES_CACHE_FOLDER_VARIABLE];
  /**
   What installing Git did, empty when the leg asks for no Git.
   */
  const gitInstall = needs.git === '' ? undefined : await installGitIfNeeded({
    wanted: needs.git,
    ...(gitCacheFolder === undefined ? {} : { cacheFolder: gitCacheFolder, }),
  },);
  if (needs.userManager) {
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'loginctl',
        'enable-linger',
        userInfo()
          .username,
      ],
      cwd: process.cwd(),
    },);
    await publishUserManagerEnvironment();
  }
  /**
   The output line that tells the workflow the Git package cache folder was filled and should be saved.
   */
  const gitPackagesFilled = gitInstall?.cacheFilled === true ? 'git-packages-filled=true\n' : '';
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `libraries=${libraries}\ntools=${tools}\n${gitPackagesFilled}`,
  },);
}

await runStep(prepareRunner,);
