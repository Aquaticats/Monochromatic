// Checks that a copied tool's recorded digest describes the copied bytes.
// What: the source executable is replaced while the copy runs, after the first read of it.
// Why: a snapshot that records bytes its image does not hold misrepresents the image content.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import fsp from 'node:fs/promises';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { syncBuiltinESMExports } from 'node:module';
import { join } from 'node:path';
import { test } from 'node:test';

void test('copyTool records the digest of the copied context file', async () => {
  const scratch = join(import.meta.dirname, '..', 'target', 'test-scratch');
  mkdirSync(scratch, { recursive: true });
  const root = mkdtempSync(join(scratch, 'copy-tool-race-'));
  const cargoHome = join(root, 'cargo-home');
  const bin = join(cargoHome, 'bin');
  const context = join(root, 'context');
  mkdirSync(bin, { recursive: true });
  mkdirSync(context, { recursive: true });
  const executable = join(bin, 'demo');
  writeFileSync(executable, 'FIRST-BYTES');
  const previousCargoHome = process.env.CARGO_HOME;
  const originalReadFile = fsp.readFile;
  let replaced = false;
  process.env.CARGO_HOME = cargoHome;
  fsp.readFile = (async (...args: Parameters<typeof fsp.readFile>) => {
    const bytes = await originalReadFile(...args);
    const [path] = args;
    if (replaced) return bytes;
    if (path === executable) {
      replaced = true;
      writeFileSync(executable, 'SECOND-BYTES');
    }
    return bytes;
  }) as typeof fsp.readFile;
  syncBuiltinESMExports();
  await using _cleanup = {
    [Symbol.dispose](): void {
      fsp.readFile = originalReadFile;
      syncBuiltinESMExports();
      if (previousCargoHome === undefined) delete process.env.CARGO_HOME;
      else process.env.CARGO_HOME = previousCargoHome;
      rmSync(root, { recursive: true, force: true });
    },
  };
  const { copyTool } = await import('./snapshot-host-tools.ts');
  const copied = await copyTool({ context, tool: 'demo' });
  const imageBytes = readFileSync(join(context, 'demo'));
  assert.equal(copied.record, createHash('sha256').update(imageBytes).digest('hex'));
});
