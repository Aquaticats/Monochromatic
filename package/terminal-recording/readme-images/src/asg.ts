/**
 Offline asg 2.1.0 invocation inside the package's bounded container image.
 
 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  promisify,
} from 'node:util';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import {
  containerLimitArguments,
} from '@monochromatic-dev/container-limit-core/ts';

import {
  ReadmeImagesError,
} from './errors.ts';
import type {
  Theme,
} from './themes.ts';

/**
 Local image that holds asg 2.1.0 built from the locked crate.
 */
export const ASG_IMAGE = 'localhost/monochromatic/terminal-recording-readme-images:latest';

/**
 Folder inside the container where the cast folder is mounted.
 */
const CONTAINER_WORK_FOLDER = '/work';

/**
 Container bounds for one asg invocation.
 
 The real 100-column by 30-row fixture converted under 512 MiB, one CPU and
 128 processes (four pictures in 10.3 s and 12.4 s over two CLI runs); the
 design's largest measured cast is 154 kB. These bounds keep one conversion far below the audit's 3 GiB
 image build container while leaving room for a much longer recording.
 */
export const ASG_CONTAINER_BOUNDS = {
  memory: '512m',
  cpus: 1,
  pidsLimit: 128,
} as const;

/**
 Deadline for one conversion; each of the real fixture's four conversions
 finished inside the measured CLI runs and a hung container must not wait forever.
 */
const ASG_TIMEOUT_MILLISECONDS = 60_000;

/**
 Bits in one mebibyte, the scale of the output buffer.
 */
const BITS_PER_MEBIBYTE = 20;

/**
 Output buffer for one conversion's two streams; asg prints one summary line.
 */
const ASG_OUTPUT_BUFFER_BYTES = 2 ** BITS_PER_MEBIBYTE;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`; see
 `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 `execFile` with a promise result, which never goes through a shell.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Result of one external process run.
 */
export type ProgramResult = {
  /**
   Captured standard output.
   */
  readonly stdout: string;
  /**
   Captured standard error.
   */
  readonly stderr: string;
};

/**
 One external program invocation.
 */
export type RunProgramInput = {
  /**
   Program name looked up on the path.
   */
  readonly program: string;
  /**
   Arguments after the program name.
   */
  readonly args: readonly string[];
};

/**
 Runs one external process and resolves with its captured streams.
 */
export type ProgramRunner = (input: RunProgramInput,) => Promise<ProgramResult>;

/**
 Returns captured standard error text from a failed process error.
 
 @param error - thrown value
 
 @returns trimmed standard error text, or the empty string when absent
 */
function stderrTextOf(error: unknown,): string {
  if (((typeof error) !== 'object') || (error === null)
    || (!('stderr' in error))) {
    return '';
  }
  /**
   Raw standard error property value.
   */
  const stderr: unknown = error.stderr;
  return (typeof stderr) === 'string' ? stderr.trim() : '';
}

/**
 Runs one program with the default Node child-process adapter.
 
 @param program - program name
 
 @param args - arguments after the program name
 
 @returns captured standard output and standard error
 
 @throws ReadmeImagesError when the program exits non-zero or cannot start
 */
async function runProgramDefault({
  program,
  args,
}: RunProgramInput,): Promise<ProgramResult> {
  try {
    /**
     Finished process.
     */
    const finished = await execFileAsync(
      program,
      [...args,],
      {
        encoding: 'utf8',
        maxBuffer: ASG_OUTPUT_BUFFER_BYTES,
        timeout: ASG_TIMEOUT_MILLISECONDS,
      },
    );
    return {
      stdout: finished.stdout,
      stderr: finished.stderr,
    };
  }
  catch (error) {
    /**
     Standard error text the process printed before failing.
     */
    const stderr = stderrTextOf(error,);
    throw new ReadmeImagesError({
      detail: `the asg container command failed: ${stderr.length > 0 ? stderr : caughtValueText(error,)}`,
      cause: error,
    },);
  }
}

/**
 Free space between the terminal text and the picture's edge, in output pixels.

 About one character is wide enough to keep the first column off the edge.
 */
const PICTURE_PADDING_PIXELS = 12;

/**
 Renders one SVG with asg inside the container image.
 
 @param assetDirectory - absolute folder holding the cast and mounted read-write
 
 @param castFileName - cast file name relative to that folder
 
 @param outputRelativePath - output SVG path relative to that folder
 
 @param theme - checked theme passed to asg
 
 @param stillTimeSeconds - still-frame time in seconds, or undefined for the animated picture
 
 @param image - container image holding asg
 
 @param runProgram - process runner, replaced by tests
 
 @throws ReadmeImagesError when the container command fails
 
 @example
 ```ts
 await renderAsgSvg({ assetDirectory: '/repo/package/a/asset/readme', castFileName: 'a.cast', outputRelativePath: 'out.svg', theme: checkedTheme('light') });
 ```
 */
export async function renderAsgSvg({
  assetDirectory,
  castFileName,
  outputRelativePath,
  theme,
  stillTimeSeconds,
  image = ASG_IMAGE,
  runProgram = runProgramDefault,
}: {
  readonly assetDirectory: string;
  readonly castFileName: string;
  readonly outputRelativePath: string;
  readonly theme: Theme;
  readonly stillTimeSeconds?: number;
  readonly image?: string;
  readonly runProgram?: ProgramRunner;
},): Promise<void> {
  /**
   Complete bounded container run arguments.
   */
  const containerArguments = [
    'run',
    '--rm',
    '--network=none',
    ...containerLimitArguments(ASG_CONTAINER_BOUNDS,),
    '--security-opt',
    'label=disable',
    '--volume',
    `${assetDirectory}:${CONTAINER_WORK_FOLDER}:rw`,
    '--workdir',
    CONTAINER_WORK_FOLDER,
    image,
    'asg',
    `${CONTAINER_WORK_FOLDER}/${castFileName}`,
    `${CONTAINER_WORK_FOLDER}/${outputRelativePath}`,
    '--theme',
    theme.argument,
    '--padding',
    String(PICTURE_PADDING_PIXELS,),
    ...((stillTimeSeconds === undefined)
      ? []
      : [
        '--at',
        String(stillTimeSeconds,),
        '--no-cursor',
      ]),
  ];
  await runProgram({
    program: 'podman',
    args: containerArguments,
  },);
}
