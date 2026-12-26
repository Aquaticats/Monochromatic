/**
 Checks the music player's speed workflow and the nextest `limits` profiles it runs: each profile selects
 exactly the tests that reach `hold_to_the_limit` in its package, so a new caller cannot be forgotten,
 and the workflow builds those tests in a release build and runs them one at a time with their TIME lines shown.

 The Rust source is read as text, the way the workflow and tests are checked in the release wiring test.
 The caller graph is built from the `#[test]` functions, the functions they call in the same file, and the
 functions whose bodies contain `hold_to_the_limit(`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
  readdir,
} from 'node:fs/promises';

/**
 The repository root the test reads paths from.
 */
const REPOSITORY_ROOT = new URL('../../../../', import.meta.url,);

/**
 The workflow under test.
 */
const WORKFLOW_PATH = '.github/workflows/music-player-speed.yml';

/**
 The desktop player's package folder.
 */
const DESKTOP_ROOT = 'package/music-player/desktop-app';

/**
 Search-core's package folder.
 */
const SEARCH_CORE_ROOT = 'package/music-player/search-core';

/**
 The nextest configuration path inside each package.
 */
const NEXTEST_CONFIG = '.config/nextest.toml';

/**
 The function whose callers the `limits` profile must select.
 */
const HOLD_TO_THE_LIMIT = 'hold_to_the_limit';

/**
 One function found in a Rust source file.

 @example
 ```ts
 const fn = { name: 'report_index', isTest: false, calls: ['hold_to_the_limit',], callsLimit: true, };
 ```
 */
type RustFunction = {
  /**
   The function's name.
   */
  readonly name: string;
  /**
   Whether the function carries a `#[test]` attribute.
   */
  readonly isTest: boolean;
  /**
   The functions this function calls by name.
   */
  readonly calls: readonly string[];
  /**
   Whether this function's body calls `hold_to_the_limit`.
   */
  readonly callsLimit: boolean;
};

/**
 Reads one repository file as UTF-8 text.

 @param path - Repository-relative path

 @returns the file's text

 @example
 ```ts
 const workflow = await readRepositoryFile('.github/workflows/music-player-speed.yml',);
 ```
 */
async function readRepositoryFile(path: string,): Promise<string> {
  return readFile(new URL(path, REPOSITORY_ROOT,), 'utf8',);
}

/**
 Lists every Rust source file under one folder, using a work stack.

 @param folder - Repository-relative folder

 @returns the repository-relative paths of its `.rs` files

 @example
 ```ts
 const files = await rustFilesUnder('package/music-player/desktop-app/src',);
 ```
 */
async function rustFilesUnder(folder: string,): Promise<readonly string[]> {
  const pending: string[] = [folder,];
  const files: string[] = [];
  while (pending.length > 0) {
    const current = pending.pop();
    if (current === undefined)
      break;
    const entries = await readdir(new URL(current, REPOSITORY_ROOT,), { withFileTypes: true, },);
    for (const entry of entries) {
      const path = `${current}/${entry.name}`;
      if (entry.isDirectory())
        pending.push(path,);
      else if (entry.name.endsWith('.rs',))
        files.push(path,);
    }
  }
  return files;
}

/**
 Finds the functions in one Rust source file and what each calls.

 @param source - The file's text

 @returns one entry per function declaration found

 @example
 ```ts
 const functions = functionsOf(await readRepositoryFile('package/music-player/desktop-app/src/scale_tests.rs',),);
 ```
 */
function functionsOf(source: string,): readonly RustFunction[] {
  const lines = source.split('\n',);
  const starts: { readonly index: number; readonly name: string; readonly isTest: boolean }[] = [];
  let pendingTest = false;
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index] ?? '';
    const trimmed = line.trim();
    if (trimmed.startsWith('//',))
      continue;
    if (trimmed === '#[test]')
      pendingTest = true;
    const match = /^(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:<[^>]*>)?\s*\(/.exec(
      trimmed,
    );
    if (match === null)
      continue;
    starts.push({
      index,
      name: match[1] ?? '',
      isTest: pendingTest,
    },);
    pendingTest = false;
  }
  const functions: RustFunction[] = [];
  for (let position = 0; position < starts.length; position += 1) {
    const start = starts[position];
    if (start === undefined)
      break;
    const end = starts[position + 1]?.index ?? lines.length;
    const body = lines.slice(start.index, end,);
    const calls = new Set<string>();
    let callsLimit = false;
    for (const rawLine of body) {
      const line = rawLine.trim();
      if (line.startsWith('//',) || line.startsWith('*',))
        continue;
      for (const match of line.matchAll(/\b([A-Za-z_][A-Za-z0-9_]*)\s*\(/g,)) {
        const called = match[1] ?? '';
        if (called !== start.name)
          calls.add(called,);
        if ((called === HOLD_TO_THE_LIMIT) && (called !== start.name))
          callsLimit = true;
      }
    }
    functions.push({
      name: start.name,
      isTest: start.isTest,
      calls: [...calls,],
      callsLimit,
    },);
  }
  return functions;
}

/**
 Lists the test functions in one Rust source file that reach `hold_to_the_limit`.

 @param source - The file's text

 @returns the names of those `#[test]` functions

 @example
 ```ts
 const names = timeLimitTestsInFile(await readRepositoryFile('package/music-player/desktop-app/src/scale_tests.rs',),);
 ```
 */
function timeLimitTestsInFile(source: string,): readonly string[] {
  const functions = functionsOf(source,);
  const byName = new Map<string, RustFunction[]>();
  for (const fn of functions) {
    const existing = byName.get(fn.name,) ?? [];
    existing.push(fn,);
    byName.set(fn.name, existing,);
  }
  const testNames: string[] = [];
  for (const test of functions) {
    if (!test.isTest)
      continue;
    const pending: RustFunction[] = [test,];
    const visited = new Set<RustFunction>();
    let reachesLimit = false;
    while (pending.length > 0) {
      const current = pending.pop();
      if (current === undefined)
        break;
      if (visited.has(current,))
        continue;
      visited.add(current,);
      if (current.callsLimit) {
        reachesLimit = true;
        break;
      }
      for (const called of current.calls) {
        for (const next of byName.get(called,) ?? [])
          pending.push(next,);
      }
    }
    if (reachesLimit)
      testNames.push(test.name,);
  }
  return testNames;
}

/**
 Lists the time-limit test names a package's Rust sources hold.

 @param packageRoot - The package's repository-relative folder

 @param folders - The source folders inside the package

 @returns the sorted test function names that reach `hold_to_the_limit`

 @example
 ```ts
 const names = await timeLimitTestNames('package/music-player/desktop-app', ['src',],);
 ```
 */
async function timeLimitTestNames(
  packageRoot: string,
  folders: readonly string[],
): Promise<readonly string[]> {
  const names = new Set<string>();
  for (const folder of folders) {
    for (const path of await rustFilesUnder(`${packageRoot}/${folder}`,)) {
      const source = await readFile(new URL(path, REPOSITORY_ROOT,), 'utf8',);
      for (const name of timeLimitTestsInFile(source,))
        names.add(name,);
    }
  }
  return [...names,].toSorted();
}

/**
 Reads the `default-filter` of a package's `limits` nextest profile.

 @param configText - The text of `.config/nextest.toml`

 @returns the filter expression

 @throws {@link Error} When the profile or its `default-filter` is absent

 @example
 ```ts
 const filter = limitsFilterOf(await readRepositoryFile('package/music-player/search-core/.config/nextest.toml',),);
 ```
 */
function limitsFilterOf(configText: string,): string {
  let inLimits = false;
  for (const line of configText.split('\n',)) {
    const trimmed = line.trim();
    if (trimmed.startsWith('[',)) {
      inLimits = trimmed === '[profile.limits]';
      continue;
    }
    if ((!inLimits) || trimmed.startsWith('#',))
      continue;
    const match = /^default-filter\s*=\s*"([^"]*)"$/.exec(trimmed,);
    if (match !== null)
      return match[1] ?? '';
  }
  throw new Error('The limits nextest profile has no default-filter.',);
}

/**
 Reads the leaf test names a `limits` filter selects.

 @param filter - The `default-filter` expression

 @returns the sorted test names, empty for `none()`

 @throws {@link Error} When the filter is not the `test(/...|.../)` or `none()` form

 @example
 ```ts
 const names = testNamesOfFilter('test(/scale_tests|refresh_scale_tests/)',);
 ```
 */
function testNamesOfFilter(filter: string,): readonly string[] {
  const trimmed = filter.trim();
  if (trimmed === 'none()')
    return [];
  const match = /^test\(\/(.*)\/\)$/.exec(trimmed,);
  if (match === null)
    throw new Error(`The limits filter is not a test(/.../) expression: ${filter}`,);
  return (match[1] ?? '')
    .split('|',)
    .map(function trimmedName(name: string,): string {
      return name.trim();
    },)
    .filter(function nonEmpty(name: string,): boolean {
      return name.length > 0;
    },)
    .toSorted();
}

/**
 The desktop player's time-limit test names.
 */
const DESKTOP_LIMIT_TESTS = await timeLimitTestNames(
  DESKTOP_ROOT,
  ['src',],
);

/**
 Search-core's time-limit test names.
 */
const SEARCH_CORE_LIMIT_TESTS = await timeLimitTestNames(
  SEARCH_CORE_ROOT,
  ['src', 'tests',],
);

/**
 The desktop player's `limits` nextest filter.
 */
const DESKTOP_LIMITS_FILTER = limitsFilterOf(
  await readRepositoryFile(`${DESKTOP_ROOT}/${NEXTEST_CONFIG}`,),
);

/**
 Search-core's `limits` nextest filter.
 */
const SEARCH_CORE_LIMITS_FILTER = limitsFilterOf(
  await readRepositoryFile(`${SEARCH_CORE_ROOT}/${NEXTEST_CONFIG}`,),
);

/**
 The speed workflow's text.
 */
const SPEED_WORKFLOW = await readRepositoryFile(WORKFLOW_PATH,);

await describe({
  name: 'music-player speed workflow',
  children: [
    describe({
      name: 'the limits nextest profiles',
      children: [
        it({
          name: 'desktop player selects every test that reaches hold_to_the_limit, and no other',
          fn: function desktopFilter() {
            expect(DESKTOP_LIMIT_TESTS.length,).toBeGreaterThan(0,);
            expect(testNamesOfFilter(DESKTOP_LIMITS_FILTER,),).toEqual(DESKTOP_LIMIT_TESTS,);
          },
        },),
        it({
          name: 'search-core selects every test that reaches hold_to_the_limit, and no other',
          fn: function searchCoreFilter() {
            expect(testNamesOfFilter(SEARCH_CORE_LIMITS_FILTER,),).toEqual(SEARCH_CORE_LIMIT_TESTS,);
          },
        },),
      ],
    },),
    describe({
      name: 'the speed workflow',
      children: [
        it({
          name: 'runs when called, dispatched or pushed to main with a change to the player or search-core',
          fn: function triggers() {
            expect(SPEED_WORKFLOW,).toContain('  workflow_call:',);
            expect(SPEED_WORKFLOW,).toContain('  workflow_dispatch:',);
            expect(SPEED_WORKFLOW,).toContain("    branches: ['main']",);
            expect(SPEED_WORKFLOW,).toContain("      - 'package/music-player/desktop-app/src/**'",);
            expect(SPEED_WORKFLOW,).toContain("      - 'package/music-player/search-core/src/**'",);
          },
        },),
        it({
          name: 'has a limits job on ubuntu-24.04 that runs both packages in a release build one test at a time',
          fn: function limitsJob() {
            expect(SPEED_WORKFLOW,).toContain('\n  limits:\n',);
            expect(SPEED_WORKFLOW,).toContain('    runs-on: ubuntu-24.04',);
            expect(SPEED_WORKFLOW,).toContain('        working-directory: package/music-player/desktop-app',);
            expect(SPEED_WORKFLOW,).toContain(
              '        run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
            expect(SPEED_WORKFLOW,).toContain('        working-directory: package/music-player/search-core',);
            expect(SPEED_WORKFLOW,).toContain('--all-features',);
            expect(SPEED_WORKFLOW,).toContain('--no-tests pass',);
          },
        },),
      ],
    },),
  ],
},);
