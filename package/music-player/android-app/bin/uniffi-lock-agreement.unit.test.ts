/**
 Guards every lock file that names a UniFFI crate against disagreeing on the Git revision.

 The generated Kotlin and the generated Rust scaffolding call each other by name, so one lock file moving the
 `uniffi`, `uniffi-bindgen-kotlin-jni` or `uniffi-bindgen-kotlin-jni-runtime` package to another commit breaks
 the app even when every other package still matches.
 */
import assert from 'node:assert/strict';
import { execFileSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import test, { afterEach, } from 'node:test';

/**
 Where this file says how many tests it ran, under the symbol the preload of the unit test runner reads
 (`package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts`), which fails a file that says nothing.
 This file uses Node's own test runner instead of the harness because its CI job installs no packages.
 */
const TESTS_RUN_OUTSIDE_THE_HARNESS: unique symbol = Symbol.for(
  'number of tests a script ran with no shared harness, read as it exits',
);

/**
 `globalThis` with the count the preload reads.
 */
const registry = globalThis as typeof globalThis & { [TESTS_RUN_OUTSIDE_THE_HARNESS]?: number; };

afterEach(function countTheTest() {
  registry[TESTS_RUN_OUTSIDE_THE_HARNESS] = (registry[TESTS_RUN_OUTSIDE_THE_HARNESS] ?? 0) + 1;
},);

/**
 Repository root, four folders above `bin`.
 */
const REPOSITORY_ROOT = join(import.meta.dirname, '../../../..',);

/**
 The three crates that must stay on one commit.
 */
const UNIFFI_PACKAGES = [
  'uniffi',
  'uniffi-bindgen-kotlin-jni',
  'uniffi-bindgen-kotlin-jni-runtime',
] as const;

/**
 Every lock file Git tracks that names a UniFFI package, asked of Git and not listed by hand: a package that began to use
 UniFFI stayed at another commit because a list did not know it.

 @returns repository-relative paths
 */
function lockFiles(): readonly string[] {
  return execFileSync(
    'git',
    [
      'grep',
      '--files-with-matches',
      '--fixed-strings',
      'name = "uniffi',
      '--',
      '*Cargo.lock',
    ],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
    },
  )
    .split('\n',)
    .filter(function isPath(line,) {
      return line !== '';
    },);
}

/**
 The exact commit each UniFFI crate is pinned to in `rust-catalog.toml`.
 */
function catalogRevisions(): Map<string, string> {
  const catalog = readFileSync(join(REPOSITORY_ROOT, 'rust-catalog.toml',), 'utf8',);
  const revisions = new Map<string, string>();
  for (const packageName of UNIFFI_PACKAGES) {
    const line = new RegExp(`^${packageName} = \\{ git = "[^"]+", rev = "([0-9a-f]+)"`, 'mu',).exec(catalog,);
    assert.ok(line?.[1], `rust-catalog.toml must pin ${packageName} with a rev`,);
    revisions.set(packageName, line[1],);
  }
  const distinct = new Set(revisions.values(),);
  assert.equal(distinct.size, 1, 'rust-catalog.toml must pin all three UniFFI entries to one commit',);
  return revisions;
}

/**
 The Git revision of each UniFFI crate in one lock file.
 */
function lockRevisions(lockText: string,): Map<string, string> {
  const revisions = new Map<string, string>();
  for (const match of lockText.matchAll(/^name = "([^"]+)"\nversion = "[^"]+"\nsource = "([^"]+)"/gmu,)) {
    const [, packageName, source] = match;
    if (!UNIFFI_PACKAGES.includes(packageName as typeof UNIFFI_PACKAGES[number],)) {
      continue;
    }
    const rev = /[?&]rev=([0-9a-f]+)/u.exec(source,)?.[1];
    assert.ok(rev, `${packageName} must come from a Git source with a rev; got ${source}`,);
    revisions.set(packageName as string, rev,);
  }
  return revisions;
}

test('every Cargo.lock names the same UniFFI commit as rust-catalog.toml', () => {
  const catalog = catalogRevisions();
  const found = lockFiles();
  assert.ok(
    found.includes('package/music-player/android-app/rust/Cargo.lock',),
    `the search for lock files must find the app's own; it found ${JSON.stringify(found,)}`,
  );
  for (const lockFile of found) {
    const revisions = lockRevisions(readFileSync(join(REPOSITORY_ROOT, lockFile,), 'utf8',),);
    assert.ok(revisions.size > 0, `${lockFile} must name at least one UniFFI package`,);
    for (const [packageName, revision] of revisions) {
      assert.equal(
        revision,
        catalog.get(packageName,),
        `${lockFile} must lock ${packageName} at the commit rust-catalog.toml names`,
      );
    }
  }
});
