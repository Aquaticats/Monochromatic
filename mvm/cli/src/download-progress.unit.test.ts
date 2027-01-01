/**
 Tests for the image download progress display.

 A failed stream has to stop the progress poller: a self-rescheduling timer left
 running keeps the process alive after the download error is reported, so the
 CLI never exits. The case here starts a child of its own, with the number its
 start answered, and reads whether that child ends after the call rejects.

 No network is reached: the response body is a stand-in stream that fails
 part-way.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdtemp,
  open,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import {
  it,
  LAST_RESORT_MS,
} from './fixture.test-limits.ts';
import { endAtTheLastResort, } from './fixture.wait-with-an-end.ts';

//region Disposable home

/**
 Home directory for this test process and its child; the package is loaded
 after it is set, so every folder it computed lives inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-download-progress-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const { writeWithProgress, } = mvm;

//endregion Disposable home

//region Fixtures

/**
 The stand-in child a case starts: it runs the built download writer against a
 failing response stream, prints its rejection marker, and returns.
 */
const CHILD_PATH = join(
  import.meta.dirname,
  'fixture.download-progress-failing-response.ts',
);

/**
 Marker the child prints once its failing download rejects.
 */
const REJECTED_MARKER = 'writeWithProgress-rejected';

/**
 IPC message the child sends once writeWithProgress has rejected, so the deadline
 below starts at the rejection rather than at the child's spawn: a loaded host
 can spend several seconds starting Node before the child reaches the call.
 */
const REJECTED_MESSAGE_KIND = 'rejected';

/**
 Sentinel for a child that had not ended when its deadline passed, so that a
 case tells it apart from a clean exit.
 */
const STILL_RUNNING = Symbol('the child was still running when its deadline passed',);

//endregion Fixtures

await describe({
  name: writeWithProgress.name,
  concurrency: 1,
  children: [
    it({
      name: 'a failed stream stops the progress poller so the process exits',
      fn: async () => {
        /**
         The folder this case's destination, streams and child output live in,
         removed when the case ends.
         */
        const folder = await mkdtemp(join(
          scratchRoot(),
          'mvm-download-progress-',
        ),);
        /**
         Destination the failing download writes its partial file to.
         */
        const destPath = join(
          folder,
          'image.bin',
        );
        /**
         File the child's standard output and standard error are written to,
         read after the child ends.
         */
        const outputPath = join(
          folder,
          'child-output.txt',
        );
        /**
         Handle the child's streams are pointed at, released when the case ends.
         */
        const output = await open(
          outputPath,
          'a',
        );
        /**
         The child this case started, whose process number its start answered.
         */
        const child = spawn(
          process.execPath,
          [
            CHILD_PATH,
            destPath,
          ],
          { stdio: [
            'ignore',
            output.fd,
            output.fd,
            'ipc',
          ], },
        );
        // Ends the child should it never close.
        endAtTheLastResort({ child, },);
        /**
         How the child ends, captured as a value whether it exits cleanly or
         fails.
         */
        const ended = new Promise<{ readonly kind: 'answered'; } | { readonly kind: 'failed'; }>((resolve,) => {
          child.once('error', () => {
            resolve({ kind: 'failed', },);
          },);
          child.once('close', (code,) => {
            resolve({ kind: code === 0 ? 'answered' : 'failed', },);
          },);
        },);
        /**
         Whether the child reported that writeWithProgress rejected before it
         ended.
         */
        const reportedRejection = new Promise<boolean>((resolve,) => {
          child.on('message', (message: unknown,) => {
            if (((typeof message) === 'object')
              && (message !== null)
              && ('kind' in message)
              && (message.kind === REJECTED_MESSAGE_KIND)) {
              resolve(true,);
            }
          },);
          child.once('close', () => {
            resolve(false,);
          },);
        },);
        await using _leavesNothingBehind = {
          async [Symbol.asyncDispose](): Promise<void> {
            child.kill('SIGKILL',);
            await ended;
            await output.close();
            await rm(
              folder,
              {
                force: true,
                recursive: true,
              },
            );
          },
        };

        if (!(await reportedRejection)) {
          await ended;
          /**
           What the child printed before this case read it.
           */
          const printed = await readFile(
            outputPath,
            'utf8',
          );
          throw new Error(
            `the child ended before writeWithProgress reported its rejection; its output was:\n${printed}`,
          );
        }
        /**
         Takes the last resort's timer away once the child ended.
         */
        const lastResort = new AbortController();
        /**
         How the child ended, or the sentinel when the deadline after the
         rejection passed first.
         */
        const outcome = await Promise.race([
          ended,
          delay(LAST_RESORT_MS, undefined, { signal: lastResort.signal, },)
            .then(function passed(): typeof STILL_RUNNING {
              return STILL_RUNNING;
            },),
        ],);
        // Its timer would otherwise keep this process alive after the case.
        lastResort.abort();
        /**
         What the child printed before this case read it.
         */
        const printed = await readFile(
          outputPath,
          'utf8',
        );
        if (outcome === STILL_RUNNING) {
          throw new Error(
            `the child (pid ${String(child.pid,)}) was still running ${String(LAST_RESORT_MS,)} ms after writeWithProgress rejected, so this case killed it: the progress poller's timer kept the process alive and the CLI would never exit. Its output was:\n${printed}`,
          );
        }
        expect(outcome.kind,).toBe('answered',);
        expect(printed,).toContain(REJECTED_MARKER,);
      },
    },),
  ],
},);
