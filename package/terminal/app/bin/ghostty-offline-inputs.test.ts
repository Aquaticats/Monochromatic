// Controls of the pure rules in ghostty-offline-inputs.ts, run by `pants --no-pantsd export-codegen //package/terminal/app:test.bin`.

/* oxlint-disable test-import/require-eventual-artifact -- package/terminal/app builds Rust binaries and runs its bin TypeScript as source under Node, so no JavaScript artifact exists to import; see doc/planning/oxlint-test-import-eventual-artifact.md, section "Packages that ship source". */

import assert from 'node:assert/strict';
import { readFileSync, } from 'node:fs';
import { test, } from 'node:test';
import {
  missingInputs,
  parseManifest,
  pinnedGhosttyCommit,
  readyMarkerIsCurrent,
  readyMarkerFor,
  sha256Of,
  verifyArchive,
} from './ghostty-offline-inputs.ts';

const commit = '0123456789abcdef0123456789abcdef01234567';
const digest = 'a'.repeat(64,);
const entry = {
  name: 'one',
  source: 'https://example.invalid/one.tar.gz',
  archive: 'https://example.invalid/one.tar.gz',
  sha256: digest,
  zigHash: 'one-0.1.0-abc',
};

function manifestWith(changes: Readonly<Record<string, unknown>>,): string {
  return JSON.stringify({
    ghosttyRepository: 'https://example.invalid/g.git',
    ghosttyCommit: commit,
    packages: [entry,],
    ...changes,
  },);
}

function messageIncludesAll({ texts, }: { readonly texts: readonly string[]; },): (error: unknown,) => boolean {
  return function messageContainsAll(error: unknown,): boolean {
    return (Error.isError(error,)) && texts.every(function contains(text: string,): boolean {
      return error.message.includes(text,);
    },);
  };
}

await test('the checked-in manifest passes every rule', function checkedInManifestPasses(): void {
  const manifest = parseManifest(readFileSync(new URL('../ghostty-offline-inputs.json', import.meta.url,), 'utf8',),);
  assert.ok(manifest.packages.length > 0,);
},);

await test('a manifest with an https repository, a full commit and checksummed packages is accepted', function validManifestAccepted(): void {
  assert.equal(parseManifest(manifestWith({},),).packages[0]?.name, 'one',);
},);

await test('a package without a checksum is refused', function packageWithoutChecksumRefused(): void {
  assert.throws(
    function parsesPackageWithoutChecksum(): unknown {
      return parseManifest(manifestWith({ packages: [{ ...entry, sha256: undefined, },], },),);
    },
    messageIncludesAll({ texts: ['never fetched',], },),
  );
  assert.throws(
    function parsesPackageWithBadChecksum(): unknown {
      return parseManifest(manifestWith({ packages: [{ ...entry, sha256: 'ABC', },], },),);
    },
    messageIncludesAll({ texts: ['sha256',], },),
  );
},);

await test('a plain http archive is refused', function plainHttpArchiveRefused(): void {
  assert.throws(
    function parsesHttpArchive(): unknown {
      return parseManifest(manifestWith({
        packages: [{ ...entry, archive: 'http://example.invalid/one.tar.gz', },],
      },),);
    },
    messageIncludesAll({ texts: ['https',], },),
  );
},);

await test('a movable Ghostty name is refused', function movableGhosttyNameRefused(): void {
  assert.throws(
    function parsesMovableCommit(): unknown {
      return parseManifest(manifestWith({ ghosttyCommit: 'main', },),);
    },
    messageIncludesAll({ texts: ['full 40-digit commit',], },),
  );
},);

await test('a zig hash that is a path is refused', function zigHashPathRefused(): void {
  for (const zigHash of ['../escape', 'a/b', '.hidden', '',]) {
    assert.throws(
      function parsesBadZigHash(): unknown {
        return parseManifest(manifestWith({ packages: [{ ...entry, zigHash, },], },),);
      },
      messageIncludesAll({ texts: ['zigHash',], },),
    );
  }
},);

await test('two packages with one zig hash are refused', function duplicateZigHashRefused(): void {
  assert.throws(
    function parsesDuplicateZigHash(): unknown {
      return parseManifest(manifestWith({ packages: [entry, { ...entry, name: 'two', },], },),);
    },
    messageIncludesAll({ texts: ['twice',], },),
  );
},);

await test('the pinned commit is read from the crate build script', function pinnedCommitRead(): void {
  assert.equal(pinnedGhosttyCommit(`const GHOSTTY_COMMIT: &str = "${commit}";`,), commit,);
  assert.throws(
    function readsMissingPin(): string {
      return pinnedGhosttyCommit('const OTHER: &str = "x";',);
    },
    messageIncludesAll({ texts: ['no longer declares',], },),
  );
},);

await test('an archive that matches its pin passes and a changed archive is refused with both digests', function archivePinChecked(): void {
  const bytes = new TextEncoder().encode('archive',);
  const pinned = { ...entry, sha256: sha256Of(bytes,), };
  verifyArchive({ bytes, pinned, },);
  const otherBytes = new TextEncoder().encode('other',);
  assert.throws(
    function verifiesOtherArchive(): void {
      verifyArchive({ bytes: otherBytes, pinned, },);
    },
    messageIncludesAll({ texts: [pinned.sha256, sha256Of(otherBytes,),], },),
  );
},);

await test('the ready marker changes with the manifest text', function readyMarkerChanges(): void {
  assert.notEqual(readyMarkerFor('a',), readyMarkerFor('b',),);
  assert.equal(readyMarkerFor('a',), readyMarkerFor('a',),);
},);

await test('the ready marker counts only when it holds the current pins', function readyMarkerCountsOnlyForCurrentPins(): void {
  const expectedMarkerText = readyMarkerFor('a',);
  assert.equal(readyMarkerIsCurrent({ markerText: expectedMarkerText, expectedMarkerText, },), true,);
  assert.equal(readyMarkerIsCurrent({ expectedMarkerText, },), false,);
  assert.equal(readyMarkerIsCurrent({ markerText: readyMarkerFor('b',), expectedMarkerText, },), false,);
},);

// The defect of issue 6271: a marker left behind by a fetch whose source tree was then removed (a fresh worktree
// that kept the gitignored marker) must not pass as current, because libghostty-vt-sys asserts build.zig inside
// GHOSTTY_SOURCE_DIR and the build stops.
await test('a matching marker over a missing Ghostty source tree is not current', function missingSourceTreeIsNotCurrent(): void {
  const manifest = parseManifest(manifestWith({},),);
  const packageDirectory = `packages/${entry.zigHash}`;
  const present = new Set([packageDirectory,],);
  function isPresent(relativePath: string,): boolean {
    return present.has(relativePath,);
  }
  assert.deepEqual(missingInputs({ manifest, isPresent, },), ['source/build.zig',],);
  present.add('source/build.zig',);
  assert.deepEqual(missingInputs({ manifest, isPresent, },), [],);
  present.delete(packageDirectory,);
  assert.deepEqual(missingInputs({ manifest, isPresent, },), [packageDirectory,],);
},);
