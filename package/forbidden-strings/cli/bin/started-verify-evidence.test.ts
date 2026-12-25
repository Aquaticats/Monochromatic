// Starts `forbidden-strings-verify-evidence` as its Pants task does, over evidence folders written here.
// What: the command compares each snapshot's recorded digests with the files of a disposable copy of the repository.
// Why: a person reads its line per evidence folder and the reconciliation file it writes, so both are read here.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { test } from 'node:test';
import {
  COMPILED_INPUTS,
  makeRepositoryCopy,
  SCANNER,
  startIn,
  writeInto,
  writeStandIns,
} from './repository-copy-for-started-command-tests.ts';

/** Exit status Cargo ends with when a test fails. */
const TESTS_FAILED = 101;

/** Digest as the manifests record it. */
function digestOf(content: string): string {
  return createHash('sha256').update(content).digest('hex');
}

/** The sources a snapshot of the copy as it is records, the harness files it leaves out of the comparison included. */
function sourcesAsTheyAre(): readonly { readonly path: string; readonly sha256: string }[] {
  return [
    ...Object.entries(COMPILED_INPUTS).map(function recorded([path, content]) {
      return { path, sha256: digestOf(content) };
    }),
    { path: `${SCANNER}/BUILD`, sha256: digestOf('another task file') },
    { path: `${SCANNER}/bin/test-container.ts`, sha256: digestOf('another harness') },
  ];
}

/** Write one evidence folder with its manifest and the status it ended with. */
async function writeEvidence({
  folder,
  sources,
  status,
}: {
  readonly folder: string;
  readonly sources: readonly object[];
  readonly status: number;
}): Promise<void> {
  await writeInto({
    path: join(folder, 'manifest.json'),
    content: JSON.stringify({ sources, image: 'sha256:stand-in-image', sourceSha256: 'stand-in', command: ['cargo'] }),
  });
  await writeInto({ path: join(folder, 'exit.json'), content: JSON.stringify({ status, signal: null }) });
}

void test('each snapshot is compared with the files as they are now, and the result is written for a person', async () => {
  await using copy = await makeRepositoryCopy('verify-evidence');
  const programs = join(copy.root, 'programs');
  await writeStandIns({ folder: programs, record: join(copy.root, 'asked.jsonl'), bodies: {} });
  const verification = join(copy.root, SCANNER, 'target/verification');
  // The command lists the fuzz sidecar's evidence folder too, and needs it to be there.
  await mkdir(join(copy.root, `${SCANNER}.fuzz`, 'target/verification'), { recursive: true });
  await writeEvidence({ folder: join(verification, 'test-current'), sources: sourcesAsTheyAre(), status: 0 });
  const changed = `${SCANNER}/src/lib.rs`;
  const added = `${SCANNER}/data/sample.txt`;
  await writeEvidence({
    folder: join(verification, 'test-older'),
    sources: sourcesAsTheyAre()
      .filter(function wasThere(source) {
        return source.path !== added;
      })
      .map(function asItWas(source) {
        return source.path === changed ? { path: changed, sha256: digestOf('// before') } : source;
      }),
    status: TESTS_FAILED,
  });
  await writeInto({ path: join(verification, 'test-without-manifest/setup-failure.txt'), content: 'stand-in' });

  const { status, stdout, stderr } = await startIn({
    repository: copy.root,
    script: 'bin/verify-evidence.ts',
    args: [],
    programs,
  });

  assert.equal(status, 0, stderr);
  assert.equal(stderr, '');
  const lines = stdout.split('\n').filter(function holdsText(line) {
    return line !== '';
  });
  assert.equal(lines.length, 3, stdout);
  assert.ok(lines.includes('test-current: 0 compiled-input differences; 0'), stdout);
  assert.ok(lines.includes(`test-older: 2 compiled-input differences; ${TESTS_FAILED}`), stdout);
  assert.ok(lines.some(function namesTheUnreadable(line) {
    return line.startsWith(`No readable manifest in ${join(verification, 'test-without-manifest')}: `);
  }), stdout);

  const reconciliation = JSON.parse(await readFile(join(verification, 'reconciliation.json'), 'utf8')) as readonly {
    readonly directory: string;
    readonly differences: readonly object[];
  }[];
  const older = reconciliation.find(function isOlder(record) {
    return record.directory === join(verification, 'test-older');
  });
  assert.deepEqual(older?.differences, [
    { path: changed, tested: digestOf('// before'), current: digestOf(COMPILED_INPUTS[changed] ?? '') },
    { path: added, current: digestOf(COMPILED_INPUTS[added] ?? ''), addedAfterSnapshot: true },
  ]);
  assert.deepEqual(
    JSON.parse(await readFile(join(verification, 'guard-input-comparisons.json'), 'utf8')),
    [],
  );
});
