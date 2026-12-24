/**
 Which packages the package tests check builds before one package's tests, and in what order.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

//region What a package needs built

/**
 What one package's tests and builds need of other packages.
 */
export type PackageNeeds = {
  /**
   Whether the package's own build output or generated source is imported.
   */
  readonly ownOutput: boolean;
  /**
   Whether a relative import names a module a build step writes first.
   */
  readonly generatedSource: boolean;
  /**
   The workspace packages whose built output is imported.
   */
  readonly dependencyFolders: readonly string[];
};

/**
 Reads what one package's imports need built.
 */
export type PackageNeedsReader = (request: {
  readonly folder: string;
  readonly cwd: string;
}) => Promise<PackageNeeds>;

//endregion What a package needs built

//region Planning the builds

/**
 The folders to build before one package's tests, each dependency before the package that imports it and the package
 itself last when its own output is imported.

 @param folder - the package whose tests run

 @param cwd - the checkout root

 @param needsOf - reads what a package's imports need

 @returns the folders to build, in order, each once

 @example
 ```ts
 await buildLayoutOf({ folder: 'package/a/core', cwd, needsOf });
 ```
 */
export async function buildLayoutOf({
  folder,
  cwd,
  needsOf,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly needsOf: PackageNeedsReader;
},): Promise<readonly string[]> {
  /**
   The build order found so far.
   */
  const layout: string[] = [];
  /**
   The folders whose needs were read, which keeps two packages that import each other from walking for ever.
   */
  const read = new Set<string>();
  /**
   The folders still to place: one whose needs are unread is read, and one already read is placed after what it needs.
   */
  const stack: {
    readonly folder: string;
    readonly needs?: PackageNeeds;
  }[] = [{ folder, },];
  /* oxlint-disable eslint/no-await-in-loop -- the walk reads one package's imports at a time, because what it reads next is what that read named. */
  while (stack.length > 0) {
    /**
     The entry at the top of the stack.
     */
    const current = stack.pop();
    if (current === undefined) break;
    if (current.needs !== undefined) {
      // A dependency is built because something imports its built output; the package under test only when its own
      // output or generated source is imported.
      if ((current.folder !== folder)
        || current.needs
          .ownOutput
        || current.needs
          .generatedSource) layout.push(current.folder,);
      continue;
    }
    if (read.has(current.folder,)) continue;
    read.add(current.folder,);
    /**
     What this folder's imports need.
     */
    const needs = await needsOf({
      folder: current.folder,
      cwd,
    },);
    stack.push({
      folder: current.folder,
      needs,
    },);
    for (const dependency of needs.dependencyFolders
      .toReversed()) {
      stack.push({ folder: dependency, },);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return layout;
}

//endregion Planning the builds
