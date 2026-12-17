/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// The columns of one `strace --summary-only` row, against the rows a real strace run prints.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isPrintedDecimal, isPrintedWholeNumber, reportedColumns } from './strace-summary.ts';

// A row of `strace --follow-forks --summary-only` output: percent of time, seconds, microseconds per call, calls,
// errors, and the system call's name.
const row = '% time     seconds  usecs/call     calls    errors syscall';
const call = ' 65.42    0.000123           4       123           openat';

void test('reads the columns of a summary header row and of a call row', () => {
  assert.deepEqual(reportedColumns(row), ['%', 'time', 'seconds', 'usecs/call', 'calls', 'errors', 'syscall']);
  assert.deepEqual(reportedColumns(call), ['65.42', '0.000123', '4', '123', 'openat']);
});

void test('reads no empty column between columns several characters apart, or around the row', () => {
  assert.deepEqual(reportedColumns('   a \t\t b   c  '), ['a', 'b', 'c']);
  assert.deepEqual(reportedColumns('a\u00A0b'), ['a', 'b']);
});

void test('reads no columns from a row that holds only whitespace', () => {
  // A pattern split answers this row with one empty word; the caller asks for at least five columns, so neither
  // answer reaches its counters.
  assert.deepEqual(reportedColumns(''), []);
  assert.deepEqual(reportedColumns(' \t '), []);
});

void test('keeps a column that holds a character whitespace never separates', () => {
  assert.deepEqual(reportedColumns('a/b.c-d_e'), ['a/b.c-d_e']);
});

void test('accepts the seconds column of a real summary row, and a run of digits and points', () => {
  for (const column of ['0.000123', '0.000144', '12', '.5', '5.', '..', '0']) assert.equal(isPrintedDecimal(column), true, JSON.stringify(column));
});

void test('rejects a column that holds anything but digits and points, and an empty one', () => {
  for (const column of ['', ' ', '-1', '1,2', '1e3', '1 2', '0x1', '\u0667', '1.2\t']) assert.equal(isPrintedDecimal(column), false, JSON.stringify(column));
});

void test('accepts the calls column of a real summary row, and any run of digits', () => {
  for (const column of ['123', '19', '0', '007']) assert.equal(isPrintedWholeNumber(column), true, JSON.stringify(column));
});

void test('rejects a column a call count cannot hold, and an empty one', () => {
  for (const column of ['', ' ', '1.5', '-1', '1 2', '1a', '\u0667']) assert.equal(isPrintedWholeNumber(column), false, JSON.stringify(column));
});
/* oxlint-enable test-import/require-eventual-artifact */
