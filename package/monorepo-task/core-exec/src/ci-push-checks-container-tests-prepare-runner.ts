#!/usr/bin/env node

/**
 The step of the container tests check that says which repository tools and Ubuntu packages this job's tasks need, as the
 `tools` and `libraries` outputs the install steps read. Reads the plan's `PACKAGES` list, which holds task addresses, and the job's `SHARD` as environment
 variables. Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 PACKAGES='//package/terminal/app:test.container' node package/monorepo-task/core-exec/src/ci-push-checks-container-tests-prepare-runner.ts
 ```
 */

import { setupNeedsOfTasks, } from './ci-push-checks-container-tests-needs.ts';
import { containerTestsShardTasksOf, } from './ci-push-checks-container-tests-shards.ts';
import { CONTAINER_TEST_NEEDS, } from './ci-push-checks-container-tests.data.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Writes which tools and Ubuntu packages this job's tasks need.

 @example
 ```ts
 await prepareRunner();
 ```
 */
async function prepareRunner(): Promise<void> {
  /**
   What this job's tasks need installed.
   */
  const needs = setupNeedsOfTasks({
    addresses: containerTestsShardTasksOf({
      packages: requiredEnvironment('PACKAGES',),
      shard: parsePackageShard({ text: process.env
        .SHARD
        ?? '', },),
    },),
    needs: CONTAINER_TEST_NEEDS,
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
  say(`This job needs the tools [${tools}] and the Ubuntu packages [${libraries}]`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `tools=${tools}\nlibraries=${libraries}\n`,
  },);
}

await runStep(prepareRunner,);
