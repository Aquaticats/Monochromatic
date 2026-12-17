/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the version line the bundle check reads from a lone copy of the executable.
// What: whether a program's whole output opens with the application's name and a three-part release number.
// Why: a copy alone in its own folder reporting its version is how a bundle check proves it starts and knows what it
// is, so another program's answer or a shortened number must not pass for it.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { namesApplicationVersion } from './application-version-line.ts';

void test('reads the version line the build prints', () => {
  assert.equal(namesApplicationVersion('monochromatic-ide 0.1.0\n'), true);
  assert.equal(namesApplicationVersion('monochromatic-ide 1.2.3'), true);
  assert.equal(namesApplicationVersion('monochromatic-ide 10.20.30\n'), true);
});

void test('reads a line whose last part is followed by more text', () => {
  assert.equal(namesApplicationVersion('monochromatic-ide 1.2.3-beta.1\n'), true);
  assert.equal(namesApplicationVersion('monochromatic-ide 1.2.3 (commit 0123abc)\n'), true);
});

void test('reads no version line from another program', () => {
  assert.equal(namesApplicationVersion(''), false);
  assert.equal(namesApplicationVersion('monochromatic 1.2.3\n'), false);
  assert.equal(namesApplicationVersion('Monochromatic-ide 1.2.3\n'), false);
  assert.equal(namesApplicationVersion('monochromatic-ide\n'), false);
  assert.equal(namesApplicationVersion('ide 1.2.3\n'), false);
});

void test('reads no version line from a number with a part missing or empty', () => {
  assert.equal(namesApplicationVersion('monochromatic-ide 1.2\n'), false);
  assert.equal(namesApplicationVersion('monochromatic-ide 1\n'), false);
  assert.equal(namesApplicationVersion('monochromatic-ide 1.2.\n'), false);
  assert.equal(namesApplicationVersion('monochromatic-ide .1.2\n'), false);
  assert.equal(namesApplicationVersion('monochromatic-ide 1..2\n'), false);
  assert.equal(namesApplicationVersion('monochromatic-ide 1.2.x\n'), false);
});

void test('reads no version line when the number does not open the output', () => {
  assert.equal(namesApplicationVersion(' warning: something\nmonochromatic-ide 1.2.3\n'), false);
  assert.equal(namesApplicationVersion('\nmonochromatic-ide 1.2.3\n'), false);
  assert.equal(namesApplicationVersion(' monochromatic-ide 1.2.3\n'), false);
});

void test('reads no version line from digits of another script', () => {
  assert.equal(namesApplicationVersion('monochromatic-ide \u0661.\u0662.\u0663\n'), false);
  assert.equal(namesApplicationVersion('monochromatic-ide 1.\uFF12.3\n'), false);
});
/* oxlint-enable test-import/require-eventual-artifact */
