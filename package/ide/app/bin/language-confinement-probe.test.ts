// Checks of the /proc/self/status field reader the confinement probe prints its security fields through.
// What: which line of the status text a field name reads, and which lines it must not read.
// Why: the probe document records NoNewPrivs, Seccomp and CapEff for each confined process, so a reader that takes
// another field or misses a field reports a confinement answer the process never had; each expected value is what the
// multiline `^<name>:\\s*(.*)$` pattern the reader replaced returned for the same status text.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { test } from 'node:test';

const require = createRequire(import.meta.url);
const { statusField } = require('./language-confinement-probe.cjs') as {
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors the untyped CommonJS probe's statusField, which returns null when no line names the field.
  statusField: (status: string, name: string) => string | null;
};

// The fields /proc/self/status prints around the three the probe records, as the kernel writes them.
const status = [
  'Name:\tmonochromatic-ide',
  'Umask:\t0022',
  'State:\tR (running)',
  'NoNewPrivs:\t0',
  'Seccomp:\t2',
  'Seccomp_filters:\t1',
  'CapEff:\t0000000000000000',
  '',
].join('\n');

void test('reads each field the probe prints', () => {
  assert.equal(statusField(status, 'NoNewPrivs'), '0');
  assert.equal(statusField(status, 'Seccomp'), '2');
  assert.equal(statusField(status, 'CapEff'), '0000000000000000');
});

void test('reads no value from a field the status text does not name', () => {
  assert.equal(statusField(status, 'CapBnd'), null);
  assert.equal(statusField(status, 'NoNewPrivs_filters'), null);
  assert.equal(statusField(status, ''), null);
});

void test('reads a field only at a line start, not a name inside another line', () => {
  assert.equal(statusField('Note: Seccomp: 2\n', 'Seccomp'), null);
  assert.equal(statusField('Seccomp:\t2', 'Seccomp'), '2');
  assert.equal(statusField('Seccomp_filters:\t1\n', 'Seccomp'), null);
});

void test('skips whitespace after the colon, across a newline too', () => {
  assert.equal(statusField('NoNewPrivs:   \t0\n', 'NoNewPrivs'), '0');
  assert.equal(statusField('NoNewPrivs:\n', 'NoNewPrivs'), '');
  assert.equal(statusField('CapEff:   \nnext line\n', 'CapEff'), 'next line');
});

void test('reads a line start after each line terminator the anchored pattern reaches', () => {
  for (const terminator of ['\n', '\r', '\u2028', '\u2029']) {
    assert.equal(statusField(`Name:\tx${  terminator  }Seccomp:\t2${  terminator}`, 'Seccomp'), '2', JSON.stringify(terminator));
  }
});
