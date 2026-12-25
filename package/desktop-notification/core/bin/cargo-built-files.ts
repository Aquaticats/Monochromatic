/**
 Builds a Rust package with Cargo and says which files that made.

 The build script of this package and the script that builds its tests' programs both use it.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { text, } from 'node:stream/consumers';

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
 Runs `cargo build` and reads the files it says it made. Cargo says where they are,
 because its target folder may be anywhere. What Cargo says for a person goes to
 this process's standard error.

 @param args - words after `cargo build`, such as the manifest and the profile

 @returns every file name of every message

 @throws when Cargo is missing or the build fails

 @example
 ```ts
 await cargoBuiltFiles(['--release', '--manifest-path', 'Cargo.toml',],);
 ```
 */
export async function cargoBuiltFiles(args: readonly string[],): Promise<readonly string[]> {
  /**
   The running build.
   */
  const child = spawn(
    'cargo',
    [
      'build',
      '--message-format',
      'json-render-diagnostics',
      ...args,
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
   What Cargo prints, one JSON object on each line, and its end.
   */
  const [printed,] = await Promise.all([
    text(child.stdout,),
    once(
      child,
      'close',
    ),
  ],);
  if (child.exitCode !== 0)
    throw new Error(`cargo build ${args.join(' ',)} failed; Cargo's own words are on standard error`,);
  return printed
    .split('\n',)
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
