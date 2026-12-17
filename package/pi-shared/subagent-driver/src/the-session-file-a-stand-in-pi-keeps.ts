/**
 The session file a stand-in Pi keeps from its own arguments and environment: the session it was told to resume, or one it makes
 for itself at its own start, as Pi makes a new session file for a fresh run.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';

/**
 Names the session file a fresh start makes, which is the file its starter named or a new name in the temporary folder its
 starter named.

 Nothing else places it. Falling back to `HOME` and then to the working folder left thousands of empty
 `stand-in-session-<uuid>.jsonl` files in the real home folder of whoever ran the connection tests, so a starter that names neither
 is stopped here, before anything is written.

 @param environment - the environment Pi was started with

 @returns the path of the session file

 @throws Error when the starter named neither `STAND_IN_PI_SESSION_FILE` nor a non-empty `TMPDIR`
 */
function sessionFileOfAFreshStart({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): string {
  if (environment.STAND_IN_PI_SESSION_FILE !== undefined) {
    return environment.STAND_IN_PI_SESSION_FILE;
  }
  /**
   The temporary folder the starter named, where an empty value names none: joined, it would put the file in the working folder.
   */
  const temporaryFolder = environment.TMPDIR ?? '';
  if (temporaryFolder === '') {
    throw new Error(
      'the stand-in Pi was started for a fresh session with neither STAND_IN_PI_SESSION_FILE nor a non-empty TMPDIR set. Give it TMPDIR naming a folder the test removes, as the driver does for a real run, so its session file lands in neither the home folder nor the working folder.',
    );
  }
  return join(
    temporaryFolder,
    `stand-in-session-${randomUUID()}.jsonl`,
  );
}

/**
 The session Pi was told to resume, which is the word after `--session` in its own arguments.

 @param argumentsOfTheStart - the arguments Pi was started with

 @returns where `--session` stands, or nothing
 */
function sessionArgumentAtOf({ argumentsOfTheStart, }: { readonly argumentsOfTheStart: readonly string[] },): number {
  return argumentsOfTheStart.indexOf('--session',);
}

/**
 Keeps the session file this stand-in Pi was handed or makes for a fresh start, writing the fresh one when the fixture says Pi's own
 session already held something.

 @param argumentsOfTheStart - the arguments Pi was started with

 @param environment - the environment Pi was started with

 @returns the session file this start keeps, or nothing when the arguments name none

 @example
 ```ts
 const kept = await keepTheSessionFileOfThisStart({ argumentsOfTheStart: ['--session', '/tmp/s.jsonl'], environment: {}, },);
 ```
 */
export async function keepTheSessionFileOfThisStart({
  argumentsOfTheStart,
  environment,
}: {
  readonly argumentsOfTheStart: readonly string[];
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<{ readonly sessionFile?: string }> {
  /**
   The session Pi was told to resume, which is the word after `--session` in its own arguments.
   */
  const sessionArgumentAt = sessionArgumentAtOf({ argumentsOfTheStart, },);
  /**
   The session Pi keeps: the one the run handed it, or one this stand-in makes for itself at its own start, as Pi makes a new session
   file for a fresh run.
   */
  const sessionFile = (sessionArgumentAt === (-1))
    ? sessionFileOfAFreshStart({ environment, },)
    : argumentsOfTheStart[sessionArgumentAt + 1];

  // A fresh run's session file is made by its Pi, during the run, holding whatever the fixture says Pi's own session already held.
  if ((sessionArgumentAt === (-1)) && (sessionFile !== undefined)) {
    try {
      await writeFile(
        sessionFile,
        environment.STAND_IN_PI_SESSION_CONTENT ?? '',
        { flag: 'wx', },
      );
    }
    catch (error) {
      // A file that is already there is the fixture's own, which this start keeps rather than writes.
      if (!(Error.isError(error,) && (errorCodeOf(error,) === 'EEXIST'))) {
        throw error;
      }
    }
  }
  return (sessionFile === undefined) ? {} : { sessionFile, };
}
