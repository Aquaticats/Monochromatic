/**
 Starting one requirement probe command and reading required procfs files in
 the recording container.
 */

import {
  spawn,
} from 'node:child_process';
import {
  readFile,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type ContainerRequirementKind,
  MissingContainerRequirementError,
} from './errors.ts';

/**
 Outcome of one probe command.
 */
export type ProbeCommandResult = {
  readonly started: boolean;
  readonly exitCode: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly detail: string;
};

/**
 One probe command to start.
 */
export type ProbeCommandRequest = {
  readonly program: string;
  readonly args: readonly string[];
};

/**
 Host services the requirement checker reads and runs.
 */
export type RequirementProbeEnvironment = {
  readonly readText: (path: string) => Promise<string>;
  readonly runCommand: (
    request: ProbeCommandRequest,
  ) => Promise<ProbeCommandResult>;
};

/**
 Starts one command and collects its outcome without throwing on a nonzero
 exit status.

 @param program - program name to start

 @param args - arguments passed after the program name

 @returns started flag, exit code and both captured streams

 @example
 ```ts
 await runCommandInContainer({ program: 'wg', args: ['--version'] });
 ```
 */
export async function runCommandInContainer({
  program,
  args,
}: ProbeCommandRequest,): Promise<ProbeCommandResult> {
  /**
   Output chunks collected from both streams.
   */
  const chunks = {
    stdout: [] as string[],
    stderr: [] as string[],
  };
  /**
   Deferred outcome of the spawned command.
   */
  const outcome = Promise.withResolvers<{
    readonly started: boolean;
    readonly exitCode: number;
    readonly detail: string;
  }>();
  /**
   Spawned probe child process.
   */
  const child = spawn(
    program,
    [...args,],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  child.stdout
    .setEncoding('utf8',);
  child.stderr
    .setEncoding('utf8',);
  child.stdout
    .on(
    'data',
    function onStdout(chunk: string,): void {
      chunks.stdout
        .push(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function onStderr(chunk: string,): void {
      chunks.stderr
        .push(chunk,);
    },
    );
  child.once(
    'error',
    function onError(error: unknown,): void {
      outcome.resolve({
        started: false,
        exitCode: -1,
        detail: caughtValueText(error,),
      },);
    },
  );
  child.once(
    'close',
    function onClose(
      code,
      signal,
    ): void {
      outcome.resolve({
        started: true,
        exitCode: code ?? (-1),
        detail: signal === null ? '' : `ended on ${signal}`,
      },);
    },
  );
  /**
   Outcome of starting and awaiting the command.
   */
  const finished = await outcome.promise;
  return {
    ...finished,
    stdout: chunks.stdout
      .join('',),
    stderr: chunks.stderr
      .join('',),
  };
}

/**
 Default environment reading files and running commands in this container.
 */
export const CONTAINER_PROBE_ENVIRONMENT: RequirementProbeEnvironment = {
  readText: function readTextFile(path: string,): Promise<string> {
    return readFile(
      path,
      'utf8',
    );
  },
  runCommand: runCommandInContainer,
};

/**
 Reads a required procfs file or names it as the missing requirement.

 @param environment - file reader to use

 @param path - procfs file to read

 @param kind - requirement kind named in the error

 @param name - requirement name named in the error

 @returns file text

 @throws MissingContainerRequirementError when the file cannot be read

 @example
 ```ts
 await readRequiredText({ environment, path: '/proc/self/status', kind: 'capability', name: 'NET_ADMIN' });
 ```
 */
export async function readRequiredText({
  environment,
  path,
  kind,
  name,
}: {
  readonly environment: RequirementProbeEnvironment;
  readonly path: string;
  readonly kind: ContainerRequirementKind;
  readonly name: string;
},): Promise<string> {
  try {
    return await environment.readText(path,);
  }
  catch (error) {
    throw new MissingContainerRequirementError({
      kind,
      name,
      detail: `cannot read ${path}: ${caughtValueText(error,)}`,
    },);
  }
}

/**
 Combines a probe result's captured diagnostic parts.

 @param result - probe command outcome

 @returns non-empty parts joined with semicolons

 @example
 ```ts
 commandDetailOf(result);
 ```
 */
export function commandDetailOf(result: ProbeCommandResult,): string {
  return [
    result.detail,
    result.stderr
      .trim(),
    result.stdout
      .trim(),
  ].filter(function nonEmpty(part,): boolean {
    return part.length > 0;
  },)
    .join('; ',);
}
