/**
 Checks the root Playwright configs' shared active-package discovery policy.

 The test imports the real root configs, checks their selectors against files on
 disk, and verifies that every configured selector matches at least one active
 suite while paused and deprecated trees stay outside default discovery.
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { glob, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, pathToFileURL, } from 'node:url';

/**
 Repository root that holds the two Playwright configs and the active packages.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One root Playwright config under test.
 */
type DiscoveryConfig = {
  readonly file: string;
  readonly suffix: string;
  readonly importPath: string;
};

/**
 The two root configs and the suite suffix each owns.
 */
const discoveryConfigs: readonly DiscoveryConfig[] = [
  { file: 'playwright.browser.config.ts', suffix: '.browser.test.ts', importPath: 'playwright.browser.config.ts', },
  { file: 'playwright.e2e.config.ts', suffix: '.e2e.test.ts', importPath: 'playwright.e2e.config.ts', },
];

/**
 Collects repository-relative files matching one config selector under its testDir.

 @param options - config directory and configured selector

 @returns sorted repository-relative paths matching the selector

 @example
 ```ts
 await selectorMatches({ testDir: './package', selector: '**\/*.e2e.test.ts', });
 ```
 */
async function selectorMatches({ testDir, selector, }: {
  readonly testDir: string;
  readonly selector: string;
},): Promise<string[]> {
  const base = testDir.replace(/^\.\//u, '').replace(/\/$/u, '');
  const pattern = `${base}/${selector}`;
  const matches: string[] = [];
  for await (const file of glob(pattern, { cwd: repositoryRoot, exclude: (name,) => name.includes('node_modules'), },)) {
    matches.push(file,);
  }
  return matches.sort();
}

/**
 Lists active suite files under `package/` with one suffix.

 @param suffix - suite suffix such as `.browser.test.ts`

 @returns sorted repository-relative paths

 @example
 ```ts
 await activeSuiteFiles('.browser.test.ts');
 ```
 */
async function activeSuiteFiles(suffix: string,): Promise<string[]> {
  const matches: string[] = [];
  for await (const file of glob(`package/**/*${suffix}`, { cwd: repositoryRoot, exclude: (name,) => name.includes('node_modules'), },)) {
    matches.push(file,);
  }
  return matches.sort();
}

/**
 Reads one root Playwright config through its real module.

 @param config - config under test

 @returns resolved Playwright config object

 @example
 ```ts
 await loadedConfig(discoveryConfigs[0]);
 ```
 */
async function loadedConfig(config: DiscoveryConfig,): Promise<{
  readonly testDir?: string;
  readonly testMatch?: string | readonly string[];
  readonly testIgnore?: string | readonly string[];
}> {
  const url = pathToFileURL(join(repositoryRoot, config.importPath,),).href;
  const module = await import(url,) as {
    readonly default: {
      readonly testDir?: string;
      readonly testMatch?: string | readonly string[];
      readonly testIgnore?: string | readonly string[];
    };
  };
  return module.default;
}

/**
 Normalizes one Playwright selector field to a list.

 @param value - string or string array from a config

 @returns selector list

 @example
 ```ts
 asSelectors('**\/*.e2e.test.ts');
 ```
 */
function asSelectors(value: string | readonly string[] | undefined,): readonly string[] {
  if (value === undefined) return [];
  return typeof value === 'string' ? [value,] : value;
}

await describe({
  name: '',
  children: [
    ...discoveryConfigs.map(function describeConfig(config,) {
      return describe({
        name: `root ${config.file} discovery`,
        children: [
          it({
            name: 'uses the shared active package directory and excludes paused and deprecated trees',
            fn: async () => {
              const loaded = await loadedConfig(config,);
              expect(loaded.testDir,).toBe('./package',);
              expect(asSelectors(loaded.testIgnore,),).toEqual([
                'package-paused/**',
                'package-deprecated/**',
              ],);
            },
          },),
          it({
            name: `selects exactly the active ${config.suffix} suites and never a paused or deprecated file`,
            fn: async () => {
              const loaded = await loadedConfig(config,);
              const selectors = asSelectors(loaded.testMatch,);
              expect(selectors.length,).toBeGreaterThan(0,);
              const selected: string[] = [];
              for (const selector of selectors) {
                const matches = await selectorMatches({
                  testDir: loaded.testDir ?? '',
                  selector,
                },);
                expect(matches.length,).toBeGreaterThan(0,);
                selected.push(...matches,);
              }
              const expected = await activeSuiteFiles(config.suffix,);
              expect(selected.sort(),).toEqual(expected,);
              expect(selected.every(function activeOnly(file,) {
                return file.startsWith('package/',) && !file.startsWith('package-paused/',) && !file.startsWith('package-deprecated/',);
              },),).toBe(true,);
              const paused: string[] = [];
              for await (const file of glob(`package-paused/**/*${config.suffix}`, { cwd: repositoryRoot, exclude: (name,) => name.includes('node_modules'), },)) {
                paused.push(file,);
              }
              expect(paused.length,).toBeGreaterThan(0,);
              for (const file of paused) {
                expect(selected,).not.toContain(file,);
              }
            },
          },),
        ],
      },);
    },),
  ],
},);
