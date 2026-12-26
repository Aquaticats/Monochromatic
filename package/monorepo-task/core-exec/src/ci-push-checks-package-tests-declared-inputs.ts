/**
 What the root `BUILD` file declares about the files outside a package that its test reads.

 The root `BUILD` holds one `files(name="external_inputs_package_<path with / as _>", sources=[...])` target for each
 package whose tasks read files outside it, `sandbox_root_inputs` for the root files every test is given, and
 `sandbox_tools` for the tools a test is given. A test target's `workspace_invalidation_sources` repeats all of them beside
 the package's own closure. So what one package's test reads beyond its closure is what it declares itself, and what its
 invalidation list holds beyond the blocks every test is given.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import { targetsIn, } from './ci-push-checks-build-targets.ts';

//region Constants

/**
 The name prefix of the target that declares one package's inputs outside it.
 */
const EXTERNAL_INPUTS_PREFIX = 'external_inputs_';

/**
 The name prefix of the target that lists the workspace package sources in one package's build sandbox.
 */
const WORKSPACE_SOURCES_PREFIX = 'workspace_sources_';

/**
 The target that declares the root files every test is given.
 */
const ROOT_INPUTS_TARGET = 'sandbox_root_inputs';

/**
 The target that declares the tools every test is given, the linter's plugins and configuration among them.
 */
const TOOLS_TARGET = 'sandbox_tools';

/**
 The ending of a pattern that reads everything under a folder.
 */
const EVERYTHING_UNDER = '/**';

//endregion Constants

//region Reading the root BUILD

/**
 What the root `BUILD` declares.
 */
export type RootDeclarations = {
  /**
   Each package's declared inputs outside it, by target name without its prefix.
   */
  readonly external: ReadonlyMap<string, readonly string[]>;
  /**
   Each package's workspace dependency source patterns, by target name without its prefix.
   */
  readonly workspaceSources: ReadonlyMap<string, readonly string[]>;
  /**
   The root files every test is given.
   */
  readonly rootInputs: readonly string[];
  /**
   The tools every test is given.
   */
  readonly toolInputs: readonly string[];
};

/**
 What the root `BUILD` declares about the files tests read outside their packages.

 @param rootBuildText - the root `BUILD` file's text

 @returns the packages' declared inputs and the blocks every test is given

 @example
 ```ts
 rootDeclarationsOf({ rootBuildText: 'files(name="sandbox_root_inputs", sources=["pants.toml"])' });
 ```
 */
export function rootDeclarationsOf({ rootBuildText, }: { readonly rootBuildText: string; },): RootDeclarations {
  /**
   Every target of the file, by its name.
   */
  const targets = targetsIn(rootBuildText,);
  /**
   Each package's declarations, by the package's part of the target name.
   */
  const external = new Map<string, readonly string[]>();
  /**
   Each package's workspace dependency source patterns, by the package's part of the target name.
   */
  const workspaceSources = new Map<string, readonly string[]>();
  for (const [name, { inputs, },] of targets) {
    if (name.startsWith(EXTERNAL_INPUTS_PREFIX,)) external.set(
      name.slice(EXTERNAL_INPUTS_PREFIX.length,),
      inputs,
    );
    if (name.startsWith(WORKSPACE_SOURCES_PREFIX,)) workspaceSources.set(
      name.slice(WORKSPACE_SOURCES_PREFIX.length,),
      inputs,
    );
  }
  return {
    external,
    workspaceSources,
    rootInputs: targets.get(ROOT_INPUTS_TARGET,)
      ?.inputs
      ?? [],
    toolInputs: targets.get(TOOLS_TARGET,)
      ?.inputs
      ?? [],
  };
}

//endregion Reading the root BUILD

//region What one package's test reads beyond the shared blocks

/**
 Whether one declared block already holds one entry: the block names it, or reads everything under a folder it is in.

 @param block - the block's patterns

 @param entry - one entry of a test's invalidation list

 @returns whether the block holds the entry

 @example
 ```ts
 blockHolds({ block: ['package/oxlint-plugin/**'], entry: 'package/oxlint-plugin/shared/package.json' }); // true
 ```
 */
function blockHolds({
  block,
  entry,
}: {
  readonly block: readonly string[];
  readonly entry: string;
},): boolean {
  return block.some(function holds(pattern: string,): boolean {
    if (pattern === entry) return true;
    return pattern.endsWith(EVERYTHING_UNDER,) && entry.startsWith(pattern.slice(
      0,
      1 - EVERYTHING_UNDER.length,
    ),);
  },);
}

/**
 The path patterns outside one package's own folder that its test reads and no shared block names: every pattern the
 package declares itself, and every other pattern of its test's invalidation list.

 @param folder - the package folder

 @param invalidationSources - the test target's invalidation list, from the repository root

 @param declared - what the root `BUILD` declares

 @returns each pattern, once

 @example
 ```ts
 inputsBeyondSharedBlockOf({ folder: 'package/a/core', invalidationSources: [], declared });
 ```
 */
export function inputsBeyondSharedBlockOf({
  folder,
  invalidationSources,
  declared,
  skipWorkspaceSources = false,
}: {
  readonly folder: string;
  readonly invalidationSources: readonly string[];
  readonly declared: RootDeclarations;
  readonly skipWorkspaceSources?: boolean;
},): readonly string[] {
  /**
   The blocks every test is given.
   */
  const block = [
    ...declared.rootInputs,
    ...declared.toolInputs,
  ];
  /**
   The package's own declarations, under the name its path gives the target.
   */
  const key = folder.replaceAll(
    '/',
    '_',
  );
  /**
   The package's own declared inputs outside it.
   */
  const own = declared.external
    .get(key,)
    ?? [];
  /**
   The workspace-sources block every dependency gives this package.
   */
  const workspaceBlock = declared.workspaceSources
    .get(key,)
    ?? [];
  return [
    ...new Set([
      ...own,
      ...invalidationSources.filter(function isItsOwn(source: string,): boolean {
        return (!blockHolds({
          block,
          entry: source,
        },))
          && ((!skipWorkspaceSources) || (!blockHolds({
            block: workspaceBlock,
            entry: source,
          },)));
      },),
    ],),
  ].filter(function isOutside(source: string,): boolean {
    return !source.startsWith(`${folder}/`,);
  },);
}

//endregion What one package's test reads beyond the shared blocks
