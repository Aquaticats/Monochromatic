/**
 How long each package's build and unit tests take on a GitHub-hosted runner, which sizes and fills the shards of the
 package tests check.

 @module
 */

/**
 The time of a package no run has measured.
 */
export const DEFAULT_TESTED_PACKAGE_MILLISECONDS = 15_000;

/**
 Each measured package's build and test time in milliseconds, by folder.
 */
export const TESTED_PACKAGE_MILLISECONDS: ReadonlyMap<string, number> = new Map<string, number>();
