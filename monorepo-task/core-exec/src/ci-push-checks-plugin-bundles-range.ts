/**
 Deciding whether a push's range changes anything a committed plugin build reads.

 The check runs in the quick job after the pnpm dependencies are prepared. On a push whose range changes no plugin package
 or workspace dependency and no root build input, it exits without running a build.

 @module
 */

import type { CommittedPluginBundle, } from './ci-push-checks-plugin-bundles-discovery.ts';
import {
  coveredFoldersOf,
  manifestGraphOf,
  type ManifestFile,
} from './ci-push-checks-manifests.ts';
import { folderOfPath, } from './ci-push-checks-paths.ts';
import { isChangelogPath, } from './ci-push-checks-ignored-range-changes.ts';

//region Constants

/**
 The root files every plugin build reads, so a change to one of them rebuilds every bundle.

 These are the root configuration, lock and Browserslist files the bundler or the task that starts it reads; a push that
 changes none of them and nothing under a build's own package folders runs no build.
 */
export const BUILD_ROOT_INPUTS: readonly string[] = [
  '.browserslistrc',
  'browserslist-data.lock.json',
  'pants.toml',
  'node.config.json',
  'package.json',
  'pnpm-lock.yaml',
  'pnpm-workspace.yaml',
  'tsconfig.json',
];

/**
 The name of a workspace package manifest, which is the file the dependency graph reads.
 */
const PACKAGE_MANIFEST_NAME = 'package.json';

//endregion Constants

//region Reading the range

/**
 Every tracked manifest path one graph is read from.

 @param trackedPaths - every path Git tracks in the checkout

 @returns each tracked package manifest path

 @example
 ```ts
 trackedManifestsOf({ trackedPaths: ['package/x/y/package.json'] });
 ```
 */
export function trackedManifestsOf({ trackedPaths, }: { readonly trackedPaths: readonly string[]; },): readonly string[] {
  return trackedPaths.filter(function isManifest(path: string,): boolean {
    /**
     The workspace package folder that holds this path, when it sits in one.
     */
    const folder = folderOfPath(path,);
    if (!folder.present) return false;
    return path === `${folder.value}/${PACKAGE_MANIFEST_NAME}`;
  },);
}

/**
 Whether any changed path is read by one of the committed builds.

 @param bundles - every committed build in this checkout

 @param changedPaths - the paths the check's range changed

 @param manifests - that checkout's workspace manifests

 @returns whether any bundle's source or a root build input changed

 @example
 ```ts
 buildsAffectedByChangedPaths({ bundles, changedPaths: ['doc/a.md'], manifests: [] }); // false
 ```
 */
export function buildsAffectedByChangedPaths({
  bundles,
  changedPaths,
  manifests,
}: {
  readonly bundles: readonly CommittedPluginBundle[];
  readonly changedPaths: readonly string[];
  readonly manifests: readonly ManifestFile[];
},): boolean {
  /**
   The dependency graph over the checkout's workspace manifests.
   */
  const graph = manifestGraphOf(manifests,);
  /**
   Every package folder one committed build reads, its own and its transitive workspace dependencies'.
   */
  const buildFolders = new Set<string>();
  for (const bundle of bundles) {
    for (const folder of coveredFoldersOf({
      subjects: [bundle.plugin,],
      graph,
    },)) buildFolders.add(folder,);
  }
  /**
   The root build inputs, as a set for one lookup per changed path.
   */
  const rootInputs = new Set(BUILD_ROOT_INPUTS,);
  return changedPaths.some(function isRead(path: string,): boolean {
    if (isChangelogPath(path,)) return false;
    if (rootInputs.has(path,)) return true;
    /**
     The workspace package folder this changed path belongs to, when it belongs to one.
     */
    const folder = folderOfPath(path,);
    return folder.present && buildFolders.has(folder.value,);
  },);
}

//endregion Reading the range
