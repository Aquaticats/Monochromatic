/**
 What is the Oxlint package check's own about its record: its id, its marker and the paths every package's lint reads.

 The state its record step carries is the per-package state of `ci-push-checks-per-package-record-state.ts`, which this
 module names for the Oxlint check.

 @module
 */

import { SHARED_INPUT_PATTERNS, } from './ci-push-checks-catalogue.ts';
import { isAmongSharedPaths, } from './ci-push-checks-per-package-selection.ts';

export {
  decodePackageRecordState as decodeOxlintRecordState,
  encodePackageRecordState as encodeOxlintRecordState,
  isPackageFolder,
  PACKAGE_FILE_PATH_MIN_PARTS,
  PACKAGE_FOLDER_PART_COUNT,
  PACKAGE_RECORD_STATE_PREFIX as OXLINT_RECORD_STATE_PREFIX,
  type PackageRecordStateRead as OxlintRecordStateRead,
} from './ci-push-checks-per-package-record-state.ts';

//region The check this state belongs to

/**
 The id of the Oxlint package check in the catalogue.
 */
export const OXLINT_PACKAGES_CHECK_ID = 'oxlint-packages';

/**
 The marker the Oxlint package check's record step carries.
 */
export const OXLINT_PACKAGES_MARKER = 'ci-push-checks-oxlint-packages-v5';

/**
 The value a decision's package list carries when every package is selected.
 */
export const OXLINT_ALL_PACKAGES = '*';

//endregion The check this state belongs to

//region The paths every package's lint reads

/**
 The top-level files and folders whose change changes what every package's lint reads: the plan's own shared inputs, which
 select every check, and what only the linter reads.

 The root Oxlint configuration and its shared configuration package decide the rules and plugins; the plugin packages
 hold the rule implementations the shared configuration resolves at configuration time; and the TypeScript configuration
 packages decide what type-aware lint sees.
 */
export const OXLINT_SHARED_READ_PATTERNS: readonly string[] = [
  ...SHARED_INPUT_PATTERNS,
  'package/config/oxlint/',
  'package/config/typescript/',
  'package/oxlint-plugin/',
];

/**
 Whether one changed path changes what every package's lint reads.

 @param path - repository-relative path from the check's range

 @returns whether every package must be linted

 @example
 ```ts
 isOxlintSharedReadPath('oxlint.config.ts'); // true
 ```
 */
export function isOxlintSharedReadPath(path: string,): boolean {
  return isAmongSharedPaths({
    path,
    patterns: OXLINT_SHARED_READ_PATTERNS,
  },);
}
