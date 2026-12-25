/**
 How fast the built statusline command draws its line, started as the `statusLine` setting starts it:
 `node` with the built file, the session's state as JSON on standard input.

 Claude Code runs it again and again while it works, and a long session's transcript is many megabytes,
 so the transcript here is large: a command that read all of it, and not only its end, would show.

 @module
 */

import {
  describe,
  expect,
  expectWithinTimesOfControl,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { timeAProgramRun, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run.ts';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the setting names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/statusline.mjs', import.meta.url,),);

/**
 Rows of the transcript, each about half a kilobyte: over twenty megabytes, as a long session's transcript is.
 A command that read the whole of it took 2.4 times at a third of this size, too little to tell from noise.
 */
const TRANSCRIPT_ROWS = 48_000;

/**
 Times the sentence of one row is repeated, so that a row is about as long as a short reply.
 */
const SENTENCES_PER_ROW = 8;

/**
 A program that reads its standard input to the end and writes one line: the floor any such command written for Node pays.
 */
const DOING_NOTHING = 'process.stdin.on(\'data\', () => {}); process.stdin.on(\'end\', () => { process.stdout.write(\'line\'); });';

/**
 Most the command's fastest run may take, as a multiple of a program that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average 55 to 90 on 30 threads): 1.75 to 2.20
 over fifteen runs of five turns each, twelve of this file alone and three through this package's test task.
 With the built command changed to read the whole transcript, this one read 4.26 times.
 */
const MOST_TIMES_DOING_NOTHING = 3.5;

await describe({
  name: 'how fast the statusline is drawn',
  concurrency: 1,
  children: [
    it({
      name: `draws its line within ${String(MOST_TIMES_DOING_NOTHING,)} times a program that does nothing`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-statusline-', },);
        /**
         Transcript of the session, a stand-in written by hand to the shape Claude Code writes.
         */
        const transcriptPath = join(
          folder.path,
          'speed-session.jsonl',
        );
        /**
         One row of an assistant's reply.
         */
        const row = JSON.stringify({
          type: 'assistant',
          message: {
            role: 'assistant',
            content: [
              {
                type: 'text',
                text: 'I am checking the build output before changing anything. '.repeat(SENTENCES_PER_ROW,),
              },
            ],
          },
        },);
        await writeFile(
          transcriptPath,
          `${row}\n`.repeat(TRANSCRIPT_ROWS,),
        );
        /**
         What Claude Code writes on standard input, a stand-in with the fields the command reads.
         */
        const input = JSON.stringify({
          session_id: 'speed-session',
          transcript_path: transcriptPath,
          cwd: folder.path,
          model: { id: 'claude-opus-4-1', display_name: 'Opus', },
          context_window: {
            used_percentage: 20,
            context_window_size: 200_000,
            current_usage: {
              input_tokens: 10,
              cache_creation_input_tokens: 0,
              cache_read_input_tokens: 4_000,
              output_tokens: 10,
            },
          },
          rate_limits: {
            five_hour: {
              used_percentage: 30,
              resets_at: 1_800_000_000,
            },
          },
          effort: { level: 'high', },
        },);
        /**
         One run of a command, started as the setting starts it.

         @param args - what Node is given

         @returns the finished run

         @example
         ```ts
         await run([COMMAND_PATH,],);
         ```
         */
        async function run(args: readonly string[],) {
          return await timeAProgramRun({
            command: process.execPath,
            args,
            input,
            env: {
              HOME: folder.path,
              TMPDIR: folder.path,
              PATH: '/usr/bin:/bin',
            },
            cwd: folder.path,
          },);
        }
        // A command that could not read its input would be quick and draw nothing: the line shows it read the transcript.
        expect((await run([COMMAND_PATH,],)).outputText,).toContain('Changing',);
        await expectWithinTimesOfControl({
          what: 'the statusline command',
          mostTimes: MOST_TIMES_DOING_NOTHING,
          subject: async function drawOnce() {
            return (await run([COMMAND_PATH,],)).elapsedMs;
          },
          control: async function doNothingOnce() {
            return (await run([
              '--eval',
              DOING_NOTHING,
            ],)).elapsedMs;
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
