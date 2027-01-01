/**
 The PowerShell that answers for a finished sandbox task, run in a real
 PowerShell on files of this computer: it waits for a status that is still
 being written, and a file it cannot remove does not change the answer. No
 Windows computer is reached.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdtempDisposable,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  TASK_STATUS_PREFIX,
  TASK_STDERR_PREFIX,
  TASK_STDOUT_PREFIX,
  taskAnswerScript,
} from '../../../dist/final/node/index.mjs';

/**
 Exit status the stand-in task reports.
 */
const TASK_STATUS = '7';

/**
 Milliseconds the status file stands empty in the case about a late status:
 longer than one look takes, far shorter than all looks together.
 */
const EMPTY_STATUS_MS = 700;

/**
 Bytes of the task's standard output, none of them text.
 */
const OUTPUT_BYTES = Buffer.from([
  0,
  255,
  13,
  10,
  128,
],);

/**
 Mode of a folder nothing can be removed from.
 */
const NOTHING_CAN_GO = 0o500;

/**
 Mode that lets the folder go again after the case.
 */
const OWNER_ONLY = 0o700;

/**
 Starts the answer script on the files of one folder.

 @param folder - folder holding the task's files

 @returns the exit status as text and the lines it printed
 */
async function answerOf(folder: string,): Promise<{ readonly lines: readonly string[]; readonly status: string }> {
  /**
   Script the Windows computer would run.
   */
  const script = taskAnswerScript({
    keepsIdentity: false,
    paths: {
      identityPath: join(folder, 'identity.json',),
      statusPath: join(folder, 'status.txt',),
      stderrPath: join(folder, 'err.txt',),
      stdoutPath: join(folder, 'out.txt',),
    },
    scriptPath: join(folder, 'task.ps1',),
  },);
  /**
   PowerShell of this computer running it.
   */
  const child = spawn(
    'pwsh',
    [
      '-NoProfile',
      '-NonInteractive',
      '-EncodedCommand',
      Buffer.from(script, 'utf16le',).toString('base64',),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   What it printed, read while it runs.
   */
  const [printed,] = await Promise.all([
    text(child.stdout,),
    once(child, 'close',),
  ],);
  return {
    lines: printed.split('\n',).filter(line => line !== '',),
    status: String(child.exitCode,),
  };
}

/**
 Writes the files a finished task leaves, its status apart.

 @param folder - folder for the files
 */
async function writeTaskFiles(folder: string,): Promise<void> {
  await Promise.all([
    writeFile(join(folder, 'out.txt',), OUTPUT_BYTES,),
    writeFile(join(folder, 'err.txt',), 'words\n',),
    writeFile(join(folder, 'identity.json',), '{}',),
    writeFile(join(folder, 'task.ps1',), '',),
  ],);
}

/**
 Lines a whole answer has.
 */
const WHOLE_ANSWER: readonly string[] = [
  `${TASK_STATUS_PREFIX}${TASK_STATUS}`,
  `${TASK_STDOUT_PREFIX}${OUTPUT_BYTES.toString('base64',)}`,
  `${TASK_STDERR_PREFIX}${Buffer.from('words\n',).toString('base64',)}`,
];

await describe({
  name: 'the answer for a finished sandbox task',
  children: [
    it({
      name: 'waits for a status that is still being written, and removes the files',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'sandbox-answer-',),);
        await writeTaskFiles(folder.path,);
        await writeFile(join(folder.path, 'status.txt',), '',);
        /**
         The task's late write, after the answer script has looked at the empty file.
         */
        const late = (async function writeStatusLate(): Promise<void> {
          await wait(EMPTY_STATUS_MS,);
          await writeFile(join(folder.path, 'status.txt',), `${TASK_STATUS}\n`,);
        })();
        const [answer,] = await Promise.all([
          answerOf(folder.path,),
          late,
        ],);
        expect(answer.lines,).toEqual(WHOLE_ANSWER,);
        expect(await readdir(folder.path,),).toEqual([],);
      },
      timeout: 60_000,
    },),
    it({
      name: 'ends well when a file cannot be removed',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'sandbox-answer-',),);
        await writeTaskFiles(folder.path,);
        await writeFile(join(folder.path, 'status.txt',), TASK_STATUS,);
        await chmod(folder.path, NOTHING_CAN_GO,);
        await using _writable = {
          async [Symbol.asyncDispose](): Promise<void> {
            await chmod(folder.path, OWNER_ONLY,);
          },
        };
        const answer = await answerOf(folder.path,);
        expect(answer.lines,).toEqual(WHOLE_ANSWER,);
        expect(answer.status,).toBe('0',);
      },
      timeout: 60_000,
    },),
  ],
},);
