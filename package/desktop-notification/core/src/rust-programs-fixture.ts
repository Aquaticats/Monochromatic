/**
 The Rust programs this package's tests need, built before the first test by `bin/build-test-programs.ts`.

 @module
 */

import { realHomePath, } from '@monochromatic-dev/test-harness-core/ts';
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
 Checks the line the build script prints when only the recording service is asked for.

 @param value - the parsed line

 @returns whether it names the recording service
 */
function namesRecordingService(value: unknown,): value is { readonly recordingService: string; } {
  return ((typeof value) === 'object') && (value !== null)
    && ('recordingService' in value);
}

/**
 Runs the build script and parses the one line it prints.

 @param args - words after the script path

 @returns the parsed line, empty when the build failed
 */
async function builtPrograms(args: readonly string[],): Promise<unknown> {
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
      ...args,
    ],
    {
      env: {
        ...process.env,
        // The locked toolchain and the fetched crates live in rustup's and cargo's real home folders, which the empty home does not have.
        CARGO_HOME: realHomePath('.cargo',),
        RUSTUP_HOME: realHomePath('.rustup',),
      },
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
  return child.exitCode === 0 ? JSON.parse(printed,) : {};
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
   The one line, parsed.
   */
  const programs = await builtPrograms([],);
  if (!namesPrograms(programs,))
    throw new Error('the Rust programs of the tests could not be built; the words are on standard error',);
  return programs;
}

/**
 Builds the recording service alone.

 @param fromTheReleaseBuild - whether to build from the release profile the package build already made, so a caller whose test task builds that package waits only for the example, instead of from the debug profile the examples are made in

 @returns where the service is

 @throws when Cargo is missing or a build fails

 @example
 ```ts
 const program = await buildRecordingService();
 ```
 */
export async function buildRecordingService(
  { fromTheReleaseBuild = false, }: { readonly fromTheReleaseBuild?: boolean } = {},
): Promise<string> {
  /**
   The one line, parsed.
   */
  const programs = await builtPrograms([
    '--recording-service',
    ...(fromTheReleaseBuild ? ['--recording-service-from-the-release-build',] : []),
  ],);
  if (!namesRecordingService(programs,))
    throw new Error('the recording service of the tests could not be built; the words are on standard error',);
  return programs.recordingService;
}
