// Checks the order of a copied source inventory.
// What: two names whose case-sensitive codepoint order differs from a case-insensitive collation.
// Why: the inventory feeds the content-addressed image digest, so host locale must not change it.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { inventory } from './source-inventory.ts';

void test('inventory orders names by codepoint on every host locale', async () => {
  const scratch = join(import.meta.dirname, '..', 'target', 'test-scratch');
  mkdirSync(scratch, { recursive: true });
  const root = mkdtempSync(join(scratch, 'inventory-order-'));
  await using _cleanup = {
    [Symbol.dispose](): void {
      rmSync(root, { recursive: true, force: true });
    },
  };
  writeFileSync(join(root, 'Cargo.toml'), 'a');
  writeFileSync(join(root, 'build.rs'), 'b');
  const records = await inventory({ root });
  assert.deepEqual(records.map((record) => record.path), ['Cargo.toml', 'build.rs']);
});
