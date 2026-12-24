/**
 Tests for what a storage that cannot be tried leaves behind. The shell lines run in this computer's `sh`; the guest's
 program and kernel log are made-up stand-ins.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  failureReport,
  guestRunLine,
  KERNEL_LINES,
} from './storage-failure.ts';

/* oxlint-disable typescript/strict-void-return -- node:util.promisify accepts execFile although execFile also returns a ChildProcess; only the promise is used */
/**
 {@link execFile} giving a promise.
 */
const execFileAsync = promisify(execFile,);
/* oxlint-enable typescript/strict-void-return */

/**
 Runs a shell line that is meant to fail and gives what was thrown.
 */
async function thrownBy(line: string,): Promise<unknown> {
  try {
    await execFileAsync(
      'sh',
      [
        '-c',
        line,
      ],
    );
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error(`the line did not fail: ${line}`,);
}

await describe({
  name: '',
  children: [
    describe({
      name: guestRunLine.name,
      children: [
        it({
          name: 'says the exit status of a program that printed nothing',
          fn: async ({ expect, }) => {
            const report = await failureReport({
              error: await thrownBy(guestRunLine({
                program: 'sh -c "exit 7"',
                name: 'smb-distant',
              },),),
              readKernel: async () => '',
            },);
            expect(report,).toContain('exited with status 7',);
          },
        },),
      ],
    },),
    describe({
      name: failureReport.name,
      children: [
        it({
          name: 'holds the end of both outputs of the guest program, not their beginnings',
          fn: async ({ expect, }) => {
            const report = await failureReport({
              error: await thrownBy(
                // The words are put together by the shell, so the command's own text holds none of them.
                'say() { echo "$1-$2"; }; say first out; seq 1000; say last out; '
                  + '{ say first said; seq 1000; say last said; } >&2; exit 1',
              ),
              readKernel: async () => '',
            },);
            expect(report,).toContain('last-out',);
            expect(report,).toContain('last-said',);
            expect(report,).not
              .toContain('first-out',);
            expect(report,).not
              .toContain('first-said',);
          },
        },),
        it({
          name: 'holds the guest kernel messages about the mount',
          fn: async ({ expect, }) => {
            const report = await failureReport({
              error: new Error('Command failed: mvm exec',),
              readKernel: async () => (await execFileAsync(
                'sh',
                [
                  '-c',
                  `dmesg() { echo 'CIFS: VFS: mount error -112'; seq 1000; }; ${KERNEL_LINES}`,
                ],
              )).stdout,
            },);
            expect(report,).toContain('CIFS: VFS: mount error -112',);
          },
        },),
        it({
          name: 'says why the kernel log could not be read and keeps the rest',
          fn: async ({ expect, }) => {
            const report = await failureReport({
              error: new Error('Command failed: mvm exec',),
              readKernel: async () => {
                throw new Error('the guest agent is silent',);
              },
            },);
            expect(report,).toContain('Command failed: mvm exec',);
            expect(report,).toContain('the guest agent is silent',);
          },
        },),
      ],
    },),
  ],
},);
