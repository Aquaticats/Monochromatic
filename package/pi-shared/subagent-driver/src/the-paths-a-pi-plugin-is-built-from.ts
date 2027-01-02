/**
 The plugins whose inputs a set of changed paths touches: a plugin's own folder, every workspace package it reaches through its
 manifest's dependency fields, and the checkout's lock and workspace catalog.

 A commit that changes one package's sources changes the bytes of the bundles that inline that package and leaves every other bundle as
 it was. So a plugin is stale only when a changed path lies in one of its input folders, or the lock file or the workspace catalog
 moved.

 @module
 */

import {
  type PiPluginBuiltFile,
  LOCK_FILE_NAME,
  WORKSPACE_FILE_NAME,
} from './built-files-of-the-pi-plugins.ts';
import type { WorkspacePackage, } from './a-workspace-package-of-a-manifest.ts';

//region Constants

/**
 The root files whose change makes every plugin stale, because they decide the third-party versions every bundle is built with.
 */
const FILES_EVERY_PLUGIN_READS: ReadonlySet<string> = new Set<string>([
  LOCK_FILE_NAME,
  WORKSPACE_FILE_NAME,
],);

//endregion Constants

//region Which plugins a change touches

/**
 Says whether a changed path lies inside a package folder.

 @param path - a file path below the checkout, with forward slashes

 @param folder - the package's folder below the checkout

 @returns whether the path is the folder itself or lies below it

 @example
 ```ts
 const inside = pathLiesInPackage({ path: 'package/alpha/core/src/index.ts', folder: 'package/alpha/core', },);
 ```
 */
function pathLiesInPackage({
  path,
  folder,
}: {
  readonly path: string;
  readonly folder: string;
}): boolean {
  return (path === folder) || path.startsWith(`${folder}/`,);
}

/**
 The folders of a plugin and every workspace package it reaches through its manifest dependency names.

 @param plugin - the plugin whose bundle is asked about

 @param byFolder - every workspace package of the checkout, keyed by its folder below the checkout

 @param byName - every workspace package of the checkout, keyed by its manifest name

 @returns every folder the plugin's bundle is built from

 @example
 ```ts
 const folders = inputFoldersOfPlugin({ plugin, byFolder, byName, },);
 ```
 */
function inputFoldersOfPlugin({
  plugin,
  byFolder,
  byName,
}: {
  readonly plugin: PiPluginBuiltFile;
  readonly byFolder: ReadonlyMap<string, WorkspacePackage>;
  readonly byName: ReadonlyMap<string, WorkspacePackage>;
}): ReadonlySet<string> {
  /**
   Every folder this walk has reached, which starts with the plugin's own folder whatever its manifest said.
   */
  const folders = new Set<string>([plugin.name,],);
  /**
   The plugin's workspace package, when its manifest named one.
   */
  const own = byFolder.get(plugin.name,);
  if (own === undefined) {
    return folders;
  }
  /**
   The workspace packages still to follow, each visited once so a dependency cycle ends.
   */
  const toVisit: WorkspacePackage[] = [own,];
  /**
   The names of the workspace packages already visited.
   */
  const visited = new Set<string>();
  while (toVisit.length > 0) {
    /**
     The next workspace package to visit.
     */
    const workspacePackage = toVisit.pop();
    if ((workspacePackage === undefined) || visited.has(workspacePackage.name,)) {
      continue;
    }
    visited.add(workspacePackage.name,);
    folders.add(workspacePackage.folder,);
    for (const dependencyName of workspacePackage.dependencyNames) {
      /**
       The workspace package that dependency names, absent when it names an external package.
       */
      const dependency = byName.get(dependencyName,);
      if (dependency !== undefined) {
        toVisit.push(dependency,);
      }
    }
  }
  return folders;
}

/**
 The plugins a commit's changed paths make stale.

 @param plugins - every plugin the checkout owes a build for, in the order their folders were read

 @param changedPaths - the paths below the checkout a commit changed, with forward slashes

 @param workspacePackages - every workspace package of the checkout, keyed by its manifest name

 @returns the plugins whose inputs changed, in the order the plugins were read

 @example
 ```ts
 const stale = pluginsWhoseInputsChanged({ plugins, changedPaths: ['pnpm-lock.yaml'], workspacePackages, },);
 ```
 */
export function pluginsWhoseInputsChanged({
  plugins,
  changedPaths,
  workspacePackages,
}: {
  readonly plugins: readonly PiPluginBuiltFile[];
  readonly changedPaths: readonly string[];
  readonly workspacePackages: ReadonlyMap<string, WorkspacePackage>;
}): readonly PiPluginBuiltFile[] {
  if (changedPaths.length === 0) {
    return [];
  }
  if (changedPaths.some(function isEveryPluginsInput(path: string,): boolean {
    return FILES_EVERY_PLUGIN_READS.has(path,);
  },)) {
    return plugins;
  }
  /**
   The workspace packages keyed by the folder they sit in, so a plugin finds its own manifest record by its folder.
   */
  const byFolder = new Map<string, WorkspacePackage>();
  for (const workspacePackage of workspacePackages.values()) {
    byFolder.set(
      workspacePackage.folder,
      workspacePackage,
    );
  }
  return plugins.filter(function hasAChangedInput(plugin: PiPluginBuiltFile,): boolean {
    /**
     Every folder the plugin's bundle is built from.
     */
    const folders = inputFoldersOfPlugin({
      plugin,
      byFolder,
      byName: workspacePackages,
    },);
    for (const folder of folders) {
      if (changedPaths.some(function liesInFolder(path: string,): boolean {
        return pathLiesInPackage({
          path,
          folder,
        },);
      },)) {
        return true;
      }
    }
    return false;
  },);
}

/**
 Picks the changed paths that the bundles of some plugins are made from.

 @param plugins - plugins a build is asked for

 @param changedPaths - paths below the checkout that changed, with forward slashes

 @param workspacePackages - every workspace package of the checkout, keyed by its manifest name

 @returns paths one of those builds would read, in the order given

 @example
 ```ts
 const inputs = changedInputsOf({ plugins, changedPaths: ['package/ssg/site/src/new-article.mdx'], workspacePackages, },);
 ```
 */
export function changedInputsOf({
  plugins,
  changedPaths,
  workspacePackages,
}: {
  readonly plugins: readonly PiPluginBuiltFile[];
  readonly changedPaths: readonly string[];
  readonly workspacePackages: ReadonlyMap<string, WorkspacePackage>;
}): readonly string[] {
  /**
   The workspace packages keyed by the folder they sit in.
   */
  const byFolder = new Map<string, WorkspacePackage>(Array.from(
    workspacePackages.values(),
    function withItsFolder(workspacePackage: WorkspacePackage,): readonly [
      string,
      WorkspacePackage,
    ] {
      return [
        workspacePackage.folder,
        workspacePackage,
      ];
    },
  ),);
  /**
   Every folder one of the bundles is built from.
   */
  const folders = [...new Set<string>(plugins.flatMap(function foldersOf(plugin: PiPluginBuiltFile,): readonly string[] {
    return [...inputFoldersOfPlugin({
      plugin,
      byFolder,
      byName: workspacePackages,
    },),];
  },),),];
  return changedPaths.filter(function isAnInput(path: string,): boolean {
    return FILES_EVERY_PLUGIN_READS.has(path,)
      || folders.some(function holdsThePath(folder: string,): boolean {
        return pathLiesInPackage({
          path,
          folder,
        },);
      },);
  },);
}

//endregion Which plugins a change touches
