/**
 What one leg of the package tests check needs of the runner: the lines of the needs data for the packages the leg tests.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

//region What a leg needs

/**
 What one package's tests need of the runner.
 */
export type PackageRunnerNeed = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   `user-manager`, `tool:<name>` or `apt:<package>`.
   */
  readonly needs: readonly string[];
  /**
   What the package's tests do with it.
   */
  readonly reason: string;
};

/**
 What one leg needs, sorted by kind.
 */
export type LegNeeds = {
  /**
   Whether a package of the leg needs a lingering user manager.
   */
  readonly userManager: boolean;
  /**
   The repository tools to install.
   */
  readonly tools: readonly string[];
  /**
   The Ubuntu packages to install.
   */
  readonly aptPackages: readonly string[];
};

/**
 The mark of a need for a user manager.
 */
const USER_MANAGER_NEED = 'user-manager';

/**
 The mark before a repository tool's name.
 */
const TOOL_NEED = 'tool:';

/**
 The mark before an Ubuntu package's name.
 */
const APT_NEED = 'apt:';

/**
 What the packages of one leg need of the runner.

 @param folders - the leg's packages

 @param needs - the needs data

 @returns the leg's needs, each once and ordered

 @throws When a need is none of the three kinds

 @example
 ```ts
 legNeedsOf({ folders: ['package/pi-shared/subagent-driver'], needs: PACKAGE_TEST_RUNNER_NEEDS });
 ```
 */
export function legNeedsOf({
  folders,
  needs,
}: {
  readonly folders: readonly string[];
  readonly needs: readonly PackageRunnerNeed[];
},): LegNeeds {
  /**
   Every need of a package of this leg.
   */
  const wanted = new Set(needs
    .filter(function isOfLeg(need: PackageRunnerNeed,): boolean {
      return folders.includes(need.folder,);
    },)
    .flatMap(function needsOfPackage(need: PackageRunnerNeed,): readonly string[] {
      return need.needs;
    },),);
  /**
   The tools found so far.
   */
  const tools: string[] = [];
  /**
   The Ubuntu packages found so far.
   */
  const aptPackages: string[] = [];
  for (const need of [...wanted,].toSorted(function byName(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },)) {
    if (need === USER_MANAGER_NEED) continue;
    if (need.startsWith(TOOL_NEED,)) tools.push(need.slice(TOOL_NEED.length,),);
    else if (need.startsWith(APT_NEED,)) aptPackages.push(need.slice(APT_NEED.length,),);
    else throw new Error(`a runner need is neither ${USER_MANAGER_NEED}, ${TOOL_NEED}<name> nor ${APT_NEED}<package>: ${need}`,);
  }
  return {
    userManager: wanted.has(USER_MANAGER_NEED,),
    tools,
    aptPackages,
  };
}

//endregion What a leg needs
