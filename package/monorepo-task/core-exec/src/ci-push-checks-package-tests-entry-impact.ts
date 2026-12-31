/**
 What a change of one entry of an input the package tests check reads by its content reaches.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

//region Shapes

/**
 What a change of one entry reaches: either every package, with why, or the package folders whose entries changed.
 */
export type EntryImpact =
  | {
    /**
     Whether every package can have changed.
     */
    readonly all: true;
    /**
     Why, in words a reader of the run's log acts on.
     */
    readonly reason: string;
  }
    | {
    /**
     Whether every package can have changed.
     */
      readonly all: false;
    /**
     The package folders whose entries changed, ordered.
     */
      readonly folders: readonly string[];
    };

/**
 The root importer pnpm names by `.`, whose dependencies every package can reach by looking up the folders above it.
 */
export const ROOT_IMPORTER = '.';

//endregion Shapes
