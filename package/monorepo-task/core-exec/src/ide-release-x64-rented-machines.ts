/**
 The choices the x64 legs of `.github/workflows/ide-release.yml` make when they rent a machine through `mvm`
 (doc/decision/ci-provider.md).

 Imports nothing, because the step that rents the machine runs before any dependency is installed.

 @module
 */

/**
 One x64 leg of the IDE release that runs on a rented machine.
 */
export type IdeReleaseX64Leg = 'build' | 'tests';

/**
 The folder inside the checkout where a rented leg keeps its runner files and brings its results back.
 */
export const RENTED_LEG_CACHE = '.cache/ide-release-x64';

/**
 The files the build leg brings back from the rented machine, relative to the checkout on it.

 @param version - The released version

 @returns The files `mvm run-commit --pull` brings back

 @example
 ```ts
 ideReleaseBuildPullPaths({ version: '0.2.0' });
 ```
 */
function ideReleaseBuildPullPaths({ version, }: { readonly version: string; },): readonly string[] {
  return [
    `${RENTED_LEG_CACHE}/ide-assets/ide-${version}-linux-x64.tar.gz`,
    `${RENTED_LEG_CACHE}/ide-assets/ide-${version}-third-party-licenses.txt`,
    `${RENTED_LEG_CACHE}/ide-meta/rustc-x64.txt`,
    'package/ide/app/dist/monochromatic-ide',
  ];
}

/**
 The arguments of `mvm run-commit` for one x64 leg of the IDE release. A release asks for no spot machine.

 @param leg - The leg the machine runs

 @param version - The released version, empty for the tests leg

 @param machineName - The name of the machine, unique to this run and attempt

 @returns The arguments after the path of the `mvm` program

 @example
 ```ts
 ideReleaseRentedLegMvmArguments({ leg: 'tests', version: '', machineName: 'id-x64-tests-9-1' });
 ```
 */
export function ideReleaseRentedLegMvmArguments({
  leg,
  version,
  machineName,
}: {
  readonly leg: IdeReleaseX64Leg;
  readonly version: string;
  readonly machineName: string;
},): readonly string[] {
  /**
   What the build leg brings back, and nothing from the tests leg.
   */
  const pulled = leg === 'build'
    ? ideReleaseBuildPullPaths({ version, },)
      .flatMap(function pull(path: string,): readonly string[] {
        return [
          '--pull',
          path,
        ];
      },)
    : [];
  return [
    '--backend',
    'gcloud',
    'run-commit',
    '--again-when-taken-away',
    '--rental',
    'on-demand',
    '--as-normal-user',
    '--name',
    machineName,
    // No later run knows this one's name, so a disk kept of it would only cost money.
    '--keep-no-disk',
    '--vcpus',
    '16',
    '--memory',
    '64',
    '--disk-gib',
    '100',
    '--quota-wait-seconds',
    '300',
    '--needs',
    'rust',
    '--needs',
    'npm',
    ...pulled,
    [
      `CHECK='ide-release-x64'`,
      `GITHUB_JOB='${leg === 'tests' ? 'tests' : 'build'}'`,
      `LEG='${leg}'`,
      `VERSION='${version}'`,
      'node package/monorepo-task/core-exec/src/ci-rented-machine-leg.ts',
    ].join(' ',),
  ];
}
