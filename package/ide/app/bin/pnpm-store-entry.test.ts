// The newest TypeScript store entry the confinement check copies its fixture compiler from.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { newestStoreEntry } from './pnpm-store-entry.ts';

test('a final release beats its beta when both are in the store', () => {
  assert.equal(
    newestStoreEntry({
      names: ['typescript@7.1.0-beta', 'typescript@7.1.0', 'typescript@7.0.2'],
      prefix: 'typescript@7',
    }),
    'typescript@7.1.0',
  );
});

test('a two-digit patch beats a one-digit patch', () => {
  assert.equal(
    newestStoreEntry({
      names: ['typescript@7.0.10', 'typescript@7.0.2'],
      prefix: 'typescript@7',
    }),
    'typescript@7.0.10',
  );
});

test('prerelease identifiers order by their rules and peer suffixes do not decide', () => {
  assert.equal(
    newestStoreEntry({
      names: ['typescript@7.1.0-beta.2_peer', 'typescript@7.1.0-beta.10_peer', 'typescript@7.1.0-alpha_peer'],
      prefix: 'typescript@7',
    }),
    'typescript@7.1.0-beta.10_peer',
  );
});

test('scoped store names and nonmatching names are handled by the prefix', () => {
  assert.equal(
    newestStoreEntry({
      names: ['@typescript+typescript-linux-x64@7.0.2', '@typescript+typescript-linux-x64@7.1.0-beta', 'typescript@7.9.0'],
      prefix: '@typescript+typescript-linux-x64@7',
    }),
    '@typescript+typescript-linux-x64@7.1.0-beta',
  );
  assert.equal(newestStoreEntry({ names: ['typescript@6.0.3', 'lock.yaml'], prefix: 'typescript@7' }), undefined);
});
