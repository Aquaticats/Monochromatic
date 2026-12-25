/**
 The Rust programs this package's tests need, built before the first test by `bin/build-test-programs.ts`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

/**
 Where each built program and the panicking library are.
 */
export type RustPrograms = {
  readonly recordingService: string;
  readonly postOnce: string;
  readonly panickingLibrary: string;
};

/**
 Checks the line the build script prints.

 @param value - the parsed line

 @returns whether it names all three files
 */
function namesPrograms(value: unknown,): value is RustPrograms {
  return ((typeof value) === 'object') && (value !== null)
    && ('recordingService' in value)
    && ('postOnce' in value)
    && ('panickingLibrary' in value);
}

/**
 Builds the programs and the library the tests use.

 @returns where each is

 @throws when Cargo is missing or a build fails

 @example
 ```ts
 const programs = await buildRustPrograms();
 ```
 */
export async function buildRustPrograms(): Promise<RustPrograms> {
  /**
   The running build script.
   */
  const child = spawn(
    process.execPath,
    [
      join(
        import.meta.dirname,
        '..',
        'bin',
        'build-test-programs.ts',
      ),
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
   What it printed, and its end.
   */
  const [printed,] = await Promise.all([
    text(child.stdout,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   The one line, parsed.
   */
  const programs: unknown = child.exitCode === 0 ? JSON.parse(printed,) : {};
  if (!namesPrograms(programs,))
    throw new Error('the Rust programs of the tests could not be built; the words are on standard error',);
  return programs;
}
