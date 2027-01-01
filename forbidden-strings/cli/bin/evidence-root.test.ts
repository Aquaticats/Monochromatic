// Checks the evidence root that snapshots write and verify-evidence reads.
// What: importing the snapshot module from another working directory still names the package's target directory.
// Why: a working-directory anchor writes evidence where the script-anchored verifier never looks.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';

void test('the evidence root is anchored to the script and not the working directory', async () => {
  const scratch = join(import.meta.dirname, '..', 'target', 'test-scratch');
  mkdirSync(scratch, { recursive: true });
  const other = mkdtempSync(join(scratch, 'evidence-root-cwd-'));
  const moduleUrl = pathToFileURL(resolve(import.meta.dirname, 'container-snapshot.ts')).href;
  await using _cleanup = {
    [Symbol.dispose](): void {
      rmSync(other, { recursive: true, force: true });
    },
  };
  const result = spawnSync(
    process.execPath,
    [
      '--input-type=module-typescript',
      '-e',
      `const { evidenceRoot } = await import(${JSON.stringify(moduleUrl)}); console.log(evidenceRoot);`,
    ],
    { cwd: other, encoding: 'utf8' },
  );
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.trim(), resolve(import.meta.dirname, '..', 'target', 'verification'));
});
