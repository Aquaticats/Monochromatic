/**
 Resolving one built output path to the source entry its package's rolldown configuration names, or the fallback guess
 when it names none, and resolving one package manifest target to its file.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import type { BuiltEntrySources, } from './ci-push-checks-package-tests-built-entries.ts';
import {
  builtSourceOf,
  fileAtPath,
  workspaceFolderOf,
} from './ci-push-checks-package-tests-import-paths.ts';
import type { ImportResolution, } from './ci-push-checks-package-tests-import-resolution.ts';

/**
 One built path's folder and source, confirmed by the package's rolldown configuration when it names the built file.

 @param builtPath - the repository-relative built path

 @param paths - every path the commit's tree holds

 @param builtEntriesByFolder - each package's built entry sources, when the graph read them

 @returns the package folder, its source file when one maps, and whether the configuration confirmed the source

 @example
 ```ts
 builtSourceForResolution({ builtPath: 'package/a/core/dist/final/node/index.mjs', paths, builtEntriesByFolder });
 ```
 */
export function builtSourceForResolution({
  builtPath,
  paths,
  builtEntriesByFolder,
}: {
  readonly builtPath: string;
  readonly paths: ReadonlySet<string>;
  readonly builtEntriesByFolder?: ReadonlyMap<string, BuiltEntrySources>;
}): {
  readonly folder: string;
  readonly file?: string;
  readonly confirmed: boolean;
} {
  /**
   The package folder the built path sits in, when one does.
   */
  const folder = workspaceFolderOf(`${builtPath}/x`,);
  if (!folder.present) return {
    folder: '',
    confirmed: false,
  };
  /**
   The package's built entry sources, when the graph read them.
   */
  const entries = builtEntriesByFolder?.get(folder.value,);
  /**
   The configured source of this built path, when the configuration names it.
   */
  const mapped = entries?.sources
    .get(builtPath,);
  if (mapped !== undefined) return {
    folder: folder.value,
    file: mapped,
    confirmed: true,
  };
  /**
   The source the old built path guess maps it to, when no configuration named it.
   */
  const heuristic = builtSourceOf({
    builtPath,
    paths,
  },);
  if (heuristic.folder === '') return {
    folder: '',
    confirmed: false,
  };
  return {
    folder: heuristic.folder,
    ...(heuristic.file === undefined ? {} : { file: heuristic.file, }),
    confirmed: false,
  };
}

/**
 One target string resolved against the package that owns the map.

 @param folder - the folder of the package that declares the target

 @param target - the target string, relative to that folder

 @param paths - every path the commit's tree holds

 @returns the file it resolves to, or the reason it resolves to none

 @example
 ```ts
 targetResolutionOf({ folder: 'package/a/core', target: './src/index.ts', paths });
 ```
 */
export function targetResolutionOf({
  folder,
  target,
  paths,
  builtEntriesByFolder,
}: {
  readonly folder: string;
  readonly target: string;
  readonly paths: ReadonlySet<string>;
  readonly builtEntriesByFolder?: ReadonlyMap<string, BuiltEntrySources>;
},): ImportResolution {
  if (!target.startsWith('./',)) return { kind: 'unresolved', };
  /**
   The repository-relative path the target names.
   */
  const joined = posix.normalize(posix.join(
    folder,
    target,
  ),);
  /**
   The source file mapped from a built target, when it is one.
   */
  const built = builtSourceForResolution({
    builtPath: joined,
    paths,
    ...(builtEntriesByFolder === undefined ? {} : { builtEntriesByFolder, }),
  },);
  if (built.folder !== '') {
    /**
     The field marking a built file whose configured source could not be read.
     */
    const unconfirmed = built.confirmed ? {} : { unconfirmedBuilt: true, };
    if (built.file !== undefined) return {
      kind: 'file',
      file: built.file,
      ...unconfirmed,
    };
    return {
      kind: 'unmapped-built',
      folder: built.folder,
      ...unconfirmed,
    };
  }
  /**
   The file the target path itself names.
   */
  const found = fileAtPath({
    base: joined,
    paths,
  },);
  return found.present ? {
    kind: 'file',
    file: found.value,
  } : { kind: 'unresolved', };
}
