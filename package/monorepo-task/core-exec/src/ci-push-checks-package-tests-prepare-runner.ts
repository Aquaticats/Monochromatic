#!/usr/bin/env node

/**
 The step of the package tests check that gives the runner what this leg's packages need before their tests start: it
 installs their Ubuntu packages, enables linger and publishes the user manager's environment, and writes the repository
 tools the next step installs as its `tools` output.

 Reads the plan's `PACKAGES` list and the leg's `SHARD` as environment variables. Imports only `node:` modules and
 sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 PACKAGES='package/pi-shared/subagent-driver' node package/monorepo-task/core-exec/src/ci-push-checks-package-tests-prepare-runner.ts
 ```
 */

import { userInfo, } from 'node:os';

import { legNeedsOf, } from './ci-push-checks-package-tests-runner-needs.ts';
import { packageTestsShardFoldersOf, } from './ci-push-checks-package-tests-shards.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { PACKAGE_TEST_RUNNER_NEEDS, } from './ci-push-checks-tested-package-runner-needs.data.ts';
import { publishUserManagerEnvironment, } from './ci-push-checks-user-manager.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Gives the runner what this leg's packages need.

 @example
 ```ts
 await prepareRunner();
 ```
 */
async function prepareRunner(): Promise<void> {
  /**
   What this leg's packages need.
   */
  const needs = legNeedsOf({
    folders: packageTestsShardFoldersOf({
      packages: requiredEnvironment('PACKAGES',),
      shard: parsePackageShard({ text: process.env
        .SHARD
        ?? '', },),
    },),
    needs: PACKAGE_TEST_RUNNER_NEEDS,
  },);
  say(`This leg needs: user manager ${String(needs.userManager,)}, tools [${needs.tools
    .join(' ',)}], Ubuntu packages [${needs.aptPackages
      .join(' ',)}]`,);
  if (needs.aptPackages
    .length
    > 0) {
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'apt-get',
        'update',
      ],
      cwd: process.cwd(),
    },);
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'apt-get',
        'install',
        '--yes',
        '--no-install-recommends',
        ...needs.aptPackages,
      ],
      cwd: process.cwd(),
    },);
  }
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
    text: `tools=${needs.tools
      .join(' ',)}\n`,
  },);
}

await runStep(prepareRunner,);
