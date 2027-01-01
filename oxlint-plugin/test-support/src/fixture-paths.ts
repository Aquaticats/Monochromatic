import {
  findRoot,
  PNPM_WORKSPACE,
} from '@monochromatic-dev/fs-path-core/ts';
import {
  isAbsolute,
  resolve,
} from 'node:path';

/**
 Workspace root and fixture path resolution for the oxlint plugin fixture tests.

 @module
 */

//region Workspace root
// The workspace root every fixture path is resolved from, found once at
// import time from this shared test-support module.

/**
 Workspace root resolved from this shared test-support directory.
 
 @example
 ```ts
 OXLINT_PLUGIN_TEST_ROOT;
 ```
 */
export const OXLINT_PLUGIN_TEST_ROOT: string = await findRoot({
  cwd: import.meta.dirname,
  marker: PNPM_WORKSPACE,
},);

//endregion Workspace root

/**
 Options for locating one test-fixture package.
 */
export type FixturePackageRootParams = {
  /**
   Directory name under `package/test-fixture`.
   */
  readonly fixturePackageName: string;
};

/**
 Options for locating a fixture config file.
 */
export type FixtureConfigPathParams = FixturePackageRootParams & {
  /**
   Config filename inside the fixture package.
   */
  readonly fileName: string;
};

/**
 Options for resolving a lint target.
 */
export type ResolveFixtureTargetParams = {
  /**
   Source fixture root used for relative fixture paths.
   */
  readonly fixtureSourceRoot: string;
  /**
   Relative fixture path or absolute temp fixture path.
   */
  readonly fixturePath: string;
};


//region Fixture path resolution
// Absolute locations inside one fixture package, and resolution of a caller's
// relative fixture name against them while absolute temp paths pass through.

/**
 Returns absolute package root for one oxlint test fixture package.
 
 @param params - fixture package name to resolve
 
 @returns absolute path under `package/test-fixture`
 
 @example
 ```ts
 fixturePackageRoot({ fixturePackageName: 'oxlint-tsdoc' });
 ```
 */
export function fixturePackageRoot(params: FixturePackageRootParams,): string {
  /**
   Fixture package name to resolve under `package/test-fixture`.
   */
  const { fixturePackageName, } = params;
  return resolve(
    OXLINT_PLUGIN_TEST_ROOT,
    'package',
    'test-fixture',
    fixturePackageName,
  );
}

/**
 Returns absolute `src` root for one oxlint test fixture package.
 
 @param params - fixture package name to resolve
 
 @returns absolute path to fixture source directory
 
 @example
 ```ts
 fixtureSourceRoot({ fixturePackageName: 'oxlint-stylistic' });
 ```
 */
export function fixtureSourceRoot(params: FixturePackageRootParams,): string {
  return resolve(
    fixturePackageRoot(params,),
    'src',
  );
}

/**
 Returns absolute path to a fixture oxlint config file.
 
 @param params - fixture package and config filename
 
 @returns absolute config path
 
 @example
 ```ts
 fixtureConfigPath({ fixturePackageName: 'oxlint-tsdoc', fileName: '.oxlintrc.fixture.json' });
 ```
 */
export function fixtureConfigPath(params: FixtureConfigPathParams,): string {
  /**
   Fixture package name and config filename to resolve.
   */
  const {
    fixturePackageName,
    fileName,
  } = params;
  return resolve(
    fixturePackageRoot({ fixturePackageName, },),
    fileName,
  );
}

/**
 Resolves relative fixture names while preserving absolute temp paths.
 
 @param params - fixture source root and user-supplied path
 
 @returns absolute lint target path
 
 @example
 ```ts
 resolveFixtureTarget({ fixtureSourceRoot: FIXTURES, fixturePath: 'invalid/file.ts' });
 ```
 */
export function resolveFixtureTarget(params: ResolveFixtureTargetParams,): string {
  /**
   Fixture source root and target path to resolve.
   */
  const {
    fixtureSourceRoot: sourceRoot,
    fixturePath,
  } = params;
  return isAbsolute(fixturePath,)
    ? fixturePath
    : resolve(
      sourceRoot,
      fixturePath,
    );
}

//endregion Fixture path resolution
