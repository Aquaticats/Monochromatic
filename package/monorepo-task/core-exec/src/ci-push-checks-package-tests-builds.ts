/**
 Which packages the package tests check builds before one package's tests, and in what order.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  addressOf,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import type {
  OxlintProgramAnswer,
  OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
import { UNIT_TEST_TARGET, } from './ci-push-checks-package-tests-tasks-of-a-package.ts';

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

//region Building once a run

/**
 A builder that builds each folder once however many packages ask for it.

 @param runBuild - builds one package

 @param cwd - the checkout root

 @returns the builder, which answers a repeated request with the first one's result

 @example
 ```ts
 await buildingOnce({ runBuild: runBuildTask, cwd })({ folder: 'package/a/core' });
 ```
 */
export function buildingOnce({
  runBuild,
  cwd,
}: {
  readonly runBuild: OxlintTaskRunner;
  readonly cwd: string;
},): (request: {
  readonly folder: string;
  readonly useFullBuild?: boolean;
}) => Promise<OxlintProgramAnswer> {
  /**
   Build results of this run, by folder and kind of build.
   */
  const builds = new Map<string, Promise<OxlintProgramAnswer>>();
  return function buildOnce({
    folder,
    useFullBuild,
  }: {
    readonly folder: string;
    readonly useFullBuild?: boolean;
  },): Promise<OxlintProgramAnswer> {
    /**
     What names this build among the run's builds.
     */
    const key = `${folder} ${String(useFullBuild,)}`;
    /**
     The build an earlier package already asked for.
     */
    const held = builds.get(key,);
    if (held !== undefined) return held;
    /**
     This build. The whole build is asked for only when the caller said which kind it wants.
     */
    const built = runBuild({
      folder,
      cwd,
      ...(useFullBuild === undefined ? {} : { useFullBuild, }),
    },);
    builds.set(
      key,
      built,
    );
    return built;
  };
}

//endregion Building once a run

//region The package's own build

/**
 One of a package's build targets the check runs before its tests.
 */
export type OwnBuildTarget = 'build' | 'build.js';

/**
 A package the check does not build by its own `build` target before its tests.
 */
export type PackageOwnBuild = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   What is built instead: its JavaScript build alone, or nothing.
   */
  readonly build: 'build.js' | 'none';
  /**
   Why the full build is not run.
   */
  readonly reason: string;
};

/**
 The target that builds a package whole.
 */
const WHOLE_BUILD = 'build';

/**
 The target that builds a package's JavaScript alone.
 */
const JAVASCRIPT_BUILD = 'build.js';

/**
 Whether running one target of a package also runs another of its own, through what it declares it runs after.

 @param targets - the package's targets

 @param from - the target run

 @param to - the target asked about

 @returns whether it does

 @example
 ```ts
 runsOwnTarget({ targets, from: 'build', to: 'build.js' });
 ```
 */
function runsOwnTarget({
  targets,
  from,
  to,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly from: string;
  readonly to: string;
},): boolean {
  /**
   The targets already followed.
   */
  const followed = new Set<string>();
  /**
   The targets still to follow.
   */
  const pending: string[] = [from,];
  while (pending.length > 0) {
    /**
     The next target.
     */
    const name = pending.pop() ?? '';
    if (name === to) return true;
    if (followed.has(name,)) continue;
    followed.add(name,);
    for (const address of targets.get(name,)
      ?.dependencies
      ?? []) {
      // Only a target of the same folder, written `:name`, can be the one asked about.
      if (address.startsWith(':',)) pending.push(address.slice(1,),);
    }
  }
  return false;
}

/**
 The builds of a package that run before its own tests, in order: its whole build, as its `buildAndTest` target does, with
 its JavaScript build first when the whole build does not run it, because tests import what that one writes.

 @param folder - the package

 @param targets - what its `BUILD` file declares

 @param exceptions - the packages built another way

 @returns the target names to run, none for a package with no build

 @example
 ```ts
 ownBuildsOf({ folder: 'package/a/core', targets: targetsIn(buildText), exceptions: [] }); // ['build']
 ```
 */
export function ownBuildsOf({
  folder,
  targets,
  exceptions,
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly exceptions: readonly PackageOwnBuild[];
},): readonly OwnBuildTarget[] {
  /**
   The way this package is built when it is not the usual one.
   */
  const exception = exceptions.find(function isOfFolder(entry: PackageOwnBuild,): boolean {
    return entry.folder === folder;
  },);
  if (exception !== undefined) return exception.build === 'none' ? [] : [exception.build,];
  if (!targets.has(WHOLE_BUILD,)) return targets.has(JAVASCRIPT_BUILD,) ? [JAVASCRIPT_BUILD,] : [];
  if ((!targets.has(JAVASCRIPT_BUILD,)) || runsOwnTarget({
    targets,
    from: WHOLE_BUILD,
    to: JAVASCRIPT_BUILD,
  },)) return [WHOLE_BUILD,];
  return [
    JAVASCRIPT_BUILD,
    WHOLE_BUILD,
  ];
}

/**
 The builds of one package that come before its own tests.
 */
export type OwnBuilds = {
  /**
   What runs them, in order.
   */
  readonly builds: readonly (() => Promise<OxlintProgramAnswer>)[];
  /**
   Whether the package's unit test task runs every one of them itself.
   */
  readonly testsRunThem: boolean;
};

/**
 Whether a package's unit test task runs each of its builds itself, so that running them before it builds the package twice.

 @param targets - what its `BUILD` file declares

 @param builds - the builds asked about

 @returns whether it does, never for a package with no build

 @example
 ```ts
 testsRunEveryBuild({ targets: targetsIn(buildText), builds: ['build'] });
 ```
 */
export function testsRunEveryBuild({
  targets,
  builds,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly builds: readonly OwnBuildTarget[];
},): boolean {
  return (builds.length > 0) && builds.every(function runByTheTests(build: OwnBuildTarget,): boolean {
    return runsOwnTarget({
      targets,
      from: UNIT_TEST_TARGET,
      to: build,
    },);
  },);
}

//endregion The package's own build

//region Planning the builds

/**
 The folders to build before one package's tests, each dependency before the package that imports it and the package
 itself last when its own output is imported. The test loop builds the package itself by {@link ownBuildsOf}, whether or
 not this list names it.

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

/**
 The folders of the package build targets a package's `test.unit` task declares it runs after, except its own.

 A part of a package runs selected files through the shared unit files target, which does not declare the package's own
 test dependencies. Those builds are run once per shard before a package's parts, so every part sees what the whole
 `test.unit` task would have built.

 @param folder - the package folder

 @param targets - the targets of the package's `BUILD` file

 @returns the dependency folders whose build target the unit tests declare, sorted and once each

 @example
 ```ts
 unitTestBuildFoldersOf({ folder: 'package/a/core', targets: targetsIn(buildText) });
 ```
 */
export function unitTestBuildFoldersOf({
  folder,
  targets,
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
},): readonly string[] {
  /**
   The package's unit test target, when it declares one.
   */
  const unitTest = targets.get(UNIT_TEST_TARGET,);
  if (unitTest === undefined) return [];
  /**
   The folders whose build targets its unit test target declares.
   */
  const folders = new Set<string>();
  for (const dependency of unitTest.dependencies) {
    /**
     The dependency's folder and target name.
     */
    const address = addressOf({
      from: folder,
      address: dependency,
    },);
    if (address.name !== 'build') continue;
    if (address.folder === '') continue;
    if (address.folder === folder) continue;
    folders.add(address.folder,);
  }
  return [...folders,]
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

//endregion Planning the builds
