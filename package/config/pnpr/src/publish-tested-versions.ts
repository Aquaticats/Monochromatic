import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { readPublishPlan, } from './publish-plan-file.ts';
import {
  publishFailureMessage,
  publishInDependencyOrder,
} from './publish-in-dependency-order.ts';
import {
  orderForPublishing,
  readPnprPublishTarget,
} from './publish-plan.ts';
import { preflightPnprPublishTrust, } from './publish-preflight.ts';
import { FORBIDDEN_RETRY_WINDOW_MS, } from './publish-retry.ts';
import { requestPublishToken, } from './publish-steps.ts';
import {
  greenResultOf,
  type PlannedPublish,
  publishTestedPackage,
  readTestedResults,
} from './publish-tested-package.ts';
import {
  readWorkspace,
  REPOSITORY_ROOT,
  workspaceDependencyNames,
} from './registry-read.ts';

//region Run

/**
 Logger root for the publish job.
 */
const moduleLogger = tagged({ tag: 'pnpr-publish', },);

/**
 Reports one preflight retry round while the registry may still be loading a new trust list.

 @param packageNames - Packages still refused.

 @param retryNumber - Retry round number being reported.

 @param delayMs - Pause before the next probe round.

 @example
 ```ts
 reportPreflightRetry({ packageNames: ['@monochromatic-dev/x'], retryNumber: 1, delayMs: 20_000 });
 ```
 */
function reportPreflightRetry(
  {
    packageNames,
    retryNumber,
    delayMs,
  }: {
    readonly packageNames: readonly string[];
    readonly retryNumber: number;
    readonly delayMs: number;
  },
): void {
  moduleLogger.warn(`registry still refuses ${packageNames.join(', ',)} with HTTP 403; preflight retry ${retryNumber} in ${delayMs} ms in case the registry is still loading a new trust list`,);
}

/**
 Whether to stop before the registry is asked anything, for a rebuild check without credentials.
 */
const DRY_RUN = process.argv
  .includes('--dry-run',);

/**
 A required variable of the job.

 @param name - Variable name.

 @returns Its value.

 @throws Error when it is unset or empty.

 @example
 ```ts
 jobVariable('PNPR_PLAN');
 ```
 */
function jobVariable(name: string,): string {
  /**
   The value the workflow passes.
   */
  const value = process.env[name];
  if ((value === undefined) || (value === ''))
    throw new Error(`${name} is not set; .github/workflows/pnpr-publish.yml sets it for this step`,);
  return value;
}

/**
 Publishes every planned version the test shards reported green, in dependency order.

 @throws Error listing packages that were held back, failed, or were blocked by one of those.

 @example
 ```ts
 await publishTestedVersions();
 ```
 */
async function publishTestedVersions(): Promise<void> {
  /**
   Last moment a forbidden publish may be retried; a push that adds names also redeploys the registry.
   */
  const forbiddenRetryDeadline = Date.now() + FORBIDDEN_RETRY_WINDOW_MS;
  /**
   Registry target from the generated config.
   */
  const target = readPnprPublishTarget(await readFile(
    join(
      REPOSITORY_ROOT,
      'package/config/pnpr/config.yaml',
    ),
    'utf8',
  ),);
  /**
   A registry named for this run instead, such as a local container; the workflow leaves it empty for a publish.
   */
  const override = process.env
    .PNPR_REGISTRY_ORIGIN
    ?? '';
  /**
   Origin to talk to.
   */
  const origin = override === '' ? target.origin : override;
  /**
   Folder the shards' tarballs and results were downloaded into.
   */
  const directory = jobVariable('PNPR_TESTED_DIRECTORY',);
  /**
   What the shards reported, by package folder.
   */
  const results = await readTestedResults({ directory, },);
  /**
   Workspace packages by name.
   */
  const workspace = await readWorkspace();
  /**
   Planned publishes by package name.
   */
  const byName: ReadonlyMap<string, PlannedPublish> = new Map(readPublishPlan(jobVariable('PNPR_PLAN',),)
    .map(function toPair({
      name,
      version,
    },) {
      /**
       Workspace entry of a planned name.
       */
      const entry = workspace.get(name,);
      if (entry === undefined)
        throw new Error(`PNPR_PLAN names ${name}, which is not a workspace package`,);
      return [
        name,
        {
          entry,
          version,
          dependencyNames: workspaceDependencyNames({
            entry,
            workspace,
          },),
        },
      ] as const;
    },),);
  /**
   Dependency-first order, plus any names that sat in cycles.
   */
  const {
    order,
    cycleMembers,
  } = orderForPublishing([...byName.values(),].map(function toCandidate(item,) {
    return {
      name: item.entry
        .name,
      dependencyNames: item.dependencyNames,
    };
  },),);
  if (cycleMembers.length > 0)
    moduleLogger.warn(`dependency cycle among ${cycleMembers.join(', ',)}; publishing them in name order`,);
  /**
   Names a shard reported green, the only ones the registry is asked about.
   */
  const green = order.filter(function isGreen(name,) {
    return results.get(byName.get(name,)
      ?.entry
      .directory
      ?? '',)
      ?.verdict
      === 'green';
  },);
  /**
   Packages the registry refused before any upload, keyed by package name.
   */
  const preflightRefused = new Map<string, string>(
    DRY_RUN || (green.length === 0)
      ? []
      : (await preflightPnprPublishTrust({
        origin,
        target,
        packageNames: green,
        requestToken: function requestPreflightToken() {
          return requestPublishToken({ audience: target.origin, },);
        },
        // The first pass only observes; the retry window runs after other packages publish.
        deadline: Date.now(),
        now: Date.now,
        sleep: wait,
        onRetry: reportPreflightRetry,
      },)).failures,
  );
  for (const [name, reason,] of preflightRefused)
    moduleLogger.error(`${name}: ${reason}`,);
  if (preflightRefused.size > 0) {
    moduleLogger.error(`registry refuses ${preflightRefused.size} planned package name(s) before any upload: ${[...preflightRefused.keys(),].join(', ',)}; publishing the other versions first, then retrying these names until the deployment window closes`,);
  }
  /**
   Packages that did not publish, with the reason.
   */
  const failures = await publishInDependencyOrder({
    order,
    byName,
    preflightRefused,
    checkItself: function checkItself(item,) {
      greenResultOf(results.get(item.entry
        .directory,),);
    },
    publishOne: async function publishOne(item,) {
      /**
       What the package's shard reported.
       */
      const result = results.get(item.entry
        .directory,);
      await publishTestedPackage({
        item,
        ...(result === undefined ? {} : { result, }),
        directory,
        target,
        origin,
        deadline: forbiddenRetryDeadline,
        dryRun: DRY_RUN,
      },);
    },
    recheckRefused: async function recheckRefused(names,) {
      return (await preflightPnprPublishTrust({
        origin,
        target,
        packageNames: names,
        requestToken: function requestRetryToken() {
          return requestPublishToken({ audience: target.origin, },);
        },
        deadline: forbiddenRetryDeadline,
        now: Date.now,
        sleep: wait,
        onRetry: reportPreflightRetry,
      },)).failures;
    },
  },);
  if (failures.size > 0)
    throw new Error(publishFailureMessage(failures,),);
}

await publishTestedVersions();

//endregion Run
