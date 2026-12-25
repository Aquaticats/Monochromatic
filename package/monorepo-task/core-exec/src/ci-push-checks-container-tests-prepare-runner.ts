#!/usr/bin/env node

/**
 The step of the container tests check that says which repository tools this job's tasks need, as the `tools` output the
 tools step reads. Reads the plan's `PACKAGES` list, which holds task addresses, and the job's `SHARD` as environment
 variables. Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 PACKAGES='//package/terminal/app:test.container' node package/monorepo-task/core-exec/src/ci-push-checks-container-tests-prepare-runner.ts
 ```
 */

import {
  toolsOfTasks,
} from './ci-push-checks-container-tests-run.ts';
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
 Writes which tools this job's tasks need.

 @example
 ```ts
 await prepareRunner();
 ```
 */
async function prepareRunner(): Promise<void> {
  /**
   The tools, as the tools step takes them.
   */
  const tools = toolsOfTasks({
    addresses: containerTestsShardTasksOf({
      packages: requiredEnvironment('PACKAGES',),
      shard: parsePackageShard({ text: process.env
        .SHARD
        ?? '', },),
    },),
    needs: CONTAINER_TEST_NEEDS,
  },)
    .join(' ',);
  say(`This job needs the tools [${tools}]`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `tools=${tools}\n`,
  },);
}

await runStep(prepareRunner,);
