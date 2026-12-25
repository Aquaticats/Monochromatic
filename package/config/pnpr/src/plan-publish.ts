import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  type PlannedVersion,
  type PushResult,
  readPushResults,
} from './publish-plan-file.ts';
import {
  orderForPublishing,
  readPnprPublishTarget,
} from './publish-plan.ts';
import {
  fetchPublishedVersions,
  readWorkspace,
  REPOSITORY_ROOT,
  workspaceDependencyNames,
} from './registry-read.ts';

//region Which versions the registry lacks, and which of them the push checks passed

/**
 Logger root for the plan.
 */
const moduleLogger = tagged({ tag: 'pnpr-plan', },);

/**
 One missing version with the workspace packages installers resolve alongside it.
 */
type MissingVersion = PlannedVersion & {
  /**
   Runtime dependencies on workspace packages.
   */
  readonly dependencyNames: readonly string[];
};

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
 What the push checks say about publishing one missing version.

 @param result - What they say of its folder, absent when they know no package there.

 @param folder - The package folder.

 @returns Whether it may publish, why not, and why nothing tested it.

 @example
 ```ts
 holdOf({ folder: 'package/a/core' });
 ```
 */
function holdOf(
  {
    result,
    folder,
  }: {
    readonly result?: PushResult;
    readonly folder: string;
  },
): Pick<PlannedVersion, 'hold' | 'reason' | 'untested'> {
  if (result === undefined)
    return {
      hold: 'waiting',
      reason: `the push checks of this run know no package in ${folder}`,
      untested: '',
    };
  /**
   The hold each verdict stands for.
   */
  const holds = {
    passed: 'none',
    red: 'red',
    unproven: 'waiting',
  } as const;
  return {
    hold: holds[result.verdict],
    reason: result.reason,
    untested: result.untested,
  };
}

/**
 The versions that will upload: those the push checks passed whose missing dependencies will upload too.

 @param ordered - Missing versions, dependencies first.

 @returns Their names.

 @example
 ```ts
 publishableNames([]);
 ```
 */
function publishableNames(ordered: readonly MissingVersion[],): ReadonlySet<string> {
  /**
   Names that are missing from the registry.
   */
  const missing = new Set(ordered.map(function toName({ name, },) {
    return name;
  },),);
  /**
   Names that will upload, found so far.
   */
  const publishable = new Set<string>();
  for (const item of ordered) {
    if ((item.hold === 'none')
      && item.dependencyNames
        .every(function isThere(dependency,) {
          return (!missing.has(dependency,)) || publishable.has(dependency,);
        },))
      publishable.add(item.name,);
  }
  return publishable;
}

/**
 A required variable of the job.

 @param name - Variable name.

 @returns Its value.

 @throws Error when it is unset or empty.

 @example
 ```ts
 jobVariable('PNPR_RESULTS_FILE');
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
 Writes the plan job's outputs: the planned versions for the publish job, and the folders the pack job builds.
 Without a runner's output file, as in a local run, they are written to standard output.

 @param planned - Versions the registry lacks, dependencies first.

 @param packFolders - Folders to build and pack.

 @example
 ```ts
 await writePlan({ planned: [], packFolders: [] });
 ```
 */
async function writePlan(
  {
    planned,
    packFolders,
  }: {
    readonly planned: readonly PlannedVersion[];
    readonly packFolders: readonly string[];
  },
): Promise<void> {
  /**
   One output per line, as GitHub reads them.
   */
  const text = `plan=${JSON.stringify(planned,)}\npack=${packFolders.join(' ',)}\n`;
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
 Finds every configured package version the registry lacks, comparing the checked-out commit's manifests with the
 registry, so a version a replaced run never published is found by the next one.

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
   What the push checks passed at this commit.
   */
  const results = readPushResults(await readFile(
    jobVariable('PNPR_RESULTS_FILE',),
    'utf8',
  ),);
  /**
   Configured package versions pnpr lacks.
   */
  const missing: readonly MissingVersion[] = (await Promise.all(selectedNames({ packageNames: target.packageNames, },)
    .map(async function checkPackage(name,): Promise<readonly MissingVersion[]> {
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
      /**
       What the push checks say of its folder.
       */
      const result = results.get(entry.directory,);
      return [{
        name,
        folder: entry.directory,
        version,
        ...holdOf({
          folder: entry.directory,
          ...(result === undefined ? {} : { result, }),
        },),
        dependencyNames: workspaceDependencyNames({
          entry,
          workspace,
        },),
      },];
    },),)).flat();
  /**
   Missing versions by name.
   */
  const byName = new Map(missing.map(function toPair(item,) {
    return [
      item.name,
      item,
    ] as const;
  },),);
  /**
   The same, dependencies first.
   */
  const ordered = orderForPublishing(missing)
    .order
    .flatMap(function toItem(name,): readonly MissingVersion[] {
      /**
       The missing version of this name.
       */
      const item = byName.get(name,);
      return item === undefined ? [] : [item,];
    },);
  /**
   Versions that will upload.
   */
  const publishable = publishableNames(ordered,);
  moduleLogger.info(`${ordered.length} of ${target.packageNames
    .length} package versions are missing from ${origin}, and the push checks passed ${publishable.size} of them with every missing dependency`,);
  for (const item of ordered) {
    if (item.hold !== 'none')
      moduleLogger.info(`${item.name}@${item.version} ${item.hold}: ${item.reason}`,);
  }
  await writePlan({
    planned: ordered.map(function withoutDependencies({
      name,
      folder,
      version,
      hold,
      reason,
      untested,
    },): PlannedVersion {
      return {
        name,
        folder,
        version,
        hold,
        reason,
        untested,
      };
    },),
    packFolders: ordered.filter(function isPacked({ name, },) {
      // A rebuild check builds everything, to show that the whole registry could be built again.
      return (process.env
        .PNPR_REBUILD_CHECK
        === 'true') || publishable.has(name,);
    },)
      .map(function toFolder({ folder, },) {
        return folder;
      },),
  },);
}

await planPublish();

//endregion Which versions the registry lacks, and which of them the push checks passed
