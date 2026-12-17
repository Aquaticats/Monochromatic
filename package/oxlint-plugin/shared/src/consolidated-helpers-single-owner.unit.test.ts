/**
 Guards that the shared oxlint helper consolidations keep one owner each.

 A copy of a helper added back into a plugin package compiles and passes its
 package tests while silently drifting from the chosen owner. This test reads
 every oxlint plugin product module and fails when a helper is declared anywhere
 other than its recorded owner module.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Scan configuration

/**
 Root folder holding every oxlint plugin package.
 */
const PLUGIN_ROOT = join(import.meta.dirname, '..', '..',);

/**
 Helper names owned by one module each, with their repo-relative owner paths.
 */
const OWNER_BY_HELPER = {
  isTsdocBlock: 'shared/src/is-tsdoc-block.ts',
  isUnshadowedGlobalIdentifier: 'no-restricted-syntax/src/rule/no-sync.syntax.ts',
  staticMemberName: 'shared/src/static-member-name.ts',
  unwrapExpression: 'shared/src/unwrap-expression.ts',
} as const;

/**
 Prefixes that begin a helper declaration in TypeScript source.
 */
const DECLARATION_PREFIXES = [
  'function ',
  'const ',
  'let ',
  'var ',
] as const;

/**
 Characters that continue an identifier after a helper name.
 */
const IDENTIFIER_CONTINUATION_CHARACTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_$';

/**
 Infix identifying test modules, which are not product declarations.
 */
const TEST_FILE_INFIX = '.test.';

//endregion Scan configuration

//region Source scan

/**
 Lists product TypeScript modules under one package's `src` folder.

 @param packageName - oxlint plugin package folder name

 @returns absolute paths of non-test `.ts` files in that package's source tree

 @example
 ```ts
 await productModulePaths({ packageName: 'tsdoc' });
 ```
 */
async function productModulePaths({ packageName, }: {
  readonly packageName: string;
},): Promise<string[]> {
  /**
   Recursive directory entries below the package's `src` folder.
   */
  const entries = await readdir(
    join(
      PLUGIN_ROOT,
      packageName,
      'src',
    ),
    {
      recursive: true,
      withFileTypes: true,
    },
  );
  return entries
    .filter(function isProductModule(entry,): boolean {
      if (!entry.isFile())
        return false;
      if (!entry.name.endsWith('.ts',))
        return false;
      return !entry.name.includes(TEST_FILE_INFIX,);
    },)
    .map(function toModulePath(entry,): string {
      return join(
        entry.parentPath,
        entry.name,
      );
    },);
}

/**
 Reports whether one source text declares a helper under the supplied name.

 @param text - full source text of a product module

 @param name - helper identifier to look for

 @returns whether a function, const, let, or var declaration binds `name`

 @example
 ```ts
 declaresHelper({ text, name: 'unwrapExpression' });
 ```
 */
function declaresHelper({
  name,
  text,
}: {
  readonly name: string;
  readonly text: string;
},): boolean {
  return DECLARATION_PREFIXES
    .some(function prefixDeclares(prefix,): boolean {
      /**
       Declaration prefix plus the helper name searched in the module text.
       */
      const marker = `${prefix}${name}`;
      for (
        /**
         Start offset of the current candidate declaration.
         */
        let index = text.indexOf(marker,);
        index !== (-1);
        index = text.indexOf(marker, index + marker.length,)
      ) {
        /**
         Character immediately after the helper name, empty at end of file.
         */
        const nextCharacter = text.charAt(index + marker.length,);
        if (!IDENTIFIER_CONTINUATION_CHARACTERS.includes(nextCharacter,))
          return true;
      }
      return false;
    },);
}

/**
 Collects every product module that declares each owned helper.

 @returns helper names mapped to their sorted owner paths relative to the plugin root

 @example
 ```ts
 await findHelperOwners();
 ```
 */
async function findHelperOwners(): Promise<
  Record<string, readonly string[]>
  > {
  /**
   Package folder entries in the oxlint plugin folder.
   */
  const packageEntries = await readdir(PLUGIN_ROOT, { withFileTypes: true, },);
  /**
   Product module paths for every oxlint plugin package.
   */
  const modulePaths = (
    await Promise.all(
      packageEntries
        .filter(function isPluginPackage(entry,): boolean {
          return entry.isDirectory();
        },)
        .map(async function scanPackage(entry,): Promise<string[]> {
          return productModulePaths({ packageName: entry.name, },);
        },),
    )
  ).flat();
  /**
   Helper names that at least one product module declares.
   */
  const owners: Record<string, string[]> = {};
  await Promise.all(
    modulePaths.map(async function collectOwners(path,): Promise<void> {
      /**
       Full source text of the product module.
       */
      const text = await readFile(path, 'utf8',);
      /**
       Module path relative to the oxlint plugin root.
       */
      const relativePath = relative(PLUGIN_ROOT, path,);
      for (const name of Object.keys(OWNER_BY_HELPER,)) {
        if (!declaresHelper({ name, text, },))
          continue;
        /**
         Declaring modules recorded for this helper name.
         */
        const recorded = owners[name] ?? [];
        recorded.push(relativePath,);
        owners[name] = recorded;
      }
    },),
  );
  /**
   Recorded owners with each helper's module list sorted for stable comparison.
   */
  const sortedOwners: Record<string, readonly string[]> = {};
  for (const [name, paths,] of Object.entries(owners,)) {
    sortedOwners[name] = paths.toSorted();
  }
  return sortedOwners;
}

//endregion Source scan

await describe({
  name: '',
  children: [
    describe({
      name: 'consolidated helper ownership',
      children: [
        it({
          name: 'declares each helper only in its recorded owner module',
          fn: async () => {
            expect(await findHelperOwners(),).toEqual({
              isTsdocBlock: [OWNER_BY_HELPER.isTsdocBlock,],
              isUnshadowedGlobalIdentifier: [
                OWNER_BY_HELPER.isUnshadowedGlobalIdentifier,
              ],
              staticMemberName: [OWNER_BY_HELPER.staticMemberName,],
              unwrapExpression: [OWNER_BY_HELPER.unwrapExpression,],
            },);
          },
        },),
      ],
    },),
  ],
},);
