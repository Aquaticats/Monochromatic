/**
 Finding every committed build from what Git tracks, and reading Git's answers about the files a build changed.

 A tracked file under a package's `bundle/node/` or `dist/` folder marks that package as a committed build, so a plugin
 added later is found without a list here.

 @module
 */

import {
  type Absence,
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';
import { pantsCommandLineOf, } from './pants-task-invocation.ts';

//region Constants

/**
 The part of a tracked path that shows a committed plugin bundle and where the plugin folder ends.
 */
const BUNDLE_FOLDER_MARKER = '/bundle/node/';

/**
 The part of a tracked path that shows a committed build under a package's `dist/` folder.
 */
const DIST_FOLDER_MARKER = '/dist/';

/**
 The prefix every workspace package folder starts with.
 */
const PACKAGE_PREFIX = 'package/';

/**
 The separator between path segments and between a plugin's folder and its name.
 */
const PATH_SEPARATOR = '/';

//endregion Constants

//region What a committed build is

/**
 One package folder with committed build files, and the folder those files sit in.
 */
export type CommittedPluginBundle = {
  /**
   The repository-relative package folder, which is what the build task names.
   */
  readonly plugin: string;
  /**
   The repository-relative built folder whose files the build task rewrites.
   */
  readonly folder: string;
  /**
   The tracked files under that folder, ordered.
   */
  readonly files: readonly string[];
};

//endregion What a committed build is

//region Finding every committed build

/**
 The workspace package folder and built folder one tracked path belongs to, when it belongs to one.

 @param path - one repository-relative tracked path

 @returns the package folder and built folder, or {@link NOTHING_FOUND} for a path outside a workspace package's built
   folder

 @example
 ```ts
 builtFolderOf({ path: 'package/claude-code-plugin/guardrail/bundle/node/index.mjs' });
 ```
 */
function builtFolderOf({ path, }: { readonly path: string; },): Absence<{
  readonly plugin: string;
  readonly folder: string;
}> {
  if (!path.startsWith(PACKAGE_PREFIX,)) return NOTHING_FOUND;
  /**
   Where the tracked path enters a committed plugin bundle folder.
   */
  const bundleAt = path.indexOf(BUNDLE_FOLDER_MARKER,);
  if (bundleAt > 0) {
    /**
     The workspace package folder holding the built folder.
     */
    const plugin = path.slice(
      0,
      bundleAt,
    );
    return present({
      plugin,
      folder: `${plugin}${BUNDLE_FOLDER_MARKER.slice(
        0,
        -1,
      )}`,
    },);
  }
  /**
   Where the tracked path enters a committed `dist/` folder.
   */
  const distAt = path.indexOf(DIST_FOLDER_MARKER,);
  if (distAt > 0) {
    /**
     The workspace package folder holding the built folder.
     */
    const plugin = path.slice(
      0,
      distAt,
    );
    return present({
      plugin,
      folder: `${plugin}${DIST_FOLDER_MARKER.slice(
        0,
        -1,
      )}`,
    },);
  }
  return NOTHING_FOUND;
}

/**
 Every workspace package folder with committed build files, each once and ordered.

 A tracked file under a package's `bundle/node/` or `dist/` folder marks that folder as a committed build, so a plugin
 added later needs no entry here.

 @param trackedPaths - every path Git tracks in the checkout

 @returns each package's folder, its built folder, and its tracked built files, ordered

 @example
 ```ts
 committedPluginBundlesOf({ trackedPaths: ['package/x/plugin/bundle/node/index.mjs'] });
 ```
 */
export function committedPluginBundlesOf({
  trackedPaths,
}: {
  readonly trackedPaths: readonly string[];
},): readonly CommittedPluginBundle[] {
  /**
   The built folders found so far, by package folder.
   */
  const bundlesByPlugin = new Map<string, {
    readonly plugin: string;
    readonly folder: string;
    readonly files: Set<string>;
  }>();
  for (const path of trackedPaths) {
    /**
     The built folder this tracked path names, when it names one.
     */
    const built = builtFolderOf({ path, },);
    if (!built.present) continue;
    /**
     What has already been recorded for this package.
     */
    const held = bundlesByPlugin.get(built.value
      .plugin,);
    if (held === undefined) {
      bundlesByPlugin.set(
        built.value
          .plugin,
        {
          plugin: built.value
            .plugin,
          folder: built.value
            .folder,
          files: new Set([
            path,
          ],),
        },
      );
      continue;
    }
    held.files
      .add(path,);
  }
  return [...bundlesByPlugin.values(),]
    .map(function bundleOf(held,) {
      return {
        plugin: held.plugin,
        folder: held.folder,
        files: [...held.files,].toSorted(function byPath(
          left: string,
          right: string,
        ): number {
          return left
            .localeCompare(right,);
        },),
      };
    },)
    .toSorted(function byPluginPath(
      left: CommittedPluginBundle,
      right: CommittedPluginBundle,
    ): number {
      return left.plugin
        .localeCompare(right.plugin,);
    },);
}

/**
 The plugin's own name, as its folder spells it in its last segment.

 @param plugin - the repository-relative package folder

 @returns the name after its last folder separator

 @example
 ```ts
 pluginNameOf({ plugin: 'package/claude-code-plugin/guardrail' }); // 'guardrail'
 ```
 */
export function pluginNameOf({ plugin, }: { readonly plugin: string; },): string {
  /**
   Where the last folder separator stands.
   */
  const separatorAt = plugin.lastIndexOf(PATH_SEPARATOR,);
  return separatorAt === (-1) ? plugin : plugin.slice(separatorAt + 1,);
}

/**
 The package task that rebuilds one plugin's committed files.

 @param plugin - the repository-relative package folder

 @returns the package task's target address

 @example
 ```ts
 pluginBuildTaskOf({ plugin: 'package/claude-code-plugin/guardrail' });
 // '//package/claude-code-plugin/guardrail:build'
 ```
 */
export function pluginBuildTaskOf({ plugin, }: { readonly plugin: string; },): string {
  return `//${plugin}:build`;
}

/**
 The one command a person runs to rebuild one plugin's committed files.

 @param plugin - the repository-relative package folder

 @returns the command the red check prints

 @example
 ```ts
 pluginBuildCommandOf({ plugin: 'package/claude-code-plugin/guardrail' });
 // 'pants --no-pantsd export-codegen //package/claude-code-plugin/guardrail:build'
 ```
 */
export function pluginBuildCommandOf({ plugin, }: { readonly plugin: string; },): string {
  return pantsCommandLineOf({ task: pluginBuildTaskOf({ plugin, },), },);
}

/**
 The package folder and built folder one repository-relative path sits under, when it names a committed build file.

 @param path - repository-relative path

 @returns the package folder and built folder, or nothing for a path outside a package's built folder

 @example
 ```ts
 builtFolderOfPath({ path: 'package/a/plugin/bundle/node/index.mjs' });
 ```
 */
export function builtFolderOfPath({ path, }: { readonly path: string; },): Absence<{
  readonly plugin: string;
  readonly folder: string;
}> {
  return builtFolderOf({ path, },);
}

//endregion Finding every committed build
