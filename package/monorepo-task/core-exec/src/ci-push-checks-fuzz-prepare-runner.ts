#!/usr/bin/env node

/**
 The step of the fuzz check that says which repository tools and Ubuntu packages this job's tasks need, as the `tools`
 and `libraries` outputs the install steps read. Reads the plan's `PACKAGES` list, which holds task addresses, and the
 job's `SHARD` as environment variables. Imports only `node:` modules and sibling files that do, because the job runs it
 with the runner's Node.

 @example
 ```bash
 PACKAGES='//package/css/core-edit.fuzz:fuzz' node package/monorepo-task/core-exec/src/ci-push-checks-fuzz-prepare-runner.ts
 ```
 */

import { setupNeedsOfTasks, } from './ci-push-checks-container-tests-needs.ts';
import { fuzzTasksShardTasksOf, } from './ci-push-checks-fuzz-shards.ts';
import { FUZZ_TASK_NEEDS, } from './ci-push-checks-fuzz.data.ts';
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
    addresses: fuzzTasksShardTasksOf({
      packages: requiredEnvironment('PACKAGES',),
      shard: parsePackageShard({ text: process.env
        .SHARD
        ?? '', },),
    },),
    needs: FUZZ_TASK_NEEDS,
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
