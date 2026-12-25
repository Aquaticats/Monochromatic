/**
 Discovering packages with committed README recording scenarios.

 The check finds every scenario file under a package's `asset/readme/` folder
 without a list of packages, or restricts the search to package folders a
 caller names.
 */

import {
  glob,
} from 'node:fs/promises';
import {
  dirname,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  CliUsageError,
} from './errors.ts';

/**
 One package holding README recording scenarios.
 */
export type RecordingPackage = {
  readonly packagePath: string;
  readonly packageDirectory: string;
  readonly readmeDirectory: string;
  readonly scenarioPaths: readonly string[];
};

/**
 Suffix of a scenario file name.
 */
export const README_SCENARIO_SUFFIX = '.scenario.ts';

/**
 Converts a host path to forward-slash form for reports.

 @param path - path text

 @returns path with `/` separators
 */
function posixPath(path: string,): string {
  return path.split(sep,)
    .join('/',);
}

/**
 Whether a globbed path belongs to an installed dependency folder.

 @param path - globbed path

 @returns whether the path lies under `node_modules`
 */
function isDependencyPath(path: string,): boolean {
  return path.includes('node_modules',);
}

/**
 Package folder owning a scenario file path.

 @param scenarioPath - repository-relative scenario path

 @returns repository-relative package folder path
 */
function packagePathOfScenario(scenarioPath: string,): string {
  /**
   Start of the README asset marker in the path.
   */
  const markerAt = scenarioPath.indexOf('/asset/readme/',);
  return markerAt === (-1)
    ? dirname(scenarioPath,)
    : scenarioPath.slice(
      0,
      markerAt,
    );
}

/**
 Builds a package entry from repository-relative scenario paths.

 @param repositoryRoot - absolute repository root
 
 @param scenarioPaths - repository-relative scenario paths

 @returns sorted package entry

 @throws CliUsageError when no scenario files were found
 */
function packageFromScenarioPaths({
  repositoryRoot,
  scenarioPaths,
}: {
  readonly repositoryRoot: string;
  readonly scenarioPaths: readonly string[];
},): RecordingPackage {
  if (scenarioPaths.length === 0) {
    throw new CliUsageError(
      `no ${README_SCENARIO_SUFFIX} files were found for this package under ${repositoryRoot}`,
    );
  }
  /**
   Sorted scenario paths for deterministic reports.
   */
  const sorted = [...scenarioPaths,].toSorted(function byPath(
    left,
    right,
  ): number {
    return left.localeCompare(right,);
  },);
  /**
   First scenario path, used to derive the package folder.
   */
  const [first,] = sorted;
  if (first === undefined)
    throw new CliUsageError('no scenario paths were supplied',);
  /**
   Repository-relative package folder path.
   */
  const packagePath = packagePathOfScenario(first,);
  return {
    packagePath,
    packageDirectory: resolve(
      repositoryRoot,
      packagePath,
    ),
    readmeDirectory: resolve(
      repositoryRoot,
      packagePath,
      'asset',
      'readme',
    ),
    scenarioPaths: sorted,
  };
}

/**
 Finds every package with `asset/readme/*.scenario.ts` files.

 @param repositoryRoot - absolute repository root

 @param packagePaths - package folders to limit the search to, or empty for all

 @returns packages sorted by package path

 @throws CliUsageError when the selection finds no scenario files

 @example
 ```ts
 const packages = await discoverRecordingPackages({ repositoryRoot: '/repo' });
 ```
 */
export async function discoverRecordingPackages({
  repositoryRoot,
  packagePaths = [],
}: {
  readonly repositoryRoot: string;
  readonly packagePaths?: readonly string[];
},): Promise<readonly RecordingPackage[]> {
  /**
   Absolute repository root.
   */
  const root = resolve(repositoryRoot,);
  if (packagePaths.length === 0) {
    /**
     Repository-relative paths of every committed scenario.
     */
    const found: string[] = [];
    // Two folders below `package/` is where a package stands, so only those are listed: `package/**` would list every
    // folder of every dependency and build output first. A test holds every tracked scenario to be found here.
    for await (const file of glob(
      'package/*/*/asset/readme/**/*.scenario.ts',
      {
        cwd: root,
        exclude: isDependencyPath,
      },
    )) {
      found.push(posixPath(file,),);
    }
    if (found.length === 0) {
      throw new CliUsageError(
        `no package/*/*/asset/readme/*.scenario.ts files were found under ${root}`,
      );
    }
    /**
     Scenario paths grouped by package folder.
     */
    const byPackage = new Map<string, string[]>();
    for (const scenarioPath of found) {
      /**
       Package folder owning this scenario.
       */
      const packagePath = packagePathOfScenario(scenarioPath,);
      /**
       Existing scenario list for this package, when present.
       */
      const existing = byPackage.get(packagePath,);
      if (existing === undefined)
        byPackage.set(
          packagePath,
          [scenarioPath,],
        );
      else
        existing.push(scenarioPath,);
    }
    /**
     Package entries sorted by repository-relative package path.
     */
    const packages: RecordingPackage[] = [];
    /**
     Package folder paths sorted for deterministic reports.
     */
    const packagePathNames = [...byPackage.keys(),]
      .toSorted();
    for (const packagePath of packagePathNames) {
      /**
       Scenario paths recorded for this package.
       */
      const scenarioPaths = byPackage.get(packagePath,) ?? [];
      /**
       Scenario paths adjusted to this package, preserving relative names.
       */
      const sorted = [...scenarioPaths,].toSorted(function byPath(
        left,
        right,
      ): number {
        return left.localeCompare(right,);
      },);
      packages.push({
        packagePath,
        packageDirectory: resolve(
          root,
          packagePath,
        ),
        readmeDirectory: resolve(
          root,
          packagePath,
          'asset',
          'readme',
        ),
        scenarioPaths: sorted,
      },);
    }
    return packages;
  }
  /**
   Package entries collected from the explicit package list.
   */
  const packages: RecordingPackage[] = [];
  /**
   Package paths already examined, so a repeated argument is not checked twice.
   */
  const seen = new Set<string>();
  for (const packagePathInput of packagePaths) {
    /**
     Absolute package folder named by the caller.
     */
    const packageDirectory = resolve(
      root,
      packagePathInput,
    );
    /**
     Repository-relative form of the package folder.
     */
    const packagePath = posixPath(relative(
      root,
      packageDirectory,
    ),);
    if ((packagePath === '')
      || (packagePath === '..')
      || packagePath.startsWith('../',)) {
      throw new CliUsageError(
        `package folder ${packagePathInput} is outside the repository ${root}`,
      );
    }
    if (seen.has(packagePath,))
      continue;
    seen.add(packagePath,);
    /**
     Scenario paths found under this package's `asset/readme/`.
     */
    const found: string[] = [];
    // oxlint-disable-next-line eslint/no-await-in-loop -- each package path is discovered in order.
    for await (const file of glob(
      'asset/readme/**/*.scenario.ts',
      {
        cwd: packageDirectory,
      },
    )) {
      found.push(`${packagePath}/${posixPath(file,)}`,);
    }
    packages.push(packageFromScenarioPaths({
      repositoryRoot: root,
      scenarioPaths: found,
    },),);
  }
  return packages.toSorted(function byPackagePath(
    left,
    right,
  ): number {
    return left.packagePath
      .localeCompare(right.packagePath,);
  },);
}
