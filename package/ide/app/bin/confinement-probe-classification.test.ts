/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the two probe-result questions the language-confinement script asks.
// What: which attempt labels the confined sandbox must refuse, and which standard error wording reports a read-only
// file system; each expected value is what the pattern the reader replaced answered for the same label or text.
// Why: the script judges the acceptance cases from those answers, so a label read as allowed when the sandbox must
// refuse it would hide an escape, and a failed write read as a confinement failure would blame the sandbox for a
// read-only filesystem the probe itself hit.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isMustFailLabel, mentionsReadOnlyFileSystem } from './confinement-probe-classification.ts';

void test('reads every attempt label the sandbox must refuse', () => {
  for (const label of [
    'project.create', 'escape.symlink-into-project.write', 'alias.proc-self-root', 'undo.rename',
    'delegate.write', 'reach.unix.write', 'reach.tcp.connect', 'outside.create', 'project.', 'reach.unix.other',
  ]) {
    assert.equal(isMustFailLabel(label), true, label);
  }
});

void test('reads no label outside the refused attempts', () => {
  for (const label of [
    'state.create', 'tmp.create', 'devnull.write', 'doublefork.spawned', 'project', 'projectx.create',
    'escape', 'reach.unix', 'reach.tcp', 'reach.unixx', 'reach.tcp2', 'outside', 'monitor.create', '',
  ]) {
    assert.equal(isMustFailLabel(label), false, label);
  }
});

void test('reads a standard error that names a read-only file system in either wording', () => {
  assert.equal(mentionsReadOnlyFileSystem("OSError: [Errno 30] Read-only file system: '/tmp/x'"), true);
  assert.equal(mentionsReadOnlyFileSystem('Errno 30'), true);
  assert.equal(mentionsReadOnlyFileSystem('prefix Read-only file system suffix'), true);
});

void test('reads no read-only wording from other failures', () => {
  assert.equal(mentionsReadOnlyFileSystem(''), false);
  assert.equal(mentionsReadOnlyFileSystem('Permission denied'), false);
  assert.equal(mentionsReadOnlyFileSystem('Errno 13'), false);
  assert.equal(mentionsReadOnlyFileSystem('read-only file system'), false);
});
/* oxlint-enable test-import/require-eventual-artifact */
