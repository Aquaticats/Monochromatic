/**
 The packages that were already red under `lint:oxlint`, with the number of findings each had when they were recorded.

 The push check no longer leaves these packages out: every package that is red fails it and is recorded red.
 The daily update's linter-move report still reads this list to report a package that fails after the linter moved as
 already red rather than as a new break.

 Measured once for each package of the live trees on 2026-12-15,
 one at a time under four CPUs,
 in the table kept beside the round's report.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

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

 @returns the entry, or nothing when the package is not listed

 @example
 ```ts
 const entry = knownRedOxlintPackageOf('package/array-at/core');
 ```
 */
export function knownRedOxlintPackageOf(folder: string,): Absence<KnownRedOxlintPackage> {
  for (const entry of KNOWN_RED_OXLINT_PACKAGES) {
    if (entry.package === folder) return present(entry,);
  }
  return NOTHING_FOUND;
}
