import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  PNPR_EXCLUDED_PACKAGES,
  PNPR_PACKAGE_NAME_CHARACTERS,
  PNPR_PACKAGE_SCOPE,
  PNPR_TEST_FIXTURE_DIRECTORY_PREFIX,
} from './generated-config-settings.ts';
import { analyzeManifestEntryPoints, } from './generated-config-entry-points.ts';
import {
  REPOSITORY_ROOT,
  type WorkspaceEntry,
} from './registry-read.ts';

export {
  analyzeManifestEntryPoints,
  type ManifestEntryPointAnalysis,
  pnprManifestHasEntryPoint,
  publishedExportsOf,
  type SourceOnlyExportEntry,
} from './generated-config-entry-points.ts';

//region Which workspace packages publish to pnpr

/**
 Logger root for selection diagnostics.
 */
const moduleLogger = tagged({ tag: 'pnpr-config-selection', },);

/**
 Throws unless a package name is inside the hosted scope and uses only npm name characters.

 @param name - Package name about to be interpolated into single-quoted YAML.

 @throws Error when the name is outside the scope or contains other characters.

 @example
 ```ts
 assertPnprPackageName({ name: '@monochromatic-dev/or-throw-core' });
 ```
 */
export function assertPnprPackageName({ name, }: { readonly name: string; },): void {
  /**
   Name after the scope prefix, checked character by character.
   */
  const unscopedName = name.slice(PNPR_PACKAGE_SCOPE.length,);
  if ((!name.startsWith(PNPR_PACKAGE_SCOPE,)) || (unscopedName === ''))
    throw new Error(`pnpr config: package name ${JSON.stringify(name,)} is not a ${PNPR_PACKAGE_SCOPE} name`,);
  // Index scan over UTF-16 units: any non-ASCII unit fails the allow-list, so surrogate pairs cannot slip through.
  for (let index = 0; index < unscopedName.length; index += 1) {
    if (!PNPR_PACKAGE_NAME_CHARACTERS.has(unscopedName.charAt(index,),))
      throw new Error(`pnpr config: package name ${JSON.stringify(name,)} is not a ${PNPR_PACKAGE_SCOPE} name`,);
  }
}

/**
 Selects the workspace packages that publish to pnpr and so populate its OIDC trust list.
 Excludes test fixtures, versionless manifests, packages whose published entries leave nothing
 to import or run, and reviewed exclusions.

 @param workspacePackages - Every workspace package with its parsed manifest.

 @param excludedPackages - Reviewed exclusions keyed by package name; defaults to the checked-in list.

 @param rootDir - Repository root whose package folders are read for TypeScript source targets; defaults to this checkout.

 @returns Sorted package names.

 @throws Error when an exclusion names no workspace package or a selected or excluded name is invalid.

 @example
 ```ts
 await selectPnprPublishedNames({ workspacePackages: [...await readWorkspaceEntries({ rootDir: '.' })] });
 ```
 */
export async function selectPnprPublishedNames(
  {
    workspacePackages,
    excludedPackages = PNPR_EXCLUDED_PACKAGES,
    rootDir = REPOSITORY_ROOT,
  }: {
    readonly workspacePackages: readonly WorkspaceEntry[];
    readonly excludedPackages?: Readonly<Record<string, string>>;
    readonly rootDir?: string;
  },
): Promise<readonly string[]> {
  /**
   Names present in the workspace, for validating exclusions.
   */
  const workspaceNames: ReadonlySet<string> = new Set(workspacePackages.map(function toName(
    workspacePackage: WorkspaceEntry,
  ) {
    return workspacePackage.name;
  },),);
  /**
   Exclusions that no longer match a workspace package.
   */
  const staleExclusions = Object.keys(excludedPackages,)
    .filter(function isStale(name,) {
      return !workspaceNames.has(name,);
    },);
  if (staleExclusions.length > 0)
    throw new Error(`pnpr config: exclusions name no workspace package: ${staleExclusions.join(', ',)}`,);

  /**
   Workspace packages not removed by the directory, version, or reviewed-exclusion rules.
   */
  const candidates = workspacePackages
    .filter(function isCandidate(workspacePackage: WorkspaceEntry,) {
      return (!workspacePackage.directory
        .startsWith(PNPR_TEST_FIXTURE_DIRECTORY_PREFIX,))
        // npm refuses to pack or publish a manifest without a version.
        && ((typeof workspacePackage.manifest
          .version) === 'string')
        && (!Object.hasOwn(
          excludedPackages,
          workspacePackage.name,
        ));
    },);
  /**
   Entry-point verdicts for every candidate, analyzed together.
   */
  const analyzed = await Promise.all(candidates.map(async function analyze(
    workspacePackage: WorkspaceEntry,
  ) {
    return {
      workspacePackage,
      analysis: await analyzeManifestEntryPoints({
        manifest: workspacePackage.manifest,
        packageDirectory: join(
          rootDir,
          workspacePackage.directory,
        ),
      },),
    };
  },),);
  /**
   Sorted names that publish to pnpr.
   */
  const publishedNames: string[] = [];
  for (const item of analyzed) {
    /**
     One analyzed workspace package and its entry-point verdict.
     */
    const {
      workspacePackage,
      analysis,
    } = item;
    if (!analysis.hasEntryPoint) {
      if (analysis.sourceOnlyEntries
        .length
        > 0) {
        /**
         Entries whose targets name only TypeScript source with runtime code.
         */
        const entries = analysis
          .sourceOnlyEntries
          .map(function describeEntry(entry,) {
            return `${entry.entry} (${entry.targets
              .join(', ',)})`;
          },)
          .join(', ',);
        moduleLogger.warn(`${workspacePackage.name} does not publish: nothing would be left to import or run; exports entries name TypeScript source with runtime code: ${entries}`,);
      }
      continue;
    }
    publishedNames.push(workspacePackage.name,);
  }
  publishedNames.sort();
  for (const name of [
    ...publishedNames,
    ...Object.keys(excludedPackages,),
  ])
    assertPnprPackageName({ name, },);
  return publishedNames;
}

//endregion Which workspace packages publish to pnpr
