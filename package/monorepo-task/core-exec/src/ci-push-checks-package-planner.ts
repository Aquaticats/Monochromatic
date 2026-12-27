/**
 The shape in which a check that decides package by package is planned.

 @module
 */

import type { PackageDecision, } from './ci-push-checks-per-package-decision.ts';

/**
 How one check that decides package by package is planned.
 */
export type PackagePlanner = {
  /**
   Makes the check's decision.
   */
  readonly decision: () => Promise<PackageDecision>;
  /**
   The matrix of shards one package list needs.
   */
  readonly matrixOf: (request: {
    readonly packages: string;
    readonly runnerName: string;
    readonly machines: string;
    readonly lintedFolders?: Iterable<string>;
  },) => string | Promise<string>;
  /**
   Makes the decision of a manual run that names packages, for a check whose list holds something else than the named
   folders.
   */
  readonly namedDecision?: (request: { readonly named: readonly string[]; },) => PackageDecision;
};
