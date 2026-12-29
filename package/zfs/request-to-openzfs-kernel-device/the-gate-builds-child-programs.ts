// Running one host child program for the gate image build, asynchronously and with its output read back.

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import type { Readable, } from 'node:stream';

//region Child programs

/**
 Read one child stream's bytes as UTF-8 text.

 @param stream - the child's output stream

 @returns the whole stream text

 @example
 ```ts
 await textOfStream(child.stdout);
 ```
 */
async function textOfStream(stream: Readable,): Promise<string> {
  /**
   Text chunks the stream gave, joined when it ends.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of stream) {
    chunks.push(Buffer.isBuffer(chunk,)
      ? chunk
      : Buffer.from(String(chunk,),),);
  }
  return Buffer.concat(chunks,)
    .toString('utf8',);
}

/**
 Run one host command with inherited output.

 @param command - the program to start

 @param args - the words it is started with

 @throws Error naming the command and its status when it failed

 @example
 ```ts
 await run({ command: 'true', args: [] });
 ```
 */
export async function run({
  command,
  args,
}: {
  readonly command: string;
  readonly args: readonly string[];
},): Promise<void> {
  /**
   The started program.
   */
  const child = spawn(
    command,
    args,
    { stdio: 'inherit', },
  );
  /**
   What the child's close event carried.
   */
  const closed = await once(
    child,
    'close',
  );
  if (closed[0] !== 0)
    throw new Error(`${command} ${args.join(' ',)} exited ${String(closed[0],)}`,);
}

/**
 Run one host command and return its standard output.

 @param command - the program to start

 @param args - the words it is started with

 @param cwd - the folder the program is started in, or this process's own when absent

 @returns the command's standard output

 @throws Error naming the command and its status when it failed

 @example
 ```ts
 await capture({ command: 'printf', args: ['ok'], });
 ```
 */
export async function capture({
  command,
  args,
  cwd,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly cwd?: string;
},): Promise<string> {
  /**
   The started program, its two output streams read as they arrive.
   */
  const child = spawn(
    command,
    args,
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      ...((cwd === undefined) ? {} : { cwd, }),
    },
  );
  /**
   The stream the program writes its standard output to.
   */
  const stdoutStream = child.stdout;
  /**
   The stream the program writes its standard error to.
   */
  const stderrStream = child.stderr;
  if ((stdoutStream === null) || (stderrStream === null))
    throw new Error(`${command} was started without its two output streams`,);
  /**
   The command's two streams and the end of the child program.
   */
  const [stdout, stderr, closed,] = await Promise.all([
    textOfStream(stdoutStream,),
    textOfStream(stderrStream,),
    once(
      child,
      'close',
    ),
  ],);
  if (closed[0] !== 0)
    throw new Error(`${command} ${args.join(' ',)} exited ${String(closed[0],)}: ${stderr}`,);
  return stdout;
}

//endregion Child programs
