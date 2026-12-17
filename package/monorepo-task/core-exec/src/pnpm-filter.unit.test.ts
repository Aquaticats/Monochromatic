import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  filterPnpmOutput,
  isAllowedCycleWarning,
  type CycleManifestLookup,
} from '../dist/final/node/testing.mjs';

//region Fixtures

/**
 Plain warning prefix pnpm 12.29.0 wrote to standard output on 2026-12-16 during
 `pnpm install --lockfile-only --frozen-lockfile --ignore-scripts`.
 */
const PNPM_12_WARNING_PREFIX = '[WARN] There are cyclic workspace dependencies: ';

/**
 Older warning prefix the first pnpm cycle filter was written against.
 */
const PNPM_OLDER_WARNING_PREFIX = '\u2009WARN\u2009 There are cyclic workspace dependencies: ';

/**
 Root prefix of the synthetic package folders these cases name.
 */
const FIXTURE_ROOT = '/fixture';

/**
 Build the absolute package folder a fixture case names.

 @param packagePath - package path below `package/`, such as `async-time/core`

 @returns absolute folder path as pnpm prints it in a cycle warning

 @example
 ```ts
 fixturePackageDirectory('async-time/core'); // '/fixture/package/async-time/core'
 ```
 */
function fixturePackageDirectory(packagePath: string,): string {
  return `${FIXTURE_ROOT}/package/${packagePath}`;
}

/**
 One manifest entry the cycle rule reads, keyed by fixture package path.

 @param directory - package path below `package/`

 @param name - package name the manifest declares

 @param developmentDependencies - package names the manifest declares as devDependencies

 @returns absolute folder and manifest pair

 @example
 ```ts
 fixtureManifest({ directory: 'a/core', name: '@scope/a', developmentDependencies: ['@scope/b'] });
 ```
 */
function fixtureManifest({
  directory,
  name,
  developmentDependencies,
}: {
  readonly directory: string;
  readonly name: string;
  readonly developmentDependencies: readonly string[];
},): readonly [string, { readonly name: string; readonly devDependencies: Readonly<Record<string, string>> }] {
  /** Development dependency map keyed by package name. */
  const devDependencies: Record<string, string> = {};
  for (const dependency of developmentDependencies)
    devDependencies[dependency] = 'workspace:*';
  return [fixturePackageDirectory(directory,), { name, devDependencies, },];
}

/**
 Manifest lookup holding the fixture packages of the cyclic warning cases.

 @returns lookup keyed by absolute fixture package folder

 @example
 ```ts
 fixtureManifestLookup();
 ```
 */
function fixtureManifestLookup(): CycleManifestLookup {
  return new Map([
    fixtureManifest({
      directory: 'async-time/core',
      name: '@monochromatic-dev/async-time-core',
      developmentDependencies: ['@monochromatic-dev/test-harness-core',],
    },),
    fixtureManifest({
      directory: 'test-harness/core',
      name: '@monochromatic-dev/test-harness-core',
      developmentDependencies: ['@monochromatic-dev/config-rolldown',],
    },),
    fixtureManifest({
      directory: 'logger/core',
      name: '@monochromatic-dev/logger-core',
      developmentDependencies: ['@monochromatic-dev/async-time-core',],
    },),
    fixtureManifest({
      directory: 'config/rolldown',
      name: '@monochromatic-dev/config-rolldown',
      developmentDependencies: [],
    },),
    fixtureManifest({
      directory: 'type-guard/core',
      name: '@monochromatic-dev/type-guard-core',
      developmentDependencies: ['@monochromatic-dev/config-rolldown',],
    },),
    fixtureManifest({
      directory: 'runtime/a',
      name: '@monochromatic-dev/runtime-a',
      developmentDependencies: [],
    },),
    fixtureManifest({
      directory: 'runtime/b',
      name: '@monochromatic-dev/runtime-b',
      developmentDependencies: [],
    },),
  ],);
}

/**
 Absolute path of one package in the first fixture loop.

 @param packagePath - package path below `package/`

 @returns absolute package folder
 */
function loopMemberDirectory(packagePath: string,): string {
  return fixturePackageDirectory(packagePath,);
}

/**
 Warning line naming one loop whose members include a development dependency.

 @param prefix - warning prefix to build the line with

 @returns one pnpm cycle warning line

 @example
 ```ts
 developmentLoopWarning(PNPM_12_WARNING_PREFIX);
 ```
 */
function developmentLoopWarning(prefix: string,): string {
  return `${prefix}${loopMemberDirectory('async-time/core',)}, ${loopMemberDirectory('test-harness/core',)}, ${loopMemberDirectory('logger/core',)}`;
}

/**
 Warning line naming two semicolon-separated loops, both passing through a development dependency.

 @param prefix - warning prefix to build the line with

 @returns one pnpm cycle warning line

 @example
 ```ts
 twoDevelopmentLoopWarning(PNPM_12_WARNING_PREFIX);
 ```
 */
function twoDevelopmentLoopWarning(prefix: string,): string {
  return `${developmentLoopWarning(prefix,)}; ${loopMemberDirectory('config/rolldown',)}, ${loopMemberDirectory('type-guard/core',)}`;
}

/**
 Warning line naming one loop of packages that declare no development dependency.

 @returns one pnpm cycle warning line
 */
function runtimeOnlyLoopWarning(): string {
  return `${PNPM_12_WARNING_PREFIX}${loopMemberDirectory('runtime/a',)}, ${loopMemberDirectory('runtime/b',)}`;
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: isAllowedCycleWarning.name,
      children: [
        it({
          name: 'allows a loop whose members include a development dependency',
          fn: async () => {
            const line = developmentLoopWarning(PNPM_12_WARNING_PREFIX,);
            expect(isAllowedCycleWarning({ line, manifests: fixtureManifestLookup(), },),)
              .toBe(true,);
          },
        },),
        it({
          name: 'allows semicolon-separated loops when every loop passes through a development dependency',
          fn: async () => {
            const line = twoDevelopmentLoopWarning(PNPM_12_WARNING_PREFIX,);
            expect(isAllowedCycleWarning({ line, manifests: fixtureManifestLookup(), },),)
              .toBe(true,);
          },
        },),
        it({
          name: 'accepts the older thin-space warning prefix',
          fn: async () => {
            const line = developmentLoopWarning(PNPM_OLDER_WARNING_PREFIX,);
            expect(isAllowedCycleWarning({ line, manifests: fixtureManifestLookup(), },),)
              .toBe(true,);
          },
        },),
        it({
          name: 'refuses a loop made only of runtime dependencies',
          fn: async () => {
            const line = runtimeOnlyLoopWarning();
            expect(isAllowedCycleWarning({ line, manifests: fixtureManifestLookup(), },),)
              .toBe(false,);
          },
        },),
        it({
          name: 'refuses when any semicolon-separated loop keeps no development dependency',
          fn: async () => {
            const line = `${developmentLoopWarning(PNPM_12_WARNING_PREFIX,)}; ${loopMemberDirectory('runtime/a',)}, ${loopMemberDirectory('runtime/b',)}`;
            expect(isAllowedCycleWarning({ line, manifests: fixtureManifestLookup(), },),)
              .toBe(false,);
          },
        },),
        it({
          name: 'refuses when a named package manifest is missing',
          fn: async () => {
            const line = `${PNPM_12_WARNING_PREFIX}${loopMemberDirectory('async-time/core',)}, ${loopMemberDirectory('missing/pkg',)}`;
            expect(isAllowedCycleWarning({ line, manifests: fixtureManifestLookup(), },),)
              .toBe(false,);
          },
        },),
        it({
          name: 'returns false for unrelated warnings',
          fn: async () => {
            expect(isAllowedCycleWarning({
              line: `[WARN] deprecated package: some-old-pkg@1.0.0`,
              manifests: fixtureManifestLookup(),
            },),)
              .toBe(false,);
          },
        },),
        it({
          name: 'returns false for empty string',
          fn: async () => {
            expect(isAllowedCycleWarning({ line: '', manifests: fixtureManifestLookup(), },),).toBe(false,);
          },
        },),
        it({
          name: 'allows the repository cycle warning read from its own manifests',
          fn: async () => {
            const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);
            const line = `${PNPM_12_WARNING_PREFIX}${repositoryRoot}package/async-time/core, ${repositoryRoot}package/test-harness/core, ${repositoryRoot}package/logger/core; ${repositoryRoot}package/config/rolldown, ${repositoryRoot}package/type-guard/core`;
            expect(isAllowedCycleWarning({ line, },),)
              .toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: filterPnpmOutput.name,
      children: [
        it({
          name: 'removes an allowed multi-loop warning while keeping other lines',
          fn: async () => {
            const output = [
              twoDevelopmentLoopWarning(PNPM_12_WARNING_PREFIX,),
              `[WARN] deprecated package: old-pkg@1.0.0`,
              '',
            ]
              .join('\n',);
            expect(filterPnpmOutput({ output, manifests: fixtureManifestLookup(), },),)
              .not.toContain('cyclic workspace dependencies',);
            expect(filterPnpmOutput({ output, manifests: fixtureManifestLookup(), },),)
              .toContain('deprecated package',);
          },
        },),
        it({
          name: 'returns empty string for empty input',
          fn: async () => {
            expect(filterPnpmOutput({ output: '', manifests: fixtureManifestLookup(), },),).toBe('',);
          },
        },),
        it({
          name: 'preserves all lines when no cycle warning is present',
          fn: async () => {
            const output = 'some output\nanother line\n';
            expect(filterPnpmOutput({ output, manifests: fixtureManifestLookup(), },),).toBe(output,);
          },
        },),
        it({
          name: 'does not filter a runtime-only cycle warning',
          fn: async () => {
            const output = `${runtimeOnlyLoopWarning()}\n`;
            expect(filterPnpmOutput({ output, manifests: fixtureManifestLookup(), },),).toBe(output,);
          },
        },),
      ],
    },),
  ],
},);
