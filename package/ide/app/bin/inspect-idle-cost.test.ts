/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks that the idle-cost script runs its measurement loop and fails when no sample is accepted.
// What: a child Node process loads the real script with stand-ins only for the setup, probes and session modules that
// need a desktop and a build; the sample loop, result writer and summary stay real.
// Why: the script once imported only the record shapes and never loaded the loop, so it exited green with accepted=0.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';
import { scratchRoot } from '../../../test-harness/core/src/scratch-root.ts';

const script = join(import.meta.dirname, 'inspect-idle-cost.ts');

function isResultsFile(value: unknown): value is { readonly results: readonly unknown[] } {
  return ((typeof value) === 'object') && (value !== null) && ('results' in value)
    && Array.isArray(value.results);
}

function preloadSource({
  artifact,
  live,
  marker,
  reject
}: {
  readonly artifact: string;
  readonly live: string;
  readonly marker: string;
  readonly reject: boolean;
}): string {
  const setupSource = [
    'export const VALUE_3 = 3;',
    'export const VALUE_5 = 5;',
    'export const MILLISECONDS_PER_SECOND = 1000;',
    `export const artifact = ${JSON.stringify(artifact)};`,
    "export const profile = 'debug';",
    'export const runs = 1;',
    'export const seconds = 0.01;',
    `export const variants = [{ sweep: 10, binary: ${JSON.stringify(join(artifact, 'unused-ide'))} }];`,
    'export const folderCounts = [1];'
  ].join('\n');
  const probesSource = [
    'let ticks = 100;',
    'let reads = 100;',
    'export async function cpuTicks() {',
    '  const value = ticks;',
    '  ticks += 100;',
    '  return value;',
    '}',
    'export async function io() {',
    '  const value = reads;',
    '  reads += 100;',
    '  return { syscr: value, rchar: value * 10 };',
    '}',
    'export async function pressure() {',
    '  return { some: 0, full: 0 };',
    '}',
    'export function stampOf(line) {',
    "  return Date.parse(line.slice(0, 23) + 'Z');",
    '}',
    'export function differences(values) {',
    '  return values.slice(1).map(function difference(value, index) {',
    '    return value - values[index];',
    '  });',
    '}',
    'export async function inotifyWatches() {',
    '  return 42;',
    '}',
    'export function round({ value, digits }) {',
    '  return Number(value.toFixed(digits));',
    '}',
    'export const ticksPerSecond = 100;'
  ].join('\n');
  const sessionSource = [
    "import { appendFileSync, writeFileSync } from 'node:fs';",
    "import { join } from 'node:path';",
    `export const live = ${JSON.stringify(live)};`,
    'export async function session({ tag, measure }) {',
    `  appendFileSync(${JSON.stringify(marker)}, tag + '\\n');`,
    "  if (tag.endsWith('-strace')) return { value: {}, forced_close: false };",
    `  const logPath = join(${JSON.stringify(artifact)}, 'ide-' + tag + '.log');`,
    "  writeFileSync(logPath, '');",
    "  const pending = measure('1', logPath);",
    '  await new Promise(function wait(resolve) {',
    '    setTimeout(resolve, 2);',
    '  });',
    `  appendFileSync(logPath, new Date().toISOString() + ' ide_app::debug started the safety reread\\n');`,
    '  const value = await pending;',
    `  if (${String(reject)}) {`,
    "    return { value: { ...value, rejected: 'the stand-in rejected this sample' }, forced_close: false };",
    '  }',
    '  return { value, forced_close: false };',
    '}'
  ].join('\n');
  return [
    "import { registerHooks } from 'node:module';",
    `const sources = new Map([['stub:setup', ${JSON.stringify(setupSource)}], ['stub:probes', ${JSON.stringify(probesSource)}], ['stub:session', ${JSON.stringify(sessionSource)}]]);`,
    'registerHooks({',
    '  resolve(specifier, context, nextResolve) {',
    "    if (specifier === './inspect-idle-cost.setup.ts') return { url: 'stub:setup', shortCircuit: true };",
    "    if (specifier === './inspect-idle-cost.fixtures-and-probes.ts') return { url: 'stub:probes', shortCircuit: true };",
    "    if (specifier === './inspect-idle-cost.session-and-wait.ts') return { url: 'stub:session', shortCircuit: true };",
    '    return nextResolve(specifier, context);',
    '  },',
    '  load(url, context, nextLoad) {',
    "    if (sources.has(url)) return { format: 'module', source: sources.get(url), shortCircuit: true };",
    '    return nextLoad(url, context);',
    '  },',
    '});'
  ].join('\n');
}

function fixture(reject: boolean): {
  readonly root: string;
  readonly artifact: string;
  readonly live: string;
  readonly marker: string;
  readonly preload: string;
} {
  const root = mkdtempSync(join(scratchRoot(), 'idle-cost-'));
  const artifact = join(root, 'artifact');
  mkdirSync(artifact);
  const live = join(root, 'live');
  const marker = join(root, 'session-calls.txt');
  const preload = join(root, 'stand-in-session-preload.mjs');
  writeFileSync(preload, preloadSource({
    artifact,
    live,
    marker,
    reject
  }));
  return {
    root,
    artifact,
    live,
    marker,
    preload
  };
}

function runScript(preload: string) {
  const run = spawnSync(process.execPath, ['--import', pathToFileURL(preload).href, script], {
    encoding: 'utf8'
  });
  if (run.error !== undefined) throw new Error(`the idle-cost script could not run: ${run.error.message}`);
  return run;
}

void test('runs the measurement part and ends green when a sample is accepted', () => {
  const used = fixture(false);
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        rmSync(used.root, { recursive: true, force: true });

      }
    };
    const run = runScript(used.preload);
    assert.equal(run.status, 0, run.stderr);
    assert.ok(run.stdout.includes('SUMMARY folders=1 sweep=10s accepted=1 rejected=0'), run.stdout);
    assert.ok(run.stdout.includes('inotify_watches=42/42/42'), run.stdout);
    assert.ok(!run.stdout.includes('=none'), run.stdout);
    const tags = readFileSync(used.marker, 'utf8').trim().split('\n');
    assert.ok(tags.includes('10s-1-run1'), `the measurement loop called no session: ${tags.join(', ')}`);
    const saved: unknown = JSON.parse(readFileSync(join(used.artifact, 'results.json'), 'utf8'));
    if (!isResultsFile(saved)) throw new Error('results.json carries no results list');
    assert.equal(saved.results.length, 2);
  }
});

void test('ends red and names the unmeasured settings when no sample is accepted', () => {
  const used = fixture(true);
  {
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        rmSync(used.root, { recursive: true, force: true });

      }
    };
    const run = runScript(used.preload);
    assert.equal(run.status, 1);
    assert.ok(run.stderr.includes('No accepted idle-cost sample for folders=1 sweep=10s'), run.stderr);
    assert.ok(run.stdout.includes('SUMMARY folders=1 sweep=10s accepted=0 rejected=4'), run.stdout);
  }
});
/* oxlint-enable test-import/require-eventual-artifact */
