/**
 Runs a two-program pipeline without a shell: `first | second > outputFile`, returning the status `bash`'s `pipefail`
 gives, and the step helper that ends with that status when it is not zero.

 Imports only `node:` modules and `github-actions-step-support.ts`, whose sources import only `node:` modules, so a
 step program can import it on the runner's own Node before any workspace dependency is installed.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { open, } from 'node:fs/promises';

import {
  COMMAND_NOT_FOUND_STATUS,
  StepExitError,
} from './github-actions-step-support.ts';

//region Running a two-program pipeline

/**
 Runs `first | second > outputFile` with no shell and returns the status `bash`'s `pipefail` gives: the rightmost
 non-zero status, or zero. A program that cannot start counts as status 127.

 @param first - The program whose standard output feeds the second

 @param second - The program whose standard output is written to the file

 @param outputFile - File truncated for the second program's standard output

 @param cwd - Folder both programs run in

 @returns The pipeline status, zero when both succeeded

 @example
 ```ts
 const status = await runTwoProgramPipelineToFile({
   first: { file: 'tar', args: ['--create', '--file', '-', 'dir',], },
   second: { file: 'gzip', args: ['--no-name', '--best',], },
   outputFile: 'dir.tar.gz',
   cwd: process.cwd(),
 },);
 ```
 */
export async function runTwoProgramPipelineToFile(
  {
    first,
    second,
    outputFile,
    cwd,
  }: {
    readonly first: {
      readonly file: string;
      readonly args: readonly string[]
    };
    readonly second: {
      readonly file: string;
      readonly args: readonly string[]
    };
    readonly outputFile: string;
    readonly cwd: string;
  },
): Promise<number> {
  /**
   The open output file the second program writes to.
   */
  await using outputHandle = await open(
    outputFile,
    'w',
  );
  /**
   The program that writes the pipe.
   */
  const producer = spawn(
    first.file,
    [...first.args,],
    {
      cwd,
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   The program that reads the pipe and writes the file.
   */
  const consumer = spawn(
    second.file,
    [...second.args,],
    {
      cwd,
      stdio: [
        'pipe',
        outputHandle.fd,
        'inherit',
      ],
    },
  );
  if ((producer.stdout === null) || (consumer.stdin === null))
    throw new Error('The pipeline programs did not open their pipe streams.',);
  producer.stdout
    .pipe(consumer.stdin,);
  /**
   The two programs' close answers.
   */
  const [producerResult, consumerResult,] = await Promise.allSettled([
    once(
      producer,
      'close',
    ),
    once(
      consumer,
      'close',
    ),
  ],);
  /**
   The first program's status.
   */
  const firstStatus = producerResult.status === 'fulfilled'
    ? (producer.exitCode ?? 1)
    : COMMAND_NOT_FOUND_STATUS;
  /**
   The second program's status.
   */
  const secondStatus = consumerResult.status === 'fulfilled'
    ? (consumer.exitCode ?? 1)
    : COMMAND_NOT_FOUND_STATUS;
  if (secondStatus !== 0)
    return secondStatus;
  if (firstStatus !== 0)
    return firstStatus;
  return 0;
}

/**
 Runs a pipeline and ends the step with its status when it is not zero.

 @param request - What {@link runTwoProgramPipelineToFile} takes

 @throws {@link StepExitError} With the pipeline's own status when it is not zero

 @example
 ```ts
 await runTwoProgramPipelineOrEnd(request,);
 ```
 */
export async function runTwoProgramPipelineOrEnd(
  request: {
    readonly first: {
      readonly file: string;
      readonly args: readonly string[]
    };
    readonly second: {
      readonly file: string;
      readonly args: readonly string[]
    };
    readonly outputFile: string;
    readonly cwd: string;
  },
): Promise<void> {
  /**
   Status the pipeline ended with.
   */
  const status = await runTwoProgramPipelineToFile(request,);
  if (status !== 0)
    throw new StepExitError(status,);
}

//endregion Running a two-program pipeline
