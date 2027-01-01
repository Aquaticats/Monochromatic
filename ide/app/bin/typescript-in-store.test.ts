/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the store reading a disposable TypeScript project copies its compiler from.
// What: a global virtual store holding the requested version beside another, one missing the requested version, and one holding no compiler.
// Why: the workspace's store is a shared tree whose folders carry the version and a content hash, so the reading follows
//      the store's own shape instead of a layout or a version written into the check.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { typescriptCompilerInStore, typescriptInStore } from './typescript-in-store.ts';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';

// The message the reading fails with, so the check reads the words instead of matching a pattern.
const saidBy = async (read: () => Promise<unknown>): Promise<string> => {
  try {
    await read();
  } catch (error) {
    return caughtValueText(error);
  }
  return '';
};

// A content hash as the store spells it.
const hash = 'da4002b0e9981a3f05febc4eae4beb82b74f85298f866c971b5a0a02bde414d8';

// A disposable store below the private agent scratch root, holding one folder per name and version, removed with the test.
const storeHolding = (entries: { name: string; version: string }[]): string => {
  const root = join(homedir(), 'temp', 'agent');
  mkdirSync(root, { recursive: true });
  const store = mkdtempSync(join(root, 'ide-typescript-store-'));
  for (const { name, version } of entries) {
    // The store keeps an unscoped package below its own `@` folder and a scoped one below its scope.
    const holder = name.startsWith('@') ? name : join('@', name);
    mkdirSync(join(store, holder, version, hash, 'node_modules', name), { recursive: true });
  }
  return store;
};

void test(
  'the compiler and its platform binary are read from the folders the store holds',
  async () => {
    // The pair the workspace installs, as its store names them; the version and hash are the store's, not this check's.
    const store = storeHolding([
      { name: 'tsrs', version: '7.0.2' },
      { name: 'tsrs', version: '7.1.0' },
      { name: '@tsrs/linux-x64-gnu', version: '7.1.0' },
      { name: 'typescript-eslint', version: '8.0.0' },
    ]);
    {
      using _finallyCleanup = {
        [Symbol.dispose](): void {

          rmSync(store, { recursive: true, force: true });
    
        }
      };

      assert.deepEqual(await typescriptInStore({ store, version: '7.1.0' }), {
        compiler: join(store, '@', 'tsrs', '7.1.0', hash, 'node_modules', 'tsrs'),
        platformBinary: join(store, '@tsrs', 'linux-x64-gnu', '7.1.0', hash, 'node_modules', '@tsrs', 'linux-x64-gnu'),
      });
    
    }
  }
);

void test(
  'the TypeScript compiler and its platform binary are read from the folders the store holds',
  async () => {
    const store = storeHolding([
      { name: 'typescript', version: '7.0.2' },
      { name: 'typescript', version: '7.1.2' },
      { name: '@typescript/typescript-linux-x64', version: '7.1.2' },
      { name: 'typescript-eslint', version: '8.0.0' },
    ]);
    {
      using _finallyCleanup = {
        [Symbol.dispose](): void {

          rmSync(store, { recursive: true, force: true });
    
        }
      };

      assert.deepEqual(await typescriptCompilerInStore({ store, version: '7.1.2' }), {
        compiler: join(store, '@', 'typescript', '7.1.2', hash, 'node_modules', 'typescript'),
        platformBinary: join(store, '@typescript', 'typescript-linux-x64', '7.1.2', hash, 'node_modules', '@typescript', 'typescript-linux-x64'),
      });
    
    }
  }
);

void test(
  'a store without the requested version names the versions it holds',
  async () => {
    const store = storeHolding([
      { name: 'tsrs', version: '7.0.2' },
      { name: 'tsrs', version: '7.1.0' },
      { name: '@tsrs/linux-x64-gnu', version: '7.1.0' },
    ]);
    {
      using _finallyCleanup = {
        [Symbol.dispose](): void {

          rmSync(store, { recursive: true, force: true });
    
        }
      };

      const message = await saidBy(function readCompiler() {
        return typescriptInStore({ store, version: '7.2.0' }); 
      });
      assert.ok(message.includes('holds no version 7.2.0 of tsrs'), 'the missing version is named');
      assert.ok(message.includes('7.0.2, 7.1.0'), 'the held versions are named');
    
    }
  }
);

void test(
  'a store without the compiler is an error that names the store',
  async () => {
    const store = storeHolding([{ name: 'typescript-eslint', version: '8.0.0' }]);
    {
      using _finallyCleanup = {
        [Symbol.dispose](): void {

          rmSync(store, { recursive: true, force: true });
    
        }
      };

      assert.ok((await saidBy(function readCompiler() {
        return typescriptInStore({ store, version: '7.1.0' }); 
      })).includes('holds no versions of tsrs'), 'the error names what the store lacks');
    
    }
  }
);

void test('the inspection scripts read the compiler through the store helper instead of a pinned path', () => {
  const scripts = ['inspect-language.ts', 'inspect-language-lifecycle.ts', 'inspect-server-watches.ts', 'inspect-language-confinement.ts'];
  for (const script of scripts) {
    const text = readFileSync(join(import.meta.dirname, script), 'utf8');
    assert.ok(!text.includes('typescript@7.'), `${script} names a pinned TypeScript version`);
    assert.ok(!text.includes('node_modules/.pnpm'), `${script} reads the per-project store layout`);
    assert.ok(text.includes('typescriptInStore'), `${script} does not use the store reading`);
  }
});
/* oxlint-enable test-import/require-eventual-artifact */
