/**
 Which tracked file an import specifier names, and the names of the workspace's packages.

 @module
 */

import { posix, } from 'node:path';

import type { NodeManifest, } from './package-test-kinds-manifests.ts';

/**
 Packages the workspace names, by their package name.
 */
export type PackageNames = ReadonlyMap<string, string>;

/**
 The start of every workspace package's name.
 */
const WORKSPACE_SCOPE = '@monochromatic-dev/';

/**
 Each workspace package's folder by its name.

 @param packages - the packages, each with its `package.json` when it has one

 @returns the folders by name

 @example
 ```ts
 packageNamesOf(packages);
 ```
 */
export function packageNamesOf(
  packages: ReadonlyMap<string, {
    readonly node?: NodeManifest;
  }>,
): PackageNames {
  return new Map([...packages,].flatMap(function nameOf(entry: readonly [
    string,
    { readonly node?: NodeManifest; },
  ],): (readonly [
    string,
    string,
  ])[] {
    /**
     The folder and its manifest.
     */
    const [folder, { node, },] = entry;
    return node === undefined ? [] : [[
      node.name,
      folder,
    ],];
  },),);
}

/**
 The tracked file an import specifier names, empty when it names none: a relative path, or a workspace package's subpath.

 @param specifier - the specifier as written

 @param importer - the file that imports it

 @param paths - every tracked path

 @param names - each workspace package's folder by its name

 @param packages - the packages

 @returns the path, or an empty text

 @example
 ```ts
 importedPathOf({ specifier: './a.ts', importer: 'package/a/b/src/c.ts', paths, names, packages });
 ```
 */
export function importedPathOf({
  specifier,
  importer,
  paths,
  names,
  packages,
}: {
  readonly specifier: string;
  readonly importer: string;
  readonly paths: ReadonlySet<string>;
  readonly names: PackageNames;
  readonly packages: ReadonlyMap<string, {
    readonly node?: NodeManifest;
  }>;
},): string {
  /**
   The paths the specifier may stand for.
   */
  const candidates: string[] = [];
  if (specifier.startsWith('.',)) {
    /**
     The path as written.
     */
    const written = posix.join(
      posix.dirname(importer,),
      specifier,
    );
    candidates.push(
      written,
      `${written}.ts`,
      posix.join(
        written,
        'index.ts',
      ),
      written.endsWith('.js',) ? `${written.slice(
        0,
        -'.js'.length,
      )}.ts` : written,
    );
  }
  else if (specifier.startsWith(WORKSPACE_SCOPE,)) {
    /**
     Where the subpath begins.
     */
    const slashAt = specifier.indexOf(
      '/',
      WORKSPACE_SCOPE.length,
    );
    /**
     The package's name and the subpath after it.
     */
    const name = slashAt === (-1) ? specifier : specifier.slice(
      0,
      slashAt,
    );
    /**
     The subpath, empty for the package itself.
     */
    const subpath = slashAt === (-1) ? '' : specifier.slice(slashAt + 1,);
    /**
     The package's folder.
     */
    const folder = names.get(name,) ?? '';
    if (folder === '') return '';
    if ((subpath === 'ts') || (subpath === '')) candidates.push(posix.join(
      folder,
      'src/index.ts',
    ),);
    else if (subpath.startsWith('ts/',)) candidates.push(posix.join(
      folder,
      'src',
      subpath.slice('ts/'.length,),
    ),);
    else candidates.push(...(packages.get(folder,)
      ?.node
      ?.exports[`./${subpath}`]
      ?? []).map(function inFolder(path,): string {
        return posix.join(
          folder,
          path,
        );
      },),);
  }
  return candidates.find(function isTracked(path,): boolean {
    return paths.has(path,);
  },) ?? '';
}
