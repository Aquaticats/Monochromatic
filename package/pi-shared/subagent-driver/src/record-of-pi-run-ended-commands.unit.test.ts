/**
 What the record of a run keeps of a command its driver ended: the summary lists it and the feed records it.

 Every file here is a test's own under the harness's scratch root.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type EndedCommand,
  MASKING_NOTHING,
  type RunSummary,
  startRecordOfPiRun,
} from '../dist/final/node/index.mjs';

/**
 The ended command the record is given in these tests.
 */
const ENDED: EndedCommand = {
  tool: 'bash',
  toolCallId: 'call-1',
  command: 'sleep 3600',
  rootPid: 4_866_667,
  openMilliseconds: 900_000,
  idleMilliseconds: 900_000,
  limitMilliseconds: 900_000,
};

/**
 A folder this test owns, removed when its scope ends.

 @returns its path
 */
async function makeFolder(): Promise<{ readonly path: string; readonly [Symbol.asyncDispose]: () => Promise<void> }> {
  /**
   The folder's path.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-record-ended-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'RecordOfPiRun.noteEndedCommand',
      children: [
        it({
          name: 'lists an ended command in the summary and records it on the feed',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The feed the record writes.
             */
            const feedFile = join(folder.path, 'feed.jsonl',);
            /**
             The record of the run.
             */
            const record = startRecordOfPiRun({
              feedFile,
              mask: MASKING_NOTHING,
            },);
            record.noteEndedCommand(ENDED,);
            await record.close();
            /**
             What the summary carries.
             */
            const summary: RunSummary = record.summarize({
              endReason: 'idle',
              piExit: {},
              piHasExited: true,
              sessionStats: null,
            },);
            expect(summary.endedCommands,).toEqual([ENDED,],);
            /**
             The feed's lines.
             */
            const lines = (await readFile(feedFile, 'utf8',)).trim()
              .split('\n',)
              .map(function parse(line,) {
                return JSON.parse(line,) as Record<string, unknown>;
              },);
            expect(lines.find((line,) => line.kind === 'ended-command',),).toMatchObject({
              tool: 'bash',
              toolCallId: 'call-1',
              command: 'sleep 3600',
            },);
          },
        },),
        it({
          name: 'leaves the field out of a run that ended no command',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The record of a run that ended no command.
             */
            const record = startRecordOfPiRun({
              feedFile: join(folder.path, 'feed.jsonl',),
              mask: MASKING_NOTHING,
            },);
            await record.close();
            /**
             What the summary carries.
             */
            const summary: RunSummary = record.summarize({
              endReason: 'idle',
              piExit: {},
              piHasExited: true,
              sessionStats: null,
            },);
            expect('endedCommands' in summary,).toBe(false,);
          },
        },),
      ],
    }),
  ],
},);
