/**
 Checks the root Playwright configs' shared active-package discovery policy.

 The test imports the real root configs, checks their selectors against the files
 Git tracks, and verifies that every configured selector matches at least one active
 suite while paused and deprecated trees stay outside default discovery.
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';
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
 A loaded Playwright config's discovery fields.
 */
type DiscoveryShape = {
  readonly testDir?: string;
  readonly testMatch?: string | readonly string[];
  readonly testIgnore?: string | readonly string[];
};

/**
 The two root configs and the suite suffix each owns.
 */
const discoveryConfigs: readonly DiscoveryConfig[] = [
  { file: 'playwright.browser.config.ts', suffix: '.browser.test.ts', importPath: 'playwright.browser.config.ts', },
  { file: 'playwright.e2e.config.ts', suffix: '.e2e.test.ts', importPath: 'playwright.e2e.config.ts', },
];

/**
 Orders two repository-relative paths.

 @param left - first path

 @param right - second path

 @returns negative, zero or positive comparison result

 @example
 ```ts
 comparePaths('a', 'b') < 0;
 ```
 */
function comparePaths(left: string, right: string,): number {
  if (left < right) return -1;
  if (left > right) return 1;
  return 0;
}

/**
 Collects the tracked files of the repository that match one glob, asked of Git:
 a walk below `package/` lists every folder of every build output.

 @param pattern - glob relative to the repository root

 @returns sorted repository-relative paths

 @example
 ```ts
 await collectGlob('package/**\/*.e2e.test.ts');
 ```
 */
async function collectGlob(pattern: string,): Promise<readonly string[]> {
  const files = await listFilesWithGit({
    repositoryRoot,
    filesAskedFor: 'tracked',
    pathspecs: [`:(glob)${pattern}`,],
  },);
  return files.toSorted(comparePaths,);
}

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
},): Promise<readonly string[]> {
  const withoutDot = testDir.startsWith('./',) ? testDir.slice(2,) : testDir;
  const base = withoutDot.endsWith('/',) ? withoutDot.slice(0, -1,) : withoutDot;
  return await collectGlob(`${base}/${selector}`,);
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
async function activeSuiteFiles(suffix: string,): Promise<readonly string[]> {
  return await collectGlob(`package/**/*${suffix}`,);
}

/**
 Whether one value is a string or an array of strings.

 @param value - unknown value from a loaded config

 @returns true when the value is a selector field

 @example
 ```ts
 isSelectorValue('**\/*.e2e.test.ts'); // true
 ```
 */
function isSelectorValue(value: unknown,): boolean {
  if ((typeof value) === 'string') return true;
  if (!Array.isArray(value)) return false;
  return value.every((entry,) => (typeof entry) === 'string',);
}

/**
 Whether one value matches the loaded config shape.

 @param value - unknown module default

 @returns true when the value carries only string or selector fields

 @example
 ```ts
 isDiscoveryShape({ testDir: './package', });
 ```
 */
function isDiscoveryShape(value: unknown,): value is DiscoveryShape {
  if ((typeof value) !== 'object') return false;
  if (value === null) return false;
  const record = value as Record<string, unknown>;
  if ((record.testDir !== undefined) && ((typeof record.testDir) !== 'string')) return false;
  if ((record.testMatch !== undefined) && (!isSelectorValue(record.testMatch,))) return false;
  if ((record.testIgnore !== undefined) && (!isSelectorValue(record.testIgnore,))) return false;
  return true;
}

/**
 Reads one root Playwright config through its real module.

 @param config - config under test

 @returns resolved Playwright config's discovery fields

 @example
 ```ts
 await loadedConfig(discoveryConfigs[0]);
 ```
 */
async function loadedConfig(config: DiscoveryConfig,): Promise<DiscoveryShape> {
  const url = pathToFileURL(join(repositoryRoot, config.importPath,),).href;
  const module: unknown = await import(url,);
  if ((typeof module) !== 'object') throw new Error(`${config.file} has no module object`,);
  if (module === null) throw new Error(`${config.file} has no module object`,);
  if (!('default' in module)) throw new Error(`${config.file} has no default export`,);
  const loaded: unknown = module.default;
  if (!isDiscoveryShape(loaded,)) throw new Error(`${config.file} has an unexpected discovery shape`,);
  return loaded;
}

/**
 Normalizes one Playwright selector field to a list.

 @param config - loaded config

 @param field - selector field name

 @returns selector list

 @example
 ```ts
 selectorsOf({ testMatch: '**\/*.e2e.test.ts', }, 'testMatch');
 ```
 */
function selectorsOf(config: DiscoveryShape, field: 'testMatch' | 'testIgnore',): readonly string[] {
  const value = config[field];
  if (value === undefined) return [];
  return ((typeof value) === 'string') ? [value,] : value;
}

/**
 Whether a selected path belongs to the active package tree.

 @param file - repository-relative path

 @returns true for a file under `package/`

 @example
 ```ts
 isActivePackageFile('package/dom/core/src/prompt.e2e.test.ts'); // true
 ```
 */
function isActivePackageFile(file: string,): boolean {
  if (!file.startsWith('package/',)) return false;
  if (file.startsWith('package-paused/',)) return false;
  if (file.startsWith('package-deprecated/',)) return false;
  return true;
}

await describe({
  name: '',
  children: discoveryConfigs.map(function describeConfig(config,) {
    return describe({
      name: `root ${config.file} discovery`,
      children: [
        it({
          name: 'uses the shared active package directory and excludes paused and deprecated trees',
          fn: async () => {
            const loaded = await loadedConfig(config,);
            expect(loaded.testDir,).toBe('./package',);
            expect(selectorsOf(loaded, 'testIgnore',),).toEqual([
              'package-paused/**',
              'package-deprecated/**',
            ],);
          },
        },),
        it({
          name: `selects exactly the active ${config.suffix} suites and never a paused or deprecated file`,
          fn: async () => {
            const loaded = await loadedConfig(config,);
            if (loaded.testDir === undefined) throw new Error(`${config.file} has no testDir`,);
            const { testDir, } = loaded;
            const selectors = selectorsOf(loaded, 'testMatch',);
            expect(selectors.length,).toBeGreaterThan(0,);
            const matchesBySelector = await Promise.all(selectors.map(async function match(selector,) {
              const matches = await selectorMatches({ testDir, selector, },);
              expect(matches.length,).toBeGreaterThan(0,);
              return matches;
            },),);
            const selected = matchesBySelector.flat().toSorted(comparePaths,);
            const expected = await activeSuiteFiles(config.suffix,);
            expect(selected,).toEqual(expected,);
            expect(selected.every(isActivePackageFile,),).toBe(true,);
            const paused = await collectGlob(`package-paused/**/*${config.suffix}`,);
            expect(paused.length,).toBeGreaterThan(0,);
            for (const file of paused) {
              expect(selected,).not.toContain(file,);
            }
          },
        },),
      ],
    },);
  },),
},);
