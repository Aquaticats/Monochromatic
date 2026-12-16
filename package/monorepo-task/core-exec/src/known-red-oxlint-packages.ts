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
export const KNOWN_RED_OXLINT_PACKAGES: readonly KnownRedOxlintPackage[] = [
  {
    package: 'package/agent-harness-shared/current-time-context',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/agent-harness-shared/neuralwatt-listing',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/caught-value/core',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/bash-output-filter',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/claude-spawn',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/correction-reminder',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/cost-dismissal',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/guardrail',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/prompt-time',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/session-start-housekeeping',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/stop-reminder',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/claude-code-plugin/terminal-title',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/config/rolldown',
    warnings: 27,
    errors: 9,
  },
  {
    package: 'package/dependency-catalog/cli-cube',
    warnings: 13,
    errors: 27,
  },
  {
    package: 'package/dependency-catalog/core-rust',
    warnings: 2,
    errors: 0,
  },
  {
    package: 'package/dsh-plugin/advisor',
    warnings: 1,
    errors: 6,
  },
  {
    package: 'package/dsh-plugin/neuralwatt',
    warnings: 0,
    errors: 9,
  },
  {
    package: 'package/env-local-json/core',
    warnings: 1,
    errors: 0,
  },
  {
    package: 'package/fy/cli',
    warnings: 0,
    errors: 2,
  },
  {
    package: 'package/git-clone-size/cli',
    warnings: 9,
    errors: 21,
  },
  {
    package: 'package/hyperscript/core',
    warnings: 0,
    errors: 23,
  },
  {
    package: 'package/i18n-compose/core',
    warnings: 0,
    errors: 23,
  },
  {
    package: 'package/llm/llm-type',
    warnings: 0,
    errors: 4,
  },
  {
    package: 'package/monorepo-task/core-exec',
    warnings: 552,
    errors: 69,
  },
  {
    package: 'package/music-player/desktop-e2e',
    warnings: 2,
    errors: 0,
  },
  {
    package: 'package/mutation-test/cli-cargo-mutants',
    warnings: 1,
    errors: 2,
  },
  {
    package: 'package/numeric-format/core',
    warnings: 0,
    errors: 3,
  },
  {
    package: 'package/oxlint-plugin/no-restricted-syntax',
    warnings: 3,
    errors: 2,
  },
  {
    package: 'package/oxlint-plugin/prefer-readonly-parameter-type',
    warnings: 0,
    errors: 4,
  },
  {
    package: 'package/oxlint-plugin/tsdoc',
    warnings: 0,
    errors: 1,
  },
  {
    package: 'package/pi-plugin/agent-settled-notification',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/repository-move/cli',
    warnings: 3,
    errors: 1,
  },
  {
    package: 'package/rgffplay/cli',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/rolldown-plugin/import-attributes',
    warnings: 0,
    errors: 2,
  },
  {
    package: 'package/test-harness/core',
    warnings: 18,
    errors: 10,
  },
  {
    package: 'package/typeface/aquaticat',
    warnings: 0,
    errors: 0,
  },
  {
    package: 'package/upstream-fork/deepmerge-ts.fuzz',
    warnings: 0,
    errors: 24,
  },
  {
    package: 'package/upstream-fork/make-asynchronous',
    warnings: 0,
    errors: 4,
  },
  {
    package: 'package/upstream-fork/p-map',
    warnings: 1,
    errors: 4,
  },
  {
    package: 'package/upstream-fork/p-memoize',
    warnings: 0,
    errors: 5,
  },
  {
    package: 'package/watch-restart/cli',
    warnings: 4,
    errors: 35,
  },
  {
    package: 'package/wc/app',
    warnings: 1,
    errors: 11,
  },
];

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
