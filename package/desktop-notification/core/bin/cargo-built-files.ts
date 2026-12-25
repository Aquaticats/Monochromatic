/**
 Builds a Rust package with Cargo and says which files that made.

 The build script of this package and the Rust programs its tests need both use it.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

/**
 Checks that one of Cargo's messages lists files it made.

 @param message - one parsed line of Cargo's output

 @returns whether it has a list of file names
 */
function listsFiles(message: unknown,): message is { readonly filenames: readonly string[]; } {
  return ((typeof message) === 'object') && (message !== null)
    && ('filenames' in message)
    && Array.isArray(message.filenames,);
}

/**
 Promise adapter for running one program.
 */
// oxlint-disable-next-line typescript/strict-void-return -- promisify deliberately ignores Node execFile's ChildProcess return while adapting its callback
const execFileAsync = promisify(execFile,);

/**
 Runs `cargo build` and reads the files it says it made. Cargo says where they are,
 because its target folder may be anywhere.

 @param args - words after `cargo build`, such as the manifest and the profile

 @returns every file name of every message

 @throws when Cargo is missing or the build fails, with Cargo's own words

 @example
 ```ts
 await cargoBuiltFiles(['--release', '--manifest-path', 'Cargo.toml',],);
 ```
 */
export async function cargoBuiltFiles(args: readonly string[],): Promise<readonly string[]> {
  /**
   What Cargo prints, one JSON object on each line.
   */
  const { stdout, } = await execFileAsync(
    'cargo',
    [
      'build',
      '--message-format',
      'json-render-diagnostics',
      ...args,
    ],
    { maxBuffer: Number.POSITIVE_INFINITY, },
  );
  return stdout.split('\n',)
    .filter(function isMessage(line,): boolean {
      return line.startsWith('{',);
    },)
    .flatMap(function filesOf(line,): readonly string[] {
      /**
       One thing Cargo reported.
       */
      const message: unknown = JSON.parse(line,);
      return listsFiles(message,) ? message.filenames : [];
    },);
}
