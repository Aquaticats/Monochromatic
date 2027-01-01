/**
 Resolving one import specifier of a package source file to the file it reads: relative paths, workspace package names
 through their manifests' `exports` and `imports`, built output mapped back to its source, and text imports.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import type { BuiltEntrySources, } from './ci-push-checks-package-tests-built-entries.ts';
import {
  builtSourceOf,
  fileAtPath,
  withoutQueryOrHash,
  workspaceFolderOf,
  type WorkspacePackage,
  type WorkspacePackageIndex,
} from './ci-push-checks-package-tests-import-paths.ts';
import {
  exportTargetsForSubpath,
  packageTargetsOf,
  targetStringsOf,
} from './ci-push-checks-package-tests-export-map.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Shapes

/**
 A file a specifier resolves to, or why it resolves to none.
 */
export type ImportResolution =
  | {
    /**
     The file read.
     */
    readonly kind: 'file';
    /**
     The repository-relative path of the file.
     */
    readonly file: string;
    /**
     Whether the file was reached through a built path whose configured source the rolldown configuration did not name.
     */
    readonly unconfirmedBuilt?: boolean;
  }
    | {
    /**
     A built file of the importing package itself, which no other package's selection depends on.
     */
      readonly kind: 'own-built';
    /**
     The source file mapped from the built path, when the tree holds it.
     */
      readonly file?: string;
    /**
     Whether the configured source of the built file could not be read.
     */
    readonly unconfirmedBuilt?: boolean;
    }
    | {
    /**
     A built file of another package whose source could not be mapped.
     */
      readonly kind: 'unmapped-built';
    /**
     The package folder whose built file it is.
     */
      readonly folder: string;
    /**
     Whether the configured source of the built file could not be read.
     */
    readonly unconfirmedBuilt?: boolean;
    }
    | {
    /**
     A specifier no file of the tree answers.
     */
      readonly kind: 'unresolved';
    }
    | {
    /**
     A `node:` builtin, absolute path or registry package, which no package of the workspace owns.
     */
      readonly kind: 'unresolved-external';
    };

//endregion Shapes

//region Reading one target and one workspace name

/**
 Whether a parsed JSON value is an object with named fields.

 @param value - the parsed value

 @returns whether fields can be read from it by name

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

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
function builtSourceForResolution({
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
  const folder = workspaceFolderOf(`${builtPath}/x`,);
  if (!folder.present) return {
    folder: '',
    confirmed: false,
  };
  const entries = builtEntriesByFolder?.get(folder.value,);
  const mapped = entries?.sources
    .get(builtPath,);
  if (mapped !== undefined) return {
    folder: folder.value,
    file: mapped,
    confirmed: true,
  };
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
function targetResolutionOf({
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

/**
 The workspace package one specifier names, when it names one.

 @param specifier - the module specifier

 @param packages - the workspace packages of the commit

 @returns the package and the subpath key its remainder names

 @example
 ```ts
 workspaceSpecifierOf({ specifier: '@scope/a/ts', packages });
 ```
 */
function workspaceSpecifierOf({
  specifier,
  packages,
}: {
  readonly specifier: string;
  readonly packages: WorkspacePackageIndex;
},): Absence<{
  readonly workspacePackage: WorkspacePackage;
  readonly subpath: string;
}> {
  /**
   The parts the specifier is made of.
   */
  const parts = specifier.split('/',);
  /**
   How many parts a package name holds: two for a scoped name, one for an unscoped name.
   */
  const namePartCount = specifier.startsWith('@',) ? 2 : 1;
  if (parts.length < namePartCount) return NOTHING_FOUND;
  /**
   The package's name as the specifier spells it.
   */
  const name = parts.slice(
    0,
    namePartCount,
  )
    .join('/',);
  /**
   The workspace package that name declares, when one does.
   */
  const workspacePackage = packages.byName
    .get(name,);
  if (workspacePackage === undefined) return NOTHING_FOUND;
  /**
   The remainder after the package name.
   */
  const rest = parts.slice(namePartCount,)
    .join('/',);
  return present({
    workspacePackage,
    subpath: rest === '' ? '.' : `./${rest}`,
  },);
}

//endregion Reading one target and one workspace name

//region Resolving one specifier


/**
 Resolves one relative specifier against the importing file, mapping built output back to source and treating an
 unresolved file of the importing package's own build as its own business.

 @param from - the importing file's repository-relative path

 @param specifier - the relative specifier

 @param paths - every path the commit's tree holds

 @returns the file it resolves to, or why it resolves to none

 @example
 ```ts
 relativeResolutionOf({ from: 'package/a/core/src/index.ts', specifier: './b.ts', paths });
 ```
 */
export function relativeResolutionOf({
  from,
  specifier,
  paths,
  builtEntriesByFolder,
}: {
  readonly from: string;
  readonly specifier: string;
  readonly paths: ReadonlySet<string>;
  readonly builtEntriesByFolder?: ReadonlyMap<string, BuiltEntrySources>;
},): ImportResolution {
  /**
   The specifier without a query or hash suffix.
   */
  const cleanSpecifier = withoutQueryOrHash(specifier,);
  /**
   The repository-relative path it names before extension candidates.
   */
  const base = posix.normalize(posix.join(
    posix.dirname(from,),
    cleanSpecifier,
  ),);
  /**
   The source file mapped from a built path, when it is one.
   */
  const built = builtSourceForResolution({
    builtPath: base,
    paths,
    ...(builtEntriesByFolder === undefined ? {} : { builtEntriesByFolder, }),
  },);
  if (built.folder !== '') {
    /**
     The importing file's package folder.
     */
    const fromFolder = workspaceFolderOf(from,);
    const unconfirmed = built.confirmed ? {} : { unconfirmedBuilt: true, };
    if (fromFolder.present && (fromFolder.value === built.folder)) {
      return built.file === undefined ? {
        kind: 'own-built',
        ...unconfirmed,
      } : {
        kind: 'own-built',
        file: built.file,
        ...unconfirmed,
      };
    }
    return built.file === undefined ? {
      kind: 'unmapped-built',
      folder: built.folder,
      ...unconfirmed,
    } : {
      kind: 'file',
      file: built.file,
      ...unconfirmed,
    };
  }
  /**
   The file the path directly names.
   */
  const found = fileAtPath({
    base,
    paths,
  },);
  if (found.present) return {
    kind: 'file',
    file: found.value,
  };
  return { kind: 'unresolved', };
}

/**
 Resolves one `#` package-imports specifier through the importing package's `imports` map.

 @param from - the importing file's repository-relative path

 @param specifier - the private specifier

 @param paths - every path the commit's tree holds

 @param packages - the workspace packages of the commit

 @returns the file it resolves to, or why it resolves to none

 @example
 ```ts
 privateResolutionOf({ from: 'package/a/core/src/index.ts', specifier: '#sinks', paths, packages });
 ```
 */
function privateResolutionOf({
  from,
  specifier,
  paths,
  packages,
  builtEntriesByFolder,
}: {
  readonly from: string;
  readonly specifier: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
  readonly builtEntriesByFolder?: ReadonlyMap<string, BuiltEntrySources>;
},): ImportResolution {
  /**
   The importing file's package folder.
   */
  const folder = workspaceFolderOf(from,);
  if (!folder.present) return { kind: 'unresolved', };
  /**
   The importing package's manifest entry.
   */
  const workspacePackage = packages.byFolder
    .get(folder.value,);
  /**
   The manifest's `imports` map.
   */
  const importsField = workspacePackage?.manifest
    .imports;
  if (!isRecord(importsField,)) return { kind: 'unresolved', };
  /**
   The targets the private specifier names.
   */
  const targets = specifier in importsField
    ? targetStringsOf(importsField[specifier],)
    : exportTargetsForSubpath({
      exportsField: importsField,
      subpath: specifier,
    },);
  for (const target of targets) {
    /**
     The resolution of one target string.
     */
    const resolution = targetResolutionOf({
      folder: folder.value,
      target,
      paths,
      ...(builtEntriesByFolder === undefined ? {} : { builtEntriesByFolder, }),
    },);
    if (resolution.kind !== 'unresolved') return resolution;
  }
  return { kind: 'unresolved', };
}

/**
 Resolves one workspace package specifier through the package's own export map.

 @param specifier - the workspace package specifier

 @param paths - every path the commit's tree holds

 @param packages - the workspace packages of the commit

 @returns the file it resolves to, or why it resolves to none

 @example
 ```ts
 workspaceResolutionOf({ specifier: '@scope/a/ts/index.ts', paths, packages });
 ```
 */
function workspaceResolutionOf({
  specifier,
  paths,
  packages,
  builtEntriesByFolder,
}: {
  readonly specifier: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
  readonly builtEntriesByFolder?: ReadonlyMap<string, BuiltEntrySources>;
},): ImportResolution {
  /**
   The workspace package and subpath the specifier names.
   */
  const named = workspaceSpecifierOf({
    specifier,
    packages,
  },);
  if (!named.present) {
    // A scoped workspace package name that no manifest declares is a workspace import the graph cannot resolve.
    return specifier.startsWith('@monochromatic-dev/',) ? { kind: 'unresolved', } : {
      kind: 'unresolved-external',
    };
  }
  /**
   The target strings the package publishes for the subpath.
   */
  const targets = packageTargetsOf({
    workspacePackage: named.value
      .workspacePackage,
    subpath: named.value
      .subpath,
  },);
  if ((targets.length === 0) && (named.value
    .subpath
    === '.')) {
    /**
     The package's conventional source entry, when no export field names a target.
     */
    const entry = fileAtPath({
      base: `${named.value
        .workspacePackage
        .folder}/src/index`,
      paths,
    },);
    if (entry.present) return {
      kind: 'file',
      file: entry.value,
    };
  }
  for (const target of targets) {
    /**
     The resolution of one target string.
     */
    const resolution = targetResolutionOf({
      folder: named.value
        .workspacePackage
        .folder,
      target,
      paths,
      ...(builtEntriesByFolder === undefined ? {} : { builtEntriesByFolder, }),
    },);
    if (resolution.kind === 'file') return resolution;
    if (resolution.kind === 'unmapped-built') return resolution;
    if (resolution.kind === 'own-built') return resolution;
  }
  return { kind: 'unresolved', };
}

/**
 Resolves one import specifier of one file, ignoring `node:` builtins and registry packages.

 @param from - the importing file's repository-relative path

 @param specifier - the module specifier as written

 @param paths - every path the commit's tree holds

 @param packages - the workspace packages of the commit

 @returns the file it resolves to, or why it resolves to none, `unresolved-external` for a registry package

 @example
 ```ts
 importResolutionOf({ from: 'package/a/core/src/index.ts', specifier: '../b/core/ts', paths, packages });
 ```
 */
export function importResolutionOf({
  from,
  specifier,
  paths,
  packages,
  builtEntriesByFolder,
}: {
  readonly from: string;
  readonly specifier: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
  readonly builtEntriesByFolder?: ReadonlyMap<string, BuiltEntrySources>;
},): ImportResolution {
  if ((specifier === '') || specifier.startsWith('node:',)) return { kind: 'unresolved-external', };
  if (specifier.startsWith('.',)) {
    return relativeResolutionOf({
      from,
      specifier,
      paths,
      ...(builtEntriesByFolder === undefined ? {} : { builtEntriesByFolder, }),
    },);
  }
  if (specifier.startsWith('#',)) {
    return privateResolutionOf({
      from,
      specifier,
      paths,
      packages,
      ...(builtEntriesByFolder === undefined ? {} : { builtEntriesByFolder, }),
    },);
  }
  if (specifier.startsWith('/',)) return { kind: 'unresolved-external', };
  return workspaceResolutionOf({
    specifier,
    paths,
    packages,
    ...(builtEntriesByFolder === undefined ? {} : { builtEntriesByFolder, }),
  },);
}

//endregion Resolving one specifier
