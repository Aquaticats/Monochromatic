#!/usr/bin/env node

/**
 The step of the Rust tests check that says what this leg's crates need of the runner before their tests start: the Ubuntu
 packages their compile and tests need, written as the `libraries` output the install step reads, and the repository tools,
 as the `tools` output the tools step reads. The test job of the publish workflow runs it too, with one crate as
 `PACKAGES`, so a crate's runner is prepared the same way before its release as after its push.

 The Ubuntu packages a crate's compile needs are the closure check's own list, and what its tests need beyond that is
 `ci-push-checks-rust-tests-runner-needs.data.ts`. Reads the plan's `PACKAGES` list and the leg's `SHARD` as environment
 variables. Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 PACKAGES='package/terminal/app' node package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-prepare-runner.ts
 ```
 */

import { userInfo, } from 'node:os';

import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { crateLegNeedsOf, } from './ci-push-checks-rust-tests-leg-needs.ts';
import { rustTestsShardFoldersOf, } from './ci-push-checks-rust-tests-shards.ts';
import { publishUserManagerEnvironment, } from './ci-push-checks-user-manager.ts';
import {
  appendToRunnerFile,
  pathFacts,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 The folder of zsh's completion functions a hosted runner's image leaves writable by its group, which makes zsh stop a
 shell that loads completions with a question about insecure folders.
 */
const RUNNER_ZSH_FOLDER = '/usr/local/share/zsh';

/**
 Takes the group's and others' right to write away from zsh's completion folders, when the leg's crates start zsh.

 @param libraries - the Ubuntu packages of the leg

 @example
 ```ts
 await closeZshFolders(['zsh']);
 ```
 */
async function closeZshFolders(libraries: readonly string[],): Promise<void> {
  if (!libraries.includes('zsh',)) return;
  /**
   What stands at the folder's path.
   */
  const facts = await pathFacts(RUNNER_ZSH_FOLDER,);
  if (!facts.exists) return;
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'chmod',
      '--recursive',
      'go-w',
      RUNNER_ZSH_FOLDER,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Writes what this leg's crates need of the runner, and gives them a user manager when one asks for it.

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
  say(`This leg needs: user manager ${String(needs.userManager,)}, user namespaces ${String(needs.userNamespaces,)}, tools [${tools}], Ubuntu packages [${libraries}]`,);
  await closeZshFolders(needs.libraries,);
  // A refusal is left to the tests, which say what they could not do, as in the heavy Linux checks.
  if (needs.userNamespaces) await runProgram({
    file: 'sudo',
    args: [
      'sysctl',
      '--write',
      'kernel.apparmor_restrict_unprivileged_userns=0',
    ],
    cwd: process.cwd(),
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
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `libraries=${libraries}\ntools=${tools}\n`,
  },);
}

await runStep(prepareRunner,);
