/**
 Reads every root and active package `mise.toml` of one repository.

 @module
 */

import {
  readFile,
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { parseTomlDeclarations, } from './task-inventory-toml-scan.ts';

export { parseTomlDeclarations, } from './task-inventory-toml-scan.ts';

/**
 One repository `mise.toml` file's task names and string variables.
 */
export type TomlSourceInventory = {
  readonly path: string;
  readonly tasks: readonly string[];
  readonly vars: Readonly<Record<string, string>>;
};

/**
 Root config path.
 */
const ROOT_CONFIG = 'mise.toml';

/**
 Package root folder.
 */
const PACKAGE_ROOT = 'package';

/**
 Lists the root and active package `mise.toml` files of one repository.

 @param root - repository root

 @returns repository-relative paths in stable order

 @example
 ```ts
 await miseTomlPaths({ root: '/repo' });
 ```
 */
export async function miseTomlPaths({ root, }: { readonly root: string; },): Promise<readonly string[]> {
  /**
   The paths value.
   */
  const paths = [ROOT_CONFIG,];
  /**
   The categories value.
   */
  const categories = await readdir(
    join(
      root,
      PACKAGE_ROOT,
    ),
    { withFileTypes: true, },
  );
  /**
   The category directories value.
   */
  const categoryDirectories = categories.filter(function directory(entry) {
    return entry.isDirectory();
  },);
  /**
   The groups value.
   */
  const groups = await Promise.all(categoryDirectories.map(async function categoryPaths(category) {
    /**
     The category root value.
     */
    const categoryRoot = join(
      root,
      PACKAGE_ROOT,
      category.name,
    );
    /**
     The packages value.
     */
    const packages = await readdir(
      categoryRoot,
      { withFileTypes: true, },
    );
    /**
     The package entries value.
     */
    const packageEntries = packages.filter(function directory(entry) {
      return entry.isDirectory();
    },);
    /**
     The found value.
     */
    const found = await Promise.all(packageEntries.map(async function packagePath(entry) {
      /**
       The relative path value.
       */
      const relativePath = `${PACKAGE_ROOT}/${category.name}/${entry.name}/${ROOT_CONFIG}`;
      /**
       The metadata value.
       */
      const metadata = await stat(
        join(
          root,
          relativePath,
        ),
        { throwIfNoEntry: false, },
      );
      return metadata === undefined ? '' : relativePath;
    },),);
    return found.filter(function present(path) {
      return path !== '';
    },);
  },),);
  for (const group of groups) {
    for (const path of group)
      paths.push(path,);
  }
  return paths.toSorted();
}

/**
 Reads every root and active package `mise.toml` of one repository.

 @param root - repository root

 @returns one inventory per file, in path order

 @example
 ```ts
 await readTaskSources({ root: '/repo' });
 ```
 */
export async function readTaskSources({
  root,
}: {
  readonly root: string;
}): Promise<readonly TomlSourceInventory[]> {
  /**
   The paths value.
   */
  const paths = await miseTomlPaths({ root, },);
  return await Promise.all(paths.map(async function readOne(relativePath) {
    /**
     The text value.
     */
    const text = await readFile(
      join(
        root,
        relativePath,
      ),
      'utf8',
    );
    /**
     The parsed value.
     */
    const parsed = parseTomlDeclarations({ text, },);
    return {
      path: relativePath,
      tasks: parsed.tasks,
      vars: parsed.vars,
    };
  },),);
}
