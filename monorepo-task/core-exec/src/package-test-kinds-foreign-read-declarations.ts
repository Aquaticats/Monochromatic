/**
 What one package declares about the files outside it that its tests read, and the sentence that names a missing
 declaration.

 @module
 */

import type { RootDeclarations, } from './ci-push-checks-package-tests-declared-inputs.ts';

//region What one package declares

/**
 The target name prefix that declares one package's inputs outside it, with the package path's slashes as underscores.
 */
const EXTERNAL_INPUTS_TARGET_PREFIX = 'external_inputs_';

/**
 Whether one path is outside one package folder.

 @param folder - the package folder

 @param path - a repository-relative path

 @returns whether the path stands outside the folder

 @example
 ```ts
 isOutside({ folder: 'package/a/b', path: 'package/a/c/x.ts' }); // true
 ```
 */
export function isOutside({
  folder,
  path,
}: {
  readonly folder: string;
  readonly path: string;
},): boolean {
  return (path !== folder) && (!path.startsWith(`${folder}/`,));
}

/**
 Every pattern that declares a package's reads outside it: its own external inputs, its workspace sources, and the root
 files and tools every test is given.

 @param folder - the package folder

 @param declared - what the root `BUILD` declares

 @returns the patterns, once

 @example
 ```ts
 declaredPatternsOf({ folder: 'package/a/b', declared });
 ```
 */
export function declaredPatternsOf({
  folder,
  declared,
}: {
  readonly folder: string;
  readonly declared: RootDeclarations;
},): readonly string[] {
  /**
   The package's part of its target names, its path with slashes as underscores.
   */
  const key = folder.replaceAll(
    '/',
    '_',
  );
  return [
    ...new Set([
      ...(declared.external
        .get(key,)
        ?? []),
      ...(declared.workspaceSources
        .get(key,)
        ?? []),
      ...declared.rootInputs,
      ...declared.toolInputs,
    ],),
  ];
}

/**
 The exact line that declares one read: the path to add, and the target that holds it.

 @param folder - the package folder

 @param path - the file a test reads outside the package

 @returns the line to add to the root `BUILD`

 @example
 ```ts
 declarationLineOf({ folder: 'package/a/b', path: 'package/c/d/x.ts' });
 ```
 */
export function declarationLineOf({
  folder,
  path,
}: {
  readonly folder: string;
  readonly path: string;
},): string {
  /**
   The package's part of its target name.
   */
  const key = folder.replaceAll(
    '/',
    '_',
  );
  return `add "${path}", to the sources of files(name="${EXTERNAL_INPUTS_TARGET_PREFIX}${key}", ...) in the root BUILD, creating that target when the package has none`;
}

//endregion What one package declares
