/**
 Resolving one import specifier of a package source file to the file it reads: relative paths, workspace package names
 through their manifests' `exports` and `imports`, built output mapped back to its source, and text imports.

 Imports only `node:` builtins and sibling modules that do, because the plan runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import {
  builtSourceOf,
  fileAtPath,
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
}: {
  readonly from: string;
  readonly specifier: string;
  readonly paths: ReadonlySet<string>;
},): ImportResolution {
  /**
   The specifier without a query or hash suffix.
   */
  const cleanSpecifier = specifier.split(/[?#]/,)[0] ?? specifier;
  /**
   The repository-relative path it names before extension candidates.
   */
  const base = posix.normalize(posix.join(
    posix.dirname(from,),
    cleanSpecifier,
  ),);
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
  /**
   The source file mapped from a built path, when it is one.
   */
  const built = builtSourceOf({
    builtPath: base,
    paths,
  },);
  if (built.folder !== '') {
    /**
     The importing file's package folder.
     */
    const fromFolder = workspaceFolderOf(from,);
    if (fromFolder.present && (fromFolder.value === built.folder)) {
      return built.file === undefined ? { kind: 'own-built', } : {
        kind: 'own-built',
        file: built.file,
      };
    }
    return built.file === undefined ? {
      kind: 'unmapped-built',
      folder: built.folder,
    } : {
      kind: 'file',
      file: built.file,
    };
  }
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
}: {
  readonly from: string;
  readonly specifier: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
},): ImportResolution {
  /**
   The importing file's package folder.
   */
  const folder = workspaceFolderOf(from,);
  if (!folder.present) return { kind: 'unresolved', };
  /**
   The importing package's manifest entry.
   */
  const workspacePackage = packages.byFolder.get(folder.value,);
  /**
   The manifest's `imports` map.
   */
  const importsField = workspacePackage?.manifest.imports;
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
}: {
  readonly specifier: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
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
    workspacePackage: named.value.workspacePackage,
    subpath: named.value.subpath,
  },);
  if ((targets.length === 0) && (named.value.subpath === '.')) {
    /**
     The package's conventional source entry, when no export field names a target.
     */
    const entry = fileAtPath({
      base: `${named.value.workspacePackage.folder}/src/index`,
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
      folder: named.value.workspacePackage.folder,
      target,
      paths,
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
}: {
  readonly from: string;
  readonly specifier: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
},): ImportResolution {
  if ((specifier === '') || specifier.startsWith('node:',)) return { kind: 'unresolved-external', };
  if (specifier.startsWith('.',)) {
    return relativeResolutionOf({
      from,
      specifier,
      paths,
    },);
  }
  if (specifier.startsWith('#',)) {
    return privateResolutionOf({
      from,
      specifier,
      paths,
      packages,
    },);
  }
  if (specifier.startsWith('/',)) return { kind: 'unresolved-external', };
  return workspaceResolutionOf({
    specifier,
    paths,
    packages,
  },);
}

//endregion Resolving one specifier
