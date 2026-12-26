/**
 Resolving one import specifier of a package source file to the file it reads: relative paths, workspace package names
 through their manifests' `exports` and `imports`, built output mapped back to its source, and text imports.

 Imports only `node:` builtins, because the plan runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import type { ManifestFile, } from './ci-push-checks-manifests.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The endings of a source file whose imports the graph reads.
 */
const CODE_FILE_PATTERN = /\.(?:ts|tsx|mts|cts|js|jsx|mjs|cjs)$/;

/**
 The endings of a file TypeScript parses, whose syntax decides whether the graph can trust its imports.
 */
const TYPESCRIPT_FILE_PATTERN = /\.(?:ts|tsx|mts|cts)$/;

/**
 The endings of a declaration file, which no build emits and whose syntax is TypeScript's alone.
 */
const DECLARATION_FILE_PATTERN = /\.d\.(?:ts|mts|cts)$/;

/**
 The file name of a workspace package's manifest.
 */
const PACKAGE_MANIFEST_NAME = 'package.json';

/**
 The folder prefix every workspace package sits under.
 */
const PACKAGE_PREFIX = 'package/';

/**
 The folder under a package where its TypeScript sources sit.
 */
const SOURCE_FOLDER = 'src';

/**
 The code extensions a built file's name can map back from, longest first.
 */
const BUILT_CODE_PATTERN = /\.(?:d\.mts|d\.ts|mjs|cjs|js)$/;

/**
 The built output flavors a source file builds into.
 */
const BUILT_FLAVOR_PATTERN = /^(?:final\/)?(?:node|neutral)\//;

/**
 The published suffix a built command name carries beside its ordinary entry.
 */
const PUBLISHED_SUFFIX = '.published';

//endregion Constants

//region Knowing one workspace package

/**
 One workspace package as far as import resolution reads it.
 */
export type WorkspacePackage = {
  /**
   The package folder, as `package/<category>/<name>`.
   */
  readonly folder: string;
  /**
   The manifest's declared workspace name.
   */
  readonly name: string;
  /**
   The manifest as a parsed object.
   */
  readonly manifest: Readonly<Record<string, unknown>>;
};

/**
 The workspace packages of one commit, by name and by folder, with the folders whose manifest could not be read.
 */
export type WorkspacePackageIndex = {
  /**
   Every readable package by its declared name.
   */
  readonly byName: ReadonlyMap<string, WorkspacePackage>;
  /**
   Every readable package by its folder.
   */
  readonly byFolder: ReadonlyMap<string, WorkspacePackage>;
  /**
   The folders whose manifest could not be read as a package.
   */
  readonly unreadableFolders: ReadonlySet<string>;
};

/**
 Whether a path names a source file whose imports the graph reads.

 @param path - one repository-relative path

 @returns whether the path has a code extension

 @example
 ```ts
 isCodeFilePath('package/logger/core/src/index.ts'); // true
 ```
 */
export function isCodeFilePath(path: string,): boolean {
  return CODE_FILE_PATTERN.test(path,);
}

/**
 Whether a path names a TypeScript file whose syntax the graph checks.

 @param path - one repository-relative path

 @returns whether the file is TypeScript and not a declaration file

 @example
 ```ts
 isParsedTypeScriptPath('package/logger/core/src/index.ts'); // true
 ```
 */
export function isParsedTypeScriptPath(path: string,): boolean {
  return TYPESCRIPT_FILE_PATTERN.test(path,) && (!DECLARATION_FILE_PATTERN.test(path,));
}

/**
 The package folder one path sits in, when it sits in a workspace package folder.

 @param path - one repository-relative path

 @returns `package/<category>/<name>`, or nothing for a path outside every package

 @example
 ```ts
 workspaceFolderOf('package/logger/core/src/index.ts'); // 'package/logger/core'
 ```
 */
export function workspaceFolderOf(path: string,): Absence<string> {
  if (!path.startsWith(PACKAGE_PREFIX,)) return NOTHING_FOUND;
  /**
   The path's parts, of which the folder is the first three.
   */
  const parts = path.split('/',);
  if (parts.length < 4) return NOTHING_FOUND;
  /**
   The folder the first three parts name.
   */
  const folder = parts.slice(
    0,
    3,
  )
    .join('/',);
  return isPackageFolder(folder,) ? present(folder,) : NOTHING_FOUND;
}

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
  return ((typeof value) === 'object') && (value !== null);
}

/**
 The workspace package index of one commit's manifests.

 @param manifests - the commit's manifest files

 @returns the readable packages by name and folder, and the folders whose manifest could not be read

 @example
 ```ts
 workspacePackagesOf([{ path: 'package/a/core/package.json', text: '{"name":"@scope/a"}' }]);
 ```
 */
export function workspacePackagesOf(manifests: readonly ManifestFile[],): WorkspacePackageIndex {
  /**
   The readable packages found so far, by name.
   */
  const byName = new Map<string, WorkspacePackage>();
  /**
   The readable packages found so far, by folder.
   */
  const byFolder = new Map<string, WorkspacePackage>();
  /**
   The folders whose manifest could not be read.
   */
  const unreadableFolders = new Set<string>();
  for (const manifest of manifests) {
    if (!manifest.path.startsWith(PACKAGE_PREFIX,) || (!manifest.path.endsWith(`/${PACKAGE_MANIFEST_NAME}`,))) continue;
    /**
     The folder the manifest sits in.
     */
    const folder = manifest.path.slice(
      0,
      -(PACKAGE_MANIFEST_NAME.length + 1),
    );
    if (!isPackageFolder(folder,)) continue;
    /**
     The parsed manifest, when it can be read as an object.
     */
     let parsed: unknown;
    try {
      parsed = JSON.parse(manifest.text,);
    }
    catch (error) {
      // A manifest that is not JSON leaves its folder's exports unknown, so the selection falls back to the present rule.
      void String(error,);
      unreadableFolders.add(folder,);
      continue;
    }
    if (!isRecord(parsed,) || (typeof parsed.name) !== 'string') {
      unreadableFolders.add(folder,);
      continue;
    }
    /**
     The package this manifest declares.
     */
    const workspacePackage: WorkspacePackage = {
      folder,
      name: parsed.name,
      manifest: parsed,
    };
    byName.set(
      workspacePackage.name,
      workspacePackage,
    );
    byFolder.set(
      folder,
      workspacePackage,
    );
  }
  return {
    byName,
    byFolder,
    unreadableFolders,
  };
}

//endregion Knowing one workspace package

//region Resolving one path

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

/**
 The candidates one module path can resolve to: the path itself, its TypeScript source for an emitted extension, its
 extensioned forms and its folder index.

 @param base - the repository-relative module path without an extension

 @returns the candidate paths in lookup order

 @example
 ```ts
 moduleCandidatesOf('package/a/core/src/index'); // ['package/a/core/src/index.ts', ...]
 ```
 */
function moduleCandidatesOf(base: string,): readonly string[] {
  /**
   The candidates an emitted JavaScript extension stands for in TypeScript source.
   */
  const emitted = base.endsWith('.js',)
    ? [
      `${base.slice(
        0,
        -'.js'.length
      )}.ts`,
      `${base.slice(
        0,
        -'.js'.length
      )}.tsx`,
      `${base.slice(
        0,
        -'.js'.length
      )}.mts`,
      `${base.slice(
        0,
        -'.js'.length
      )}.cts`,
    ]
    : base.endsWith('.mjs',)
      ? [`${base.slice(
        0,
        -'.mjs'.length
      )}.mts`,]
      : base.endsWith('.cjs',)
        ? [`${base.slice(
          0,
          -'.cjs'.length
        )}.cts`,]
        : [];
  return [
    base,
    ...emitted,
    `${base}.ts`,
    `${base}.tsx`,
    `${base}.mts`,
    `${base}.cts`,
    `${base}/index.ts`,
    `${base}/index.tsx`,
  ];
}

/**
 The first candidate of one module path that the tree holds.

 @param base - the repository-relative module path

 @param paths - every path the commit's tree holds

 @returns the file found, or nothing

 @example
 ```ts
 fileAtPath({ base: 'package/a/core/src/index', paths });
 ```
 */
export function fileAtPath({
  base,
  paths,
}: {
  readonly base: string;
  readonly paths: ReadonlySet<string>;
},): Absence<string> {
  for (const candidate of moduleCandidatesOf(base,)) {
    if (paths.has(candidate,)) return present(candidate,);
  }
  return NOTHING_FOUND;
}

/**
 The source candidates one built output path maps to, under its package's `src` folder.

 @param builtPath - the repository-relative built output path

 @returns the package folder and each source candidate path, empty for a path no package builds

 @example
 ```ts
 builtSourceCandidatesOf('package/logger/core/dist/final/node/index.mjs');
 // { folder: 'package/logger/core', candidates: ['package/logger/core/src/index.ts', ...] }
 ```
 */
function builtSourceCandidatesOf(builtPath: string,): {
  readonly folder: string;
  readonly candidates: readonly string[];
} {
  /**
   The built path's package folder, when it sits in one.
   */
  const folder = workspaceFolderOf(`${builtPath}/x`,);
  if (!folder.present) return {
    folder: '',
    candidates: [],
  };
  /**
   The path below the folder.
   */
  const relative = builtPath.slice(folder.value
    .length
    + 1,);
  /**
   The separator after `dist` or `bundle`.
   */
  const builtAt = relative.startsWith('dist/',) ? 'dist/'.length : (relative.startsWith('bundle/',) ? 'bundle/'.length : 0);
  if (builtAt === 0) return {
    folder: '',
    candidates: [],
  };
  /**
   The built path below its `dist` or `bundle` folder.
   */
  const outputPath = relative.slice(builtAt,);
  /**
   The output path without a flavor folder and without its code extension.
   */
  const withoutExtension = outputPath.replace(
    BUILT_CODE_PATTERN,
    '',
  )
    .replace(
      PUBLISHED_SUFFIX,
      '',
    );
  /**
   The stem below a flavor folder, when the build wrote one.
   */
  const stem = withoutExtension.replace(
    BUILT_FLAVOR_PATTERN,
    '',
  );
  /**
   The stem's last segment, which an app build writes into a flavor folder of its own.
   */
  const stemName = stem.split('/',)
    .at(-1,)
    ?? '';
  /**
   The source stems to try, most exact first.
   */
  const stems = [...new Set([
    stem,
    stemName,
    'index',
  ],),].filter(function isStem(value: string,): boolean {
    return value !== '';
  },);
  /**
   Every source file candidate for this built path.
   */
  const candidates: string[] = [];
  for (const sourceStem of stems) {
    for (const extension of [
      '.ts',
      '.tsx',
      '.mts',
      '.cts',
      '.js',
    ]) {
      candidates.push(`${folder.value}/${SOURCE_FOLDER}/${sourceStem}${extension}`,);
    }
  }
  return {
    folder: folder.value,
    candidates,
  };
}

/**
 The source file one built output path maps to, when the tree holds it.

 @param builtPath - the repository-relative built output path

 @param paths - every path the commit's tree holds

 @returns the package folder and the source file, or the folder alone when no source maps

 @example
 ```ts
 builtSourceOf('package/logger/core/dist/final/node/index.mjs', paths);
 ```
 */
export function builtSourceOf({
  builtPath,
  paths,
}: {
  readonly builtPath: string;
  readonly paths: ReadonlySet<string>;
},): {
  readonly folder: string;
  readonly file?: string;
} {
  /**
   The package folder and source candidates of this built path.
   */
  const { folder, candidates, } = builtSourceCandidatesOf(builtPath,);
  for (const candidate of candidates) {
    if (paths.has(candidate,)) return {
      folder,
      file: candidate,
    };
  }
  return { folder, };
}

//endregion Resolving one path

//region Reading export, import and condition targets

/**
 The string targets one `exports` or `imports` entry names, across its condition objects and arrays.

 @param value - one entry's value

 @returns each target string in manifest order

 @example
 ```ts
 targetStringsOf({ default: './src/index.ts' }); // ['./src/index.ts']
 ```
 */
function targetStringsOf(value: unknown,): readonly string[] {
  if ((typeof value) === 'string') return [value,];
  if (Array.isArray(value,)) {
    return value.flatMap(function targetsOfArrayItem(item: unknown,): readonly string[] {
      return targetStringsOf(item,);
    },);
  }
  if (!isRecord(value,)) return [];
  return Object.values(value,)
    .flatMap(function targetsOfCondition(condition: unknown,): readonly string[] {
      return targetStringsOf(condition,);
    },);
}

/**
 The target strings an export map publishes for one subpath, exact key first and wildcard key next.

 @param exportsField - the manifest's `exports` field

 @param subpath - `.` for the package root or `./...`

 @returns each target string the subpath names

 @example
 ```ts
 exportTargetsForSubpath({ exportsField: { '.': './index.ts' }, subpath: '.' }); // ['./index.ts']
 ```
 */
function exportTargetsForSubpath({
  exportsField,
  subpath,
}: {
  readonly exportsField: unknown;
  readonly subpath: string;
},): readonly string[] {
  if ((typeof exportsField) === 'string') return subpath === '.' ? [exportsField,] : [];
  if (Array.isArray(exportsField,)) return subpath === '.' ? targetStringsOf(exportsField,) : [];
  if (!isRecord(exportsField,)) return [];
  /**
   The map's keys.
   */
  const keys = Object.keys(exportsField,);
  /**
   Whether the map names subpaths rather than conditions of the root.
   */
  const isSubpathMap = keys.some(function isSubpath(key: string,): boolean {
    return key.startsWith('.',);
  },);
  if (!isSubpathMap) return subpath === '.' ? targetStringsOf(exportsField,) : [];
  if (subpath in exportsField) return targetStringsOf(exportsField[subpath],);
  for (const key of keys) {
    /**
     Where the wildcard stands in the key.
     */
    const starAt = key.indexOf('*',);
    if (starAt === (-1)) continue;
    /**
     The key's prefix and suffix around its wildcard.
     */
    const prefix = key.slice(
      0,
      starAt,
    );
    /**
     The key's suffix after its wildcard.
     */
    const suffix = key.slice(starAt + 1,);
    if (!subpath.startsWith(prefix,) || (!subpath.endsWith(suffix,))) continue;
    /**
     The text the wildcard captures.
     */
    const captured = subpath.slice(
      prefix.length,
      subpath.length - suffix.length,
    );
    return targetStringsOf(exportsField[key],)
      .map(function substituteWildcard(target: string,): string {
        return target.replace(
          '*',
          captured,
        );
      },);
  }
  return [];
}

/**
 The target strings a manifest publishes for a specifier, including the legacy entry fields when it has no `exports`.

 @param workspacePackage - the package the specifier names

 @param subpath - `.` for the package root or `./...`

 @returns each target string to try

 @example
 ```ts
 packageTargetsOf({ workspacePackage, subpath: './ts' });
 ```
 */
function packageTargetsOf({
  workspacePackage,
  subpath,
}: {
  readonly workspacePackage: WorkspacePackage;
  readonly subpath: string;
},): readonly string[] {
  if (workspacePackage.manifest.exports !== undefined) {
    return exportTargetsForSubpath({
      exportsField: workspacePackage.manifest.exports,
      subpath,
    },);
  }
  if (subpath !== '.') return [];
  for (const field of [
    'types',
    'main',
    'module',
  ]) {
    /**
     The manifest's field value.
     */
    const value = workspacePackage.manifest[field];
    if ((typeof value) === 'string') return [value,];
  }
  return [];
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
}: {
  readonly folder: string;
  readonly target: string;
  readonly paths: ReadonlySet<string>;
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
  const built = builtSourceOf({
    builtPath: joined,
    paths,
  },);
  if (built.folder !== '') {
    if (built.file !== undefined) return {
      kind: 'file',
      file: built.file,
    };
    return {
      kind: 'unmapped-built',
      folder: built.folder,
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
  const workspacePackage = packages.byName.get(name,);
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

//endregion Reading export, import and condition targets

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
    if (fromFolder.present && fromFolder.value === built.folder) {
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
      base: `${named.value.workspacePackage.folder}/${SOURCE_FOLDER}/index`,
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
