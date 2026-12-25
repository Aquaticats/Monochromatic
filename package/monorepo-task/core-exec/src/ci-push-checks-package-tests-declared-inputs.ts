/**
 What the root `BUILD` file declares about the files outside a package that its test reads.

 The root `BUILD` holds one `files(name="external_inputs_package_<path with / as _>", sources=[...])` target for each
 package whose tasks read files outside it, `sandbox_root_inputs` for the root files every test is given, and
 `sandbox_tools` for the tools a test is given. A test target's `workspace_invalidation_sources` repeats all of them beside
 the package's own closure. So what one package's test reads beyond its closure is what it declares itself, and what its
 invalidation list holds beyond the blocks every test is given.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only and reads the
 one-line `files` targets of the generated layout.

 @module
 */

//region Constants

/**
 How a `files` target of one line begins.
 */
const FILES_TARGET_PREFIX = 'files(name="';

/**
 The name prefix of the target that declares one package's inputs outside it.
 */
const EXTERNAL_INPUTS_PREFIX = 'external_inputs_';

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
   The root files every test is given.
   */
  readonly rootInputs: readonly string[];
  /**
   The tools every test is given.
   */
  readonly toolInputs: readonly string[];
};

/**
 The name and sources of one line that declares a `files` target.

 @param line - one line of the root `BUILD`

 @returns the quoted texts of the line, the name first, or nothing for any other line

 @example
 ```ts
 filesTargetOf('files(name="gitignore", sources=[".gitignore"])'); // ['gitignore', '.gitignore']
 ```
 */
function filesTargetOf(line: string,): readonly string[] {
  if (!line.startsWith(FILES_TARGET_PREFIX,)) return [];
  return line.split('"',)
    .filter(function isQuoted(
      _part: string,
      at: number,
    ): boolean {
      return (at % 2) === 1;
    },);
}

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
   Each `files` target's sources, by its name.
   */
  const targets = new Map<string, readonly string[]>();
  for (const line of rootBuildText.split('\n',)) {
    /**
     The line's quoted texts, the target's name first.
     */
    const [name, ...sources] = filesTargetOf(line,);
    if (name !== undefined) targets.set(
      name,
      sources,
    );
  }
  /**
   Each package's declarations, by the package's part of the target name.
   */
  const external = new Map<string, readonly string[]>();
  for (const [name, sources,] of targets) {
    if (name.startsWith(EXTERNAL_INPUTS_PREFIX,)) external.set(
      name.slice(EXTERNAL_INPUTS_PREFIX.length,),
      sources,
    );
  }
  return {
    external,
    rootInputs: targets.get(ROOT_INPUTS_TARGET,) ?? [],
    toolInputs: targets.get(TOOLS_TARGET,) ?? [],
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
}: {
  readonly folder: string;
  readonly invalidationSources: readonly string[];
  readonly declared: RootDeclarations;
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
  const own = declared.external
    .get(folder.replaceAll(
      '/',
      '_',
    ),)
    ?? [];
  return [
    ...new Set([
      ...own,
      ...invalidationSources.filter(function isItsOwn(source: string,): boolean {
        return !blockHolds({
          block,
          entry: source,
        },);
      },),
    ],),
  ].filter(function isOutside(source: string,): boolean {
    return !source.startsWith(`${folder}/`,);
  },);
}

//endregion What one package's test reads beyond the shared blocks
