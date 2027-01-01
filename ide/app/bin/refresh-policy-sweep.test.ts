/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// The safety-sweep declaration of a policy source, against the shipped source's own text and the shapes a
// replacement has to leave alone.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  NO_SAFETY_SWEEP,
  safetySweepDeclaration
} from './refresh-policy-sweep.ts';

// The line src/refresh_policy.rs carries at the time of writing, with the lines around it.
const shipped = [
  '/// every directory,',
  '///  so each directory is reread once per pass instead of once per interval.',
  'pub const SAFETY_SWEEP: Duration = Duration::from_secs(1);',
  '',
  '/// A notified item is not reread sooner than this after its previous read started.',
].join('\n');

void test('reads the declaration and its seconds from the shipped source', () => {
  const declaration = safetySweepDeclaration(shipped);
  assert.deepEqual(declaration, { text: 'pub const SAFETY_SWEEP: Duration = Duration::from_secs(1);', seconds: 1 });
});

void test('reads a longer interval as one whole number', () => {
  const longer = safetySweepDeclaration('pub const SAFETY_SWEEP: Duration = Duration::from_secs(120);');
  if (longer === NO_SAFETY_SWEEP) throw new Error('expected a safety sweep declaration');
  assert.equal(longer.seconds, 120);
});

void test('reports the declaration text a replacement rewrites, and only that text', () => {
  const declaration = safetySweepDeclaration(shipped);
  if (declaration === NO_SAFETY_SWEEP) throw new Error('expected the shipped declaration');
  assert.equal(declaration.text, 'pub const SAFETY_SWEEP: Duration = Duration::from_secs(1);');
  const rewritten = shipped.replace(declaration.text, 'REWRITTEN');
  assert.equal(rewritten.includes('pub const SAFETY_SWEEP'), false, rewritten);
  assert.equal(rewritten.includes('/// every directory,'), true, rewritten);
});

void test('reads nothing from a source that declares no sweep interval', () => {
  assert.equal(safetySweepDeclaration(''), NO_SAFETY_SWEEP);
  assert.equal(safetySweepDeclaration('pub const SWEEP: Duration = Duration::from_secs(1);'), NO_SAFETY_SWEEP);
});

void test('reads nothing from a declaration without seconds', () => {
  assert.equal(safetySweepDeclaration('pub const SAFETY_SWEEP: Duration = Duration::from_secs();'), NO_SAFETY_SWEEP);
});

void test('reads the next complete declaration when an earlier one stops before its closing text', () => {
  const source = [
    'pub const SAFETY_SWEEP: Duration = Duration::from_secs(10x);',
    'pub const SAFETY_SWEEP: Duration = Duration::from_secs(2);',
  ].join('\n');
  assert.deepEqual(safetySweepDeclaration(source), { text: 'pub const SAFETY_SWEEP: Duration = Duration::from_secs(2);', seconds: 2 });
});

void test('keeps a comment that spells the declaration out of the answer', () => {
  const source = '/// const SAFETY_SWEEP_MS = 1_000;\npub const SAFETY_SWEEP: Duration = Duration::from_secs(3);';
  const declaration = safetySweepDeclaration(source);
  if (declaration === NO_SAFETY_SWEEP) throw new Error('expected a safety sweep declaration');
  assert.equal(declaration.seconds, 3);
});
/* oxlint-enable test-import/require-eventual-artifact */
