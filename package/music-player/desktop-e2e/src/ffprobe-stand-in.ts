/**
 A runnable ffprobe stand-in that records calls in this run's private directory.
 The same directory comes first on PATH in sessionEnvironment.
 A control call proves we can detect a launch before the player opens any files.

 @packageDocumentation
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { stubScript, } from './clipboard.ts';
import { runCommand, } from './command.ts';
import { expect, } from './errors.ts';

/**
 The executable must be callable by name from the app's environment.
 */
const PROGRAM = 'ffprobe';

/**
 The runner's control is the only line permitted in the record.
 */
const CONTROL = 'file-details-control';

/**
 Only the owner of this private run needs to execute the stand-in.
 */
const OWNER_READ_WRITE_EXECUTE = 0o700;

/**
 Checks the entire record. A missing file or an additional empty line also fails.

 @param record - path written by the stand-in

 @throws CheckFailureError when the control is absent or further calls appeared

 @example
 ```ts
 await expectOnlyControl(record,);
 ```
 */
export async function expectOnlyControl(record: string,): Promise<void> {
  /**
   A call without arguments still appends a newline.
   */
  const calls = await readFile(
    record,
    'utf8',
  );
  expect({
    condition: calls === `${CONTROL}\n`,
    message: `Expected only the runner's control invocation in ${record}. Recorded ffprobe calls were ${JSON.stringify(calls,)}`,
  },);
}

/**
 Installs and exercises the stand-in before the app starts.
 The record is never cleared during a session.

 @param base - run directory containing the bin folder used by sessionEnvironment

 @returns path of the verified call record

 @throws CheckFailureError when PATH lookup or recording fails

 @example
 ```ts
 const record = await installFfprobeStandIn(context.base,);
 ```
 */
export async function installFfprobeStandIn(base: string,): Promise<string> {
  /**
   The same directory the runner uses for its file manager stub.
   */
  const binDir = join(
    base,
    'bin',
  );
  /**
   This run has a fresh scratch directory.
   */
  const record = join(
    base,
    'ffprobe-calls',
  );
  await mkdir(
    binDir,
    { recursive: true, },
  );
  await writeFile(
    join(
      binDir,
      PROGRAM,
    ),
    stubScript(record,),
    { mode: OWNER_READ_WRITE_EXECUTE, },
  );
  /**
   Use the same name lookup a desktop process would use.
   */
  const result = await runCommand({
    command: PROGRAM,
    args: [CONTROL,],
    env: { PATH: `${binDir}${delimiter}${process.env
      .PATH
      ?? ''}`, },
  },);
  expect({
    condition: result.status === 0,
    message: `The ffprobe control in ${binDir} failed with status ${String(result.status,)}. ${result.stderr}`,
  },);
  await expectOnlyControl(record,);
  return record;
}
