/**
 Verify that preview and consumption work for a directory larger than a client's open-file budget.
 Only the disposable child process receives the limit.
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  completedChildren,
  spawnFiles,
  type ClaudeChild,
} from '../dist/final/node/index.mjs';

//region One disposable process with a smaller descriptor budget

// The reproduction opened 22 descriptors before the scan. This limit admitted four reports,
// but an unbounded scan delivered only 27 of the 96 records on this host.
const OPEN_FILES = 48;
const CHILDREN = OPEN_FILES * 2;
const PARENT_SESSION_ID = 'file-limit-parent';
const CHILD_MODE = '--check-child-report-descriptors';
const runProgram = promisify(execFile,);

/**
 Inspect and consume the real records in the disposable working directory.
 */
async function exerciseDelivery(): Promise<void> {
  const directory = process.cwd();
  await Array.fromAsync([false, true,], async function checkReports(consume,) {
    const reports = await completedChildren({ directory, parentSessionId: PARENT_SESSION_ID, consume, },);
    if (typeof reports !== 'string')
      throw new Error('No child result reached the parent.',);
    for (let index = 0; index < CHILDREN; index += 1) {
      if (!reports.includes(`result[${index}]`,))
        throw new Error(`Missing child ${index} when consume was ${String(consume,)}.`,);
    }
  },);
}

//endregion

//region Test driver

if (process.argv.includes(CHILD_MODE,))
  await exerciseDelivery();
else if (process.platform === 'linux') {
  await describe({
    name: 'child reports under a descriptor limit',
    children: [
      it({
        name: 'reads every result before moving each stopped child to reported exactly once',
        fn: async () => {
          await using fixture = await mkdtempDisposable(join(scratchRoot(), 'bounded-child-reports-',),);
          const directory = join(fixture.path, 'records',);
          await mkdir(directory,);
          const records = Array.from({ length: CHILDREN, }, function makeRecord(
            _value,
            index,
          ): ClaudeChild {
            return {
              spawnId: `child-${index}`,
              parentSessionId: PARENT_SESSION_ID,
              sessionId: `session-${index}`,
              status: 'stopped',
              lastMessage: `result[${index}]`,
              transcriptPath: 'disposable',
            };
          },);
          await Array.fromAsync(records, async function writeRecord(record,) {
            const { active, } = spawnFiles({ directory, spawnId: record.spawnId, },);
            await writeFile(active, JSON.stringify(record,),);
          },);
          const { stderr, } = await runProgram(
            'prlimit',
            [
              `--nofile=${OPEN_FILES}:${OPEN_FILES}`,
              process.execPath,
              fileURLToPath(import.meta.url,),
              CHILD_MODE,
            ],
            {
              cwd: directory,
              env: { HOME: fixture.path, TMPDIR: fixture.path, XDG_RUNTIME_DIR: fixture.path, },
            },
          );
          expect(stderr,).toBe('',);
          const expected = records.map(function reportedName(record,) {
            return `${record.spawnId}.reported`;
          },);
          expect((await readdir(directory,)).toSorted(),).toEqual(expected.toSorted(),);
        },
      },),
    ],
  },);
}

//endregion
