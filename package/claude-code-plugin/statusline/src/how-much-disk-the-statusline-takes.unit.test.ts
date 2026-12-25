/**
 What one drawing of the statusline does to the drive, and whether it starts a program.

 Claude Code runs the command before every prompt and while it answers, and the person waits for the line.
 A fast drive hides the disk work of a run, so the work is counted and never timed:
 each file the command needs may be opened once and read once, a drawing that changes nothing writes nothing,
 and no program is started.
 The transcript grows with the session, so its bound comes from a control:
 the drawing of a long transcript may read no more of it than the drawing of a short one.

 Linux and `strace` only.

 @module
 */

import {
  describe,
  expect,
  it,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import { countDiskWork, } from '@monochromatic-dev/test-harness-core/ts/count-disk-work-of-a-run.ts';
import {
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  appendFile,
  mkdir,
  realpath,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the setting names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/statusline.mjs', import.meta.url,),);

/**
 Folder of what the build wrote, whose files the command reads to start.
 */
const BUILD_FOLDER = fileURLToPath(new URL('../dist/', import.meta.url,),);

/**
 Rows of the control's transcript, each about half a kilobyte: several times the end of the file the command reads.
 */
const ROWS_OF_THE_CONTROL = 500;

/**
 How many times as long the counted drawing's transcript is as the control's.
 */
const TIMES_AS_LONG = 10;

/**
 Times the sentence of one row is repeated, so that a row is about as long as a short reply.
 */
const SENTENCES_PER_ROW = 8;

/**
 Reads of the transcript the job needs: the one that takes its end.
 */
const PIECES_OF_THE_END = 1;

/**
 Name of the session, which names its transcript and what the command remembers of it.
 */
const SESSION = 'disk-work-session';

await describe({
  name: 'how much disk the statusline takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads each file once, no more of a long transcript than of a short one, and starts no program',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'disk-work-of-the-statusline-', },);
        /**
         Home of the run, under the one name the kernel gives it.
         */
        const home = await realpath(folder.path,);
        /**
         Transcript of the session, a stand-in written by hand to the shape Claude Code writes.
         */
        const transcriptPath = join(
          home,
          `${SESSION}.jsonl`,
        );
        /**
         Settings the command takes the effort level from.
         */
        const settingsPath = join(
          home,
          '.claude',
          'settings.json',
        );
        await mkdir(dirname(settingsPath,),);
        await writeFile(
          settingsPath,
          '{"effortLevel":"high"}\n',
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
          `${row}\n`.repeat(ROWS_OF_THE_CONTROL,),
        );
        /**
         One drawing, as the setting starts it, with the fields the command reads on standard input.
         */
        const drawing = {
          command: process.execPath,
          args: [COMMAND_PATH,],
          input: JSON.stringify({
            session_id: SESSION,
            transcript_path: transcriptPath,
            cwd: home,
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
          },),
          env: {
            HOME: home,
            TMPDIR: home,
            PATH: '/usr/bin:/bin',
          },
          cwd: home,
          folders: [
            home,
            BUILD_FOLDER,
          ],
        };
        // The first drawing of a session remembers its activity word; the ones after it find it.
        await countDiskWork(drawing,);
        /**
         The control: a drawing over the short transcript.
         */
        const control = await countDiskWork(drawing,);
        /**
         Bytes the control read of its transcript.
         */
        const readByTheControl = control.paths
          .get(transcriptPath,)
          ?.bytesRead
          ?? 0;
        // A control that read its whole transcript would set no bound on a longer one.
        expect(readByTheControl,).toBeGreaterThan(0,);
        expect((await stat(transcriptPath,))
          .size,).toBeGreaterThan(readByTheControl,);
        await appendFile(
          transcriptPath,
          `${row}\n`.repeat(ROWS_OF_THE_CONTROL * (TIMES_AS_LONG - 1),),
        );

        /**
         What a drawing may do to one path. Node looks at the files it loads as often as it did in the control.

         @param path - path the drawing touched

         @returns the most allowed

         @example
         ```ts
         await allowed(settingsPath,);
         ```
         */
        async function allowed(path: string,): Promise<WorkAllowed> {
          /**
           Looks the control gave the path.
           */
          const stats = control.paths
            .get(path,)
            ?.stats
            ?? 0;
          if (path === transcriptPath) {
            return {
              opens: 1,
              reads: PIECES_OF_THE_END,
              bytesRead: readByTheControl,
              stats,
            };
          }
          return {
            ...await readingEachFileOnce(path,),
            stats,
          };
        }
        /**
         The counted drawing, over the long transcript.
         */
        const run = await expectDiskWorkOfRunWithin({
          ...drawing,
          what: 'one drawing of the statusline',
          allowed,
          mustOpen: [
            transcriptPath,
            settingsPath,
            join(
              home,
              '.claude',
              'statusline-activity',
              `${SESSION}.txt`,
            ),
            await realpath(COMMAND_PATH,),
          ],
        },);
        // A command that could not read its input would read little and draw nothing.
        expect(run.outputText,).toContain('Changing',);
      },
      timeout: 300_000,
    },),
  ],
},);
