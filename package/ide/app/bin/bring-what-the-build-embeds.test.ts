/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
import { deepEqual, rejects } from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
import { scratchRoot } from '../../../test-harness/core/src/scratch-root.ts';

const places = (): { readonly root: string; readonly origin: string; readonly cache: string } => {
  const root = mkdtempSync(join(scratchRoot(), 'what-the-build-embeds-'));
  const origin = join(root, 'package');
  const cache = join(root, 'cache');
  mkdirSync(join(origin, 'target'), { recursive: true });
  mkdirSync(cache);
  return { root, origin, cache };
};

void test('an empty cache gets the runtime of the built profile and the licence list, and an old copy is replaced', async () => {
  const { root, origin, cache } = places();
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        rmSync(root, { recursive: true });
  
      }
    };

    mkdirSync(join(origin, 'target/release/runtime/queries'), { recursive: true });
    writeFileSync(join(origin, 'target/release/runtime/manifest.json'), 'first');
    writeFileSync(join(origin, 'target/release/runtime/queries/rust.scm'), 'query');
    writeFileSync(join(origin, 'target/crate-licenses.json'), 'licences');
    await bringWhatTheBuildEmbeds({ origin, cache, profile: 'release' });
    writeFileSync(join(origin, 'target/release/runtime/manifest.json'), 'second');
    await bringWhatTheBuildEmbeds({ origin, cache, profile: 'release' });
    deepEqual(
      ['release/runtime/manifest.json', 'release/runtime/queries/rust.scm', 'crate-licenses.json'].map(path => readFileSync(join(cache, path), 'utf8')),
      ['second', 'query', 'licences'],
    );
  
  }
});

void test('a missing runtime is named together with the tasks that make it', async () => {
  const { root, origin, cache } = places();
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        rmSync(root, { recursive: true });
  
      }
    };

    await rejects(function embedMissing() {
      return bringWhatTheBuildEmbeds({ origin, cache, profile: 'debug' }); 
    }, /debug\/runtime, which is not there\. Run `pants --no-pantsd export-codegen \/\/package\/ide\/app:runtime`/v);
  
  }
});
/* oxlint-enable test-import/require-eventual-artifact */
/* oxlint-enable no-restricted-syntax/no-regex */
