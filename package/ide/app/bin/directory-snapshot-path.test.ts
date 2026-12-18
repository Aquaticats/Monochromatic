/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// The directory a log line reports having listed, against the lines the IDE's refresh log carries.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  listedDirectoryPath,
  NO_DIRECTORY_PATH
} from './directory-snapshot-path.ts';

// The line the IDE prints for every directory it reads, as the idle-cost measurement collects it.
const listed = (path: string): string => `2026-10-20T10:00:00.123456Z DEBUG ide_app::refresh: read directory snapshot path=${  path  } folders=12 files=96 entries=108`;

void test('reads the directory a listing line names', () => {
  assert.equal(listedDirectoryPath(listed('/home/user/temp/agent/ide-idle-cost-x/project/folder-001')), '/home/user/temp/agent/ide-idle-cost-x/project/folder-001');
});

void test('reads nothing from a line that names no directory', () => {
  assert.equal(listedDirectoryPath('2026-10-20T10:00:00.123456Z DEBUG ide_app::refresh: started the safety reread'), NO_DIRECTORY_PATH);
  assert.equal(listedDirectoryPath(''), NO_DIRECTORY_PATH);
});

void test('reads nothing when the field names no path', () => {
  assert.equal(listedDirectoryPath('read directory snapshot path= folders=12'), NO_DIRECTORY_PATH);
  assert.equal(listedDirectoryPath('read directory snapshot path='), NO_DIRECTORY_PATH);
});

void test('reads the path up to the first character whitespace names', () => {
  const endings = ['\t', '\n', '\r', ' ', '\u00A0', '\u2028', '\u3000', '\uFEFF'];
  for (const ending of endings) {
    assert.equal(listedDirectoryPath(`read directory snapshot path=/a/b${  ending  }folders=1`), '/a/b', JSON.stringify(ending));
  }
});

void test('reads the path from the next field when an earlier one names none', () => {
  assert.equal(listedDirectoryPath('read directory snapshot path= path=/a/b folders=1'), '/a/b');
});

void test('reads a path that ends the line, and one that follows text without a space', () => {
  assert.equal(listedDirectoryPath('read directory snapshot xpath=/a/b'), '/a/b');
  assert.equal(listedDirectoryPath('read directory snapshot path=/a/b'), '/a/b');
});
/* oxlint-enable test-import/require-eventual-artifact */
