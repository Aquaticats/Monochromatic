import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { PlannedVersion, } from './publish-plan-file.ts';
import { readPnprPublishTarget, } from './publish-plan.ts';
import {
  fetchPublishedVersions,
  readWorkspace,
  REPOSITORY_ROOT,
} from './registry-read.ts';

//region Which versions the registry lacks

/**
 Logger root for the plan.
 */
const moduleLogger = tagged({ tag: 'pnpr-plan', },);

/**
 Narrows configured names to `PNPR_PUBLISH_ONLY` (comma-separated) for local checks and targeted retries.

 @param packageNames - Names trusted in the generated config.

 @returns All names when the variable is unset or empty, otherwise the listed ones.

 @throws Error when a listed name is not in the config, since pnpr would refuse its workload publish.

 @example
 ```ts
 selectedNames({ packageNames: ['@monochromatic-dev/or-throw-core'] });
 ```
 */
function selectedNames({ packageNames, }: { readonly packageNames: readonly string[]; },): readonly string[] {
  /**
   Raw filter value.
   */
  const only = process.env
    .PNPR_PUBLISH_ONLY;
  if ((only === undefined) || (only.trim() === ''))
    return packageNames;
  /**
   Requested names.
   */
  const requested = only.split(',',)
    .map(function trimName(name,) {
      return name.trim();
    },)
    .filter(function isNonEmpty(name,) {
      return name !== '';
    },);
  /**
   Requested names missing from the trusted list.
   */
  const unknown = requested.filter(function notConfigured(name,) {
    return !packageNames.includes(name,);
  },);
  if (unknown.length > 0)
    throw new Error(`PNPR_PUBLISH_ONLY names packages absent from config.yaml: ${unknown.join(', ',)}`,);
  moduleLogger.info(`PNPR_PUBLISH_ONLY limits this run to ${requested.join(', ',)}`,);
  return requested;
}

/**
 Writes the plan job's outputs: the planned folders for the test shards and the planned versions for the publish job.
 Without a runner's output file, as in a local run, the plan is written to standard output.

 @param planned - Versions the registry lacks.

 @example
 ```ts
 await writePlan([]);
 ```
 */
async function writePlan(planned: readonly PlannedVersion[],): Promise<void> {
  /**
   One output per line, as GitHub reads them.
   */
  const text = `packages=${
    planned.map(function toFolder(item,) {
      return item.folder;
    },)
      .join(' ',)
  }\nplan=${JSON.stringify(planned,)}\n`;
  /**
   The runner's output file, absent outside GitHub Actions.
   */
  const output = process.env
    .GITHUB_OUTPUT;
  if ((output === undefined) || (output === '')) {
    process.stdout
      .write(text,);
    return;
  }
  await appendFile(
    output,
    text,
    'utf8',
  );
}

/**
 Finds every configured package version the registry lacks.

 @throws Error when the config names a package the workspace lacks, or a registry read fails.

 @example
 ```ts
 await planPublish();
 ```
 */
async function planPublish(): Promise<void> {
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
   Workspace packages by name.
   */
  const workspace = await readWorkspace();
  /**
   Configured package versions pnpr lacks.
   */
  const planned: readonly PlannedVersion[] = (await Promise.all(selectedNames({ packageNames: target.packageNames, },)
    .map(async function checkPackage(name,): Promise<readonly PlannedVersion[]> {
      /**
       Workspace entry for a configured name.
       */
      const entry = workspace.get(name,);
      if (entry === undefined)
        throw new Error(`config.yaml lists ${name}, which is not a workspace package; run pants --no-pantsd export-codegen //:sync.files`,);
      /**
       Versions already published.
       */
      const published = await fetchPublishedVersions({
        origin,
        name,
      },);
      /**
       Manifest version to publish.
       */
      const version = String(entry.manifest
        .version,);
      if (published.versions
        .has(version,))
        return [];
      return [{
        name,
        folder: entry.directory,
        version,
      },];
    },),)).flat();
  moduleLogger.info(`${planned.length} of ${target.packageNames
    .length} package versions are missing from ${origin}: ${planned.map(function toSpec(item,) {
    return `${item.name}@${item.version}`;
  },)
      .join(', ',)}`,);
  await writePlan(planned,);
}

await planPublish();

//endregion Which versions the registry lacks
