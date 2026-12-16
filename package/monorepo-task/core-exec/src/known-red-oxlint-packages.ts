/**
 The packages that are already red under `lint:oxlint`, with the number of findings each had when the push check was
 recorded.

 A package that is red on `main` must not fail a push that did not make it red, so the push check leaves these packages
 out of its failure list and says on every run that it did. A listed package that becomes clean fails the check, with
 the words that remove it from this list, so the list is seen and shrinks.

 Measured once for each package of the live trees on 2026-12-15,
 one at a time under four CPUs,
 in the table kept beside the round's report.

 @module
 */

/**
 One package that is already red under `lint:oxlint`.
 */
export type KnownRedOxlintPackage = {
  /**
   Repository-relative package directory, for example `package/array-at/core`.
   */
  readonly package: string;
  /**
   Warnings the package's `lint:oxlint` run reported when it was recorded.
   */
  readonly warnings: number;
  /**
   Errors the package's `lint:oxlint` run reported when it was recorded.
   */
  readonly errors: number;
};

/**
 File and symbol a reader edits to take a clean package off the list.
 */
export const KNOWN_RED_OXLINT_PACKAGES_LOCATION
  = 'KNOWN_RED_OXLINT_PACKAGES in package/monorepo-task/core-exec/src/known-red-oxlint-packages.ts';

/**
 The packages already red under `lint:oxlint`, ordered by package directory.
 */
export const KNOWN_RED_OXLINT_PACKAGES: readonly KnownRedOxlintPackage[] = [];

/**
 One package's entry on the known-red list, when it has one.

 @param folder - repository-relative package directory

 @returns the entry, or `undefined` when the package is not listed

 @example
 ```ts
 const entry = knownRedOxlintPackageOf('package/array-at/core');
 ```
 */
export function knownRedOxlintPackageOf(folder: string,): KnownRedOxlintPackage | undefined {
  for (const entry of KNOWN_RED_OXLINT_PACKAGES) {
    if (entry.package === folder) return entry;
  }
  return undefined;
}
