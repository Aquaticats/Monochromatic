/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the two log records the language-reap-rate measurement reads.
// What: the test executable path cargo names in its build stderr, and the leftover child list a failed test run
// prints; each expected value is what the pattern the reader replaced answered for the same text.
// Why: the measurement runs the executable cargo names and classifies each failed run by the children it reports, so
// a missed executable stops the measurement and a missed child list counts a reaping failure as another kind.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  cargoLanguageTestExecutable,
  NO_EXECUTABLE,
  NO_LEFTOVER_CHILDREN,
  reportedLeftoverChildren
} from './language-reap-records.ts';

void test('reads the executable cargo names for the language test binary', () => {
  const stderr = '   Compiling ide-app v0.1.0\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.0s\n  Executable tests/language.rs (target/debug/deps/language-abc123)\n';
  assert.equal(cargoLanguageTestExecutable(stderr), 'target/debug/deps/language-abc123');
});

void test('reads the first language executable and ignores another target', () => {
  const stderr = 'Executable tests/other.rs (target/debug/deps/other-fff)\nExecutable tests/language.rs (target/debug/deps/language-01af)\nExecutable tests/language.rs (target/debug/deps/language-beef)\n';
  assert.equal(cargoLanguageTestExecutable(stderr), 'target/debug/deps/language-01af');
});

void test('reads an executable line that stands inside other build output', () => {
  assert.equal(cargoLanguageTestExecutable('note: Executable tests/language.rs (target/debug/deps/language-ff) more'), 'target/debug/deps/language-ff');
});

void test('reads no executable from a line of another shape', () => {
  assert.equal(cargoLanguageTestExecutable(''), NO_EXECUTABLE);
  assert.equal(cargoLanguageTestExecutable('Executable tests/language.rs (target/debug/deps/language-ABC)\n'), NO_EXECUTABLE);
  assert.equal(cargoLanguageTestExecutable('Executable tests/language.rs (target/debug/deps/language-abC)\n'), NO_EXECUTABLE);
  assert.equal(cargoLanguageTestExecutable('Executable tests/language.rs (target/debug/deps/language-ab)\n'), 'target/debug/deps/language-ab');
  assert.equal(cargoLanguageTestExecutable('Executable tests/language.rs (target/debug/deps/language-)\n'), NO_EXECUTABLE);
  assert.equal(cargoLanguageTestExecutable('Executable tests/language.rs (target/debug/deps/language-ab\n'), NO_EXECUTABLE);
  assert.equal(cargoLanguageTestExecutable('Executable tests/language.rs (target/release/deps/language-ab)\n'), NO_EXECUTABLE);
  assert.equal(cargoLanguageTestExecutable('Executable tests/language.rs target/debug/deps/language-ab\n'), NO_EXECUTABLE);
});

void test('reads the leftover child list from either wording a failed run prints', () => {
  const first = "child processes remain after the worker was dropped: ['123' state 'Z', '456' state 'R']";
  const second = "child process was left when the drop returned: ['123' state 'Z']";
  assert.equal(reportedLeftoverChildren(first), "'123' state 'Z', '456' state 'R'");
  assert.equal(reportedLeftoverChildren(second), "'123' state 'Z'");
});

void test('reads the first list and up to the last bracket on its line', () => {
  const log = 'note: child process was left when the drop returned: [a] b] tail\nchild process was left when the drop returned: [later]\n';
  assert.equal(reportedLeftoverChildren(log), 'a] b');
  assert.equal(reportedLeftoverChildren('prefix child process was left when the drop returned: ['), NO_LEFTOVER_CHILDREN);
  assert.equal(reportedLeftoverChildren('child process was left when the drop returned: []'), '');
});

void test('reads a list only when a bracket closes it on the same line', () => {
  assert.equal(reportedLeftoverChildren('child processes remain after the worker was dropped: [a\nb]'), NO_LEFTOVER_CHILDREN);
  assert.equal(reportedLeftoverChildren('child processes remain after the worker was dropped: [a\rb]'), NO_LEFTOVER_CHILDREN);
  assert.equal(reportedLeftoverChildren('child processes remain after the worker was dropped: [a\u2028b]'), NO_LEFTOVER_CHILDREN);
  assert.equal(reportedLeftoverChildren('child processes remain after the worker was dropped: [a\u2029b]'), NO_LEFTOVER_CHILDREN);
});

void test('reads no list from a log that reports none', () => {
  assert.equal(reportedLeftoverChildren(''), NO_LEFTOVER_CHILDREN);
  assert.equal(reportedLeftoverChildren('all good'), NO_LEFTOVER_CHILDREN);
  assert.equal(reportedLeftoverChildren('child process was not left'), NO_LEFTOVER_CHILDREN);
  assert.equal(reportedLeftoverChildren('child process remained: [a]'), NO_LEFTOVER_CHILDREN);
});
/* oxlint-enable test-import/require-eventual-artifact */
