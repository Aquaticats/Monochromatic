/**
 Resolving one import specifier of a package's linted source to what its build must provide.

 It reads relative imports against the package's folder and the checkout, and bare workspace imports against the workspace
 packages' published export targets, so the Oxlint package check builds only the output the lint actually reads.

 @module
 */

import { stat, } from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  exportTargetsOf,
  isBuiltTarget,
  type WorkspacePackage,
} from './ci-push-checks-oxlint-workspace-packages.ts';

//region Resolving one import specifier

/**
 The need accumulated while scanning one package's imports.
 */
export type OxlintBuildNeed = {
  /**
   Whether this package's own build output or generated source is imported.
   */
  ownOutput: boolean;
  /**
   Whether a relative import names a module the checkout does not hold, which a build step writes first.
   */
  generatedSource: boolean;
  /**
   Repository-relative folders of workspace packages whose built export target is imported.
   */
  readonly dependencyFolders: Set<string>;
};

/**
 Whether a path exists as a file.

 @param path - the absolute path to test

 @returns true when the path is a regular file
 */
async function isFile({ path, }: { readonly path: string; },): Promise<boolean> {
  try {
    /**
     The path's metadata when it exists.
     */
    const stats = await stat(path,);
    return stats.isFile();
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    return false;
  }
}

/**
 Whether a module path resolves to a file, trying the usual TypeScript extension and folder index candidates.

 @param path - absolute path without a query or hash

 @returns whether any candidate exists
 */
async function moduleExists({ path, }: { readonly path: string; },): Promise<boolean> {
  /**
   The TypeScript source candidates for an emitted JavaScript extension, which TypeScript ESM imports spell with `.js`.
   */
  const emittedExtensionSource = path.endsWith('.js',)
    ? [
      '.ts',
      '.tsx',
      '.mts',
      '.cts',
    ].map(function sourceForJs(extension,) {
      return `${path.slice(
        0,
        -'.js'.length
      )}${extension}`;
    },)
    : path.endsWith('.mjs',)
      ? [`${path.slice(
        0,
        -'.mjs'.length
      )}.mts`,]
      : path.endsWith('.cjs',)
        ? [`${path.slice(
          0,
          -'.cjs'.length
        )}.cts`,]
        : [];
  /**
   The candidates a TypeScript import resolves to.
   */
  const candidates = [
    path,
    ...emittedExtensionSource,
    `${path}.ts`,
    `${path}.tsx`,
    `${path}.mts`,
    `${path}.cts`,
    join(
      path,
      'index.ts',
    ),
  ];
  /**
   Whether each candidate is a regular file, in order.
   */
  const found = await Promise.all(candidates.map(function candidateIsFile(candidate,) {
    return isFile({ path: candidate, },);
  },),);
  return found.includes(true,);
}

/**
 Resolves one relative import specifier against its file and updates the need.

 @param specifier - the relative import specifier

 @param file - the absolute importing file path

 @param folderAbs - the package's absolute folder

 @param cwd - the checkout root

 @param packages - the workspace packages whose manifests resolve bare imports

 @param need - the need accumulated while scanning imports

 @example
 ```ts
 await noteRelativeImport({ specifier: './a.ts', file, folderAbs, cwd, packages, need, });
 ```
 */
export async function noteRelativeImport({
  specifier,
  file,
  folderAbs,
  cwd,
  packages,
  need,
}: {
  readonly specifier: string;
  readonly file: string;
  readonly folderAbs: string;
  readonly cwd: string;
  readonly packages: readonly WorkspacePackage[];
  readonly need: OxlintBuildNeed;
},): Promise<void> {
  /**
   The absolute target path the specifier names.
   */
  const target = resolve(
    dirname(file,),
    specifier,
  );
  /**
   The path from the package folder to the target.
   */
  const fromPackage = relative(
    folderAbs,
    target,
  );
  if ((fromPackage !== '..')
    && (!fromPackage.startsWith(`..${sep}`,)))
    {
    if ((fromPackage === 'dist') || fromPackage.startsWith(`dist${sep}`,)) {
      need.ownOutput = true;
      return;
    }
    if (await moduleExists({ path: target, },)) return;
    // A relative import that names no file the checkout holds is a generated source a build writes first.
    need.generatedSource = true;
    return;
  }
  /**
   The repository-relative target path with forward slashes.
   */
  const repositoryRelative = relative(
    cwd,
    target,
  )
    .split(sep,)
    .join('/',);
  for (const workspacePackage of packages) {
    if (!repositoryRelative.startsWith(`${workspacePackage.folder}/`,)) continue;
    /**
     The target path from that dependency's folder.
     */
    const fromDependency = repositoryRelative.slice(workspacePackage.folder
      .length
      + 1,);
    if ((fromDependency === 'dist') || fromDependency.startsWith('dist/',)) {
      need.dependencyFolders
        .add(workspacePackage.folder,);
    }
    break;
  }
}

/**
 Resolves one bare workspace import specifier and updates the need when its published target is built output.

 @param specifier - the bare import specifier

 @param folder - the importing package's repository-relative folder

 @param packages - the workspace packages whose manifests resolve bare imports

 @param need - the need accumulated while scanning imports

 @example
 ```ts
 noteBareImport({ specifier: '@monochromatic-dev/a', folder, packages, need, });
 ```
 */
export function noteBareImport({
  specifier,
  folder,
  packages,
  need,
}: {
  readonly specifier: string;
  readonly folder: string;
  readonly packages: readonly WorkspacePackage[];
  readonly need: OxlintBuildNeed;
},): void {
  /**
   The package part of a bare specifier: `@scope/name` or `name`.
   */
  const parts = specifier.split('/',);
  /**
   How many leading path parts form the package name.
   */
  const namePartCount = specifier.startsWith('@',) ? 2 : 1;
  if (parts.length < namePartCount) return;
  /**
   The workspace package name the specifier starts with.
   */
  const name = parts.slice(
    0,
    namePartCount,
  )
    .join('/',);
  /**
   The workspace package the name belongs to, when any.
   */
  const dependency = packages.find(function nameMatches(entry,) {
    return entry.name === name;
  },);
  if (dependency === undefined) return;
  /**
   The subpath the specifier names, as an export map key.
   */
  const rest = parts.slice(namePartCount,)
    .join('/',);
  /**
   The subpath key in the package's export map.
   */
  const subpath = rest === '' ? '.' : `./${rest}`;
  /**
   Targets the package publishes for the subpath.
   */
  const targets = exportTargetsOf({
    manifest: dependency.manifest,
    subpath,
  },);
  if (!targets.some(function isBuilt(target,) {
    return isBuiltTarget({ target, },);
  },)) return;
  if (dependency.folder === folder) {
    need.ownOutput = true;
    return;
  }
  need.dependencyFolders
    .add(dependency.folder,);
}

//endregion Resolving one import specifier

//endregion Resolving one import specifier
