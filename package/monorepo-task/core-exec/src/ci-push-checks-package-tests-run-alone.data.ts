/**
 The packages of the package tests check whose tests need the machine alone, each with why.

 A package named here waits until every package beside it has ended and starts no other package while it runs. Its
 measured time is still reported only when the pool ran one package at a time, so a time measured beside others never
 enters the list the shards are sized from.

 @module
 */

//region Shapes

/**
 One package whose tests need the machine alone.
 */
export type PackageTestRunAlone = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   Why its tests need no other package running beside them.
   */
  readonly reason: string;
};

//endregion Shapes

//region The list

/**
 The packages that need the machine alone.
 */
export const PACKAGE_TEST_RUNS_ALONE: readonly PackageTestRunAlone[] = [];

//endregion The list
