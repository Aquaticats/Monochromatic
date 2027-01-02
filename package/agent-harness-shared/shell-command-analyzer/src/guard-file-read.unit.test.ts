/**
 Tests for the read one guard makes of a file it judges, and for the bound on it.

 The controls pair a file inside the bound with one past it:
 the first is still judged exactly as before,
 the second is not read at all and the guard says so in its own words.
 A named pipe is the third kind:
 reading it waits for a writer who may never come.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { constants, } from 'node:fs';
import {
  mkdir,
  mkdtemp,
  open,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as waitFor, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  GUARD_FILE_READ_MAX_BYTES,
  literalRmPathFindingsAWriteWouldAdd,
  pastTheGuardReadBoundNote,
  readGuardFileText,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer';

//region Fixtures

/**
 Disposable folder every fixture of this file lives in.
 */
const fixtureRoot = await mkdtemp(join(scratchRoot(), 'guard-file-read-',),);

/**
 Fills a shell script of one exact size whose last line deletes a computed path.
 
 @param totalBytes - size the finished script must hold
 
 @returns a first line, a comment line, and a computed deletion, in that order
 
 @example
 ```ts
 scriptOfExactBytes({ totalBytes: 64, });
 ```
 */
function scriptOfExactBytes({ totalBytes, }: { readonly totalBytes: number; },): string {
  /**
   First line, which asks a shell to read the file.
   */
  const firstLine = '#!/bin/sh\n';
  /**
   Last line, which deletes a path the shell computes.
   */
  const lastLine = 'rm -rf "$d"\n';
  /**
   Bytes the comment line between them must fill.
   */
  const commentBytes = totalBytes - firstLine.length - lastLine.length;
  return [
    firstLine,
    `#${'x'.repeat(commentBytes - 2,)}\n`,
    lastLine,
  ].join('',);
}

/**
 Text of the script that sits exactly at the read bound.
 */
const AT_THE_BOUND_TEXT = scriptOfExactBytes({ totalBytes: GUARD_FILE_READ_MAX_BYTES, },);

/**
 Script whose text fills the read bound exactly.
 */
const AT_THE_BOUND_PATH = join(fixtureRoot, 'at-the-bound.sh',);

/**
 Script one byte past the read bound.
 */
const PAST_THE_BOUND_PATH = join(fixtureRoot, 'past-the-bound.sh',);

/**
 Simpler script well inside the read bound, which a change is judged against as before.
 */
const SMALL_SCRIPT_PATH = join(fixtureRoot, 'small.sh',);

/**
 Text of that small script, which writes its one deletion's path out.
 */
const SMALL_SCRIPT_TEXT = '#!/bin/sh\nrm --recursive /fixture/homedir/temp/agent/scratch\n';

/**
 Path of a file this test never creates.
 */
const MISSING_PATH = join(fixtureRoot, 'missing.sh',);

/**
 Folder read as a file, which no filesystem answers with text.
 */
const FOLDER_PATH = join(fixtureRoot, 'folder',);

/**
 Named pipe nobody writes to, which only systems with `mkfifo` have.
 */
const PIPE_PATH = join(fixtureRoot, 'pipe',);

/**
 How long the pipe's test waits before it says that the read hangs.
 The read of the small script beside it takes about a millisecond.
 */
const READ_HANGS_AFTER_MILLISECONDS = 2_000;

/**
 Answer of the pipe's test when the read still waits.
 */
const STILL_WAITING = 'still waiting for a writer';

if (process.platform !== 'win32')
  execFileSync('mkfifo', [PIPE_PATH,],);
await writeFile(AT_THE_BOUND_PATH, AT_THE_BOUND_TEXT,);
await writeFile(
  PAST_THE_BOUND_PATH,
  scriptOfExactBytes({ totalBytes: GUARD_FILE_READ_MAX_BYTES + 1, },),
);
await writeFile(SMALL_SCRIPT_PATH, SMALL_SCRIPT_TEXT,);
await mkdir(FOLDER_PATH,);

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: readGuardFileText.name,
      children: [
        it({
          name: 'reads a file inside the bound whole',
          fn: async function testSmallFile() {
            const read = await readGuardFileText({ path: SMALL_SCRIPT_PATH, },);
            expect(read,).toEqual({
              outcome: 'read-whole',
              text: SMALL_SCRIPT_TEXT,
            },);
          },
        },),
        it({
          name: 'reads a file of exactly the bound whole',
          fn: async function testFileAtTheBound() {
            const read = await readGuardFileText({ path: AT_THE_BOUND_PATH, },);
            expect(read,).toEqual({
              outcome: 'read-whole',
              text: AT_THE_BOUND_TEXT,
            },);
            expect(AT_THE_BOUND_TEXT.length,).toBe(GUARD_FILE_READ_MAX_BYTES,);
          },
        },),
        it({
          name: 'reads nothing of a file one byte past the bound',
          fn: async function testFilePastTheBound() {
            const read = await readGuardFileText({ path: PAST_THE_BOUND_PATH, },);
            expect(read,).toEqual({
              outcome: 'past-the-read-bound',
              fileBytes: GUARD_FILE_READ_MAX_BYTES + 1,
            },);
          },
        },),
        it({
          name: 'answers that a missing file is missing rather than throwing',
          fn: async function testMissingFile() {
            expect(await readGuardFileText({ path: MISSING_PATH, },),).toEqual({ outcome: 'missing', },);
          },
        },),
        it({
          name: 'answers that a folder it cannot read as text is unreadable rather than throwing',
          fn: async function testUnreadableFile() {
            const read = await readGuardFileText({ path: FOLDER_PATH, },);
            expect(read.outcome,).toBe('unreadable',);
          },
        },),
        it({
          name: 'answers that a pipe is unreadable without waiting for a writer',
          skip: process.platform === 'win32' ? 'Windows has no named pipe in a folder' : false,
          fn: async function testPipe() {
            const reading = readGuardFileText({ path: PIPE_PATH, },);
            const answer = await Promise.race([
              reading,
              waitFor(READ_HANGS_AFTER_MILLISECONDS, STILL_WAITING,),
            ],);
            if (answer === STILL_WAITING) {
              // A writer lets the hanging read end, so that this process can end too.
              await using _writer = await open(PIPE_PATH, constants.O_WRONLY | constants.O_NONBLOCK,);
              await reading;
            }
            expect(answer,).toHaveProperty('outcome', 'unreadable',);
          },
        },),
      ],
    },),
    describe({
      name: pastTheGuardReadBoundNote.name,
      children: [
        it({
          name: 'names the file, its size and the bound in one sentence',
          fn: async function testWords() {
            const note = pastTheGuardReadBoundNote({
              path: PAST_THE_BOUND_PATH,
              fileBytes: GUARD_FILE_READ_MAX_BYTES + 1,
            },);
            expect(note,).toContain(PAST_THE_BOUND_PATH,);
            expect(note,).toContain(String(GUARD_FILE_READ_MAX_BYTES,),);
            expect(note,).toContain(String(GUARD_FILE_READ_MAX_BYTES + 1,),);
            expect(note,).toContain('unjudged',);
          },
        },),
      ],
    },),
    describe({
      name: literalRmPathFindingsAWriteWouldAdd.name,
      children: [
        it({
          name: 'judges a write to a script inside the bound as before',
          fn: async function testWriteToSmallScript() {
            const findings = await literalRmPathFindingsAWriteWouldAdd({
              path: SMALL_SCRIPT_PATH,
              content: '#!/bin/sh\nrm -rf "$d"\n',
            },);
            expect(findings
              .map(function wordOf(finding,): string {
                return finding.word;
              },),)
              .toEqual(['"$d"',],);
          },
        },),
        it({
          name: 'reports no finding for a write to a file past the read bound',
          fn: async function testWriteToFilePastTheBound() {
            const findings = await literalRmPathFindingsAWriteWouldAdd({
              path: PAST_THE_BOUND_PATH,
              content: '#!/bin/sh\nrm -rf "$d"\n',
            },);
            expect(findings,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
