/**
 Path lookup and workspace package manifests for the package tests check's import graph: which files are source, which
 package folder a file sits in, and which source file a built output path maps back to.

 Imports only `node:` builtins and sibling modules that do, because the plan runs with the runner's own Node.

 @module
 */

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
export const SOURCE_FOLDER = 'src';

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
  return ((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,));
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
    if (!isRecord(parsed,) || ((typeof parsed.name) !== 'string')) {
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
 builtSourceOf({ builtPath: 'package/logger/core/dist/final/node/index.mjs', paths });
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
