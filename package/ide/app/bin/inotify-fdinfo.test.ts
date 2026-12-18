/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// The watch count of one inotify descriptor, against the fdinfo text the kernel prints for it.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { inotifyWatchCount, inotifyWatchInodes } from './inotify-fdinfo.ts';

// One line per watch, as /proc/<pid>/fdinfo/<fd> of an inotify descriptor holds it.
const watchLine = (watch: number): string => `inotify wd:${  watch.toString(16)  } ino:1a2b3c sdev:fd obj:monochromatic_ide\tmask:3ce owned:0`;

void test('counts one watch per line the descriptor reports', () => {
  const fdinfo = ['pos:\t0', watchLine(1), watchLine(2), watchLine(3), ''].join('\n');
  assert.equal(inotifyWatchCount({ fdinfo }), 3);
});

void test('counts nothing in a descriptor that holds no watch', () => {
  assert.equal(inotifyWatchCount({ fdinfo: '' }), 0);
  assert.equal(inotifyWatchCount({ fdinfo: 'pos:\t0\nflags:\t02\nino:\t4d2\n' }), 0);
});

void test('counts only a watch line that starts the line', () => {
  assert.equal(inotifyWatchCount({ fdinfo: 'x inotify wd:1\n  inotify wd:2\n' }), 0);
  assert.equal(inotifyWatchCount({ fdinfo: 'x inotify wd:1\ninotify wd:2\n' }), 1);
});

void test('counts a watch line after each line terminator a line start reaches', () => {
  // A bare carriage return, a line separator, and a paragraph separator each start a line for the pattern this
  // read replaced, and none of them is a newline.
  for (const terminator of ['\n', '\r', '\u2028', '\u2029']) {
    assert.equal(inotifyWatchCount({ fdinfo: watchLine(1) + terminator + watchLine(2) }), 2, JSON.stringify(terminator));
  }
});

void test('counts a watch line the text ends with, without a final line terminator', () => {
  assert.equal(inotifyWatchCount({ fdinfo: watchLine(1) }), 1);
  assert.equal(inotifyWatchCount({ fdinfo: `pos:\t0\n${  watchLine(7)}` }), 1);
  assert.equal(inotifyWatchCount({ fdinfo: `pos:\t0\n${  watchLine(7)  }\n` }), 1);
});

void test('reads the inode of every watch line and stops at the hex run the kernel prints', () => {
  const fdinfo = ['pos:\t0', watchLine(1), watchLine(2), ''].join('\n');
  assert.deepEqual(inotifyWatchInodes({ fdinfo }), [0x1A_2B_3C, 0x1A_2B_3C]);
  // The pattern read the maximal run of lowercase hexadecimal digits, so an upper-case or non-hex character ends it.
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'inotify wd:1 ino:1a2B sdev:fd\n' }), [0x1_A2]);
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'inotify wd:1 ino:abcxyz\n' }), [0xA_BC]);
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'inotify wd:1 ino: sdev:fd\n' }), []);
});

void test('reads no inode from a line that is not the watch shape', () => {
  assert.deepEqual(inotifyWatchInodes({ fdinfo: '' }), []);
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'pos:\t0\nflags:\t02\n' }), []);
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'x inotify wd:1 ino:ab\n  inotify wd:2 ino:cd\n' }), []);
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'inotify wd: ino:ab\n' }), []);
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'inotify wd:1 x ino:ab\n' }), []);
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'inotify wd:1  ino:ab\n' }), []);
  assert.deepEqual(inotifyWatchInodes({ fdinfo: 'inotify wd:1 ino:ab inotify wd:2 ino:cd\n' }), [0xAB]);
});

void test('reads a watch line after each line terminator a line start reaches', () => {
  for (const terminator of ['\n', '\r', '\u2028', '\u2029']) {
    assert.deepEqual(inotifyWatchInodes({ fdinfo: `inotify wd:1 ino:ab${  terminator  }inotify wd:2 ino:cd` }), [0xAB, 0xCD], JSON.stringify(terminator));
  }
});
/* oxlint-enable test-import/require-eventual-artifact */
