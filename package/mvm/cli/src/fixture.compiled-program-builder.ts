/**
 Stand-in for the rented machine that builds a compiled dev-tools program, for
 tests of a bake that never compiles on this computer.

 Writes the finished bytes the stand-in would pull back to the destination path
 and records each request in `calls.jsonl` beside the script, so a test can
 count how many times the cache asked for a build.
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Constants

/**
 File name of the stand-in's recorded calls beside its script.
 */
export const COMPILED_PROGRAM_BUILDER_CALLS = 'calls.jsonl';

//endregion Constants

//region Installing

/**
 Writes the stand-in builder under a disposable home and points the package's
 builder variable at it.

 @param home - disposable home the script and its calls log live under

 @returns path of the calls log

 @example
 ```ts
 const calls = await installCompiledProgramBuilder({ home });
 ```
 */
export async function installCompiledProgramBuilder({
  home,
}: {
  readonly home: string;
},): Promise<string> {
  /**
   Folder holding the stand-in program.
   */
  const bin = join(
    home,
    'compiled-builder-bin',
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  /**
   Path of the calls log.
   */
  const callsPath = join(
    bin,
    COMPILED_PROGRAM_BUILDER_CALLS,
  );
  /**
   Path of the stand-in program.
   */
  const programPath = join(
    bin,
    'build-program',
  );
  await writeFile(
    programPath,
    `#!${process.execPath}
const { appendFileSync, writeFileSync } = require('node:fs');
const [name, key, release, url, sha256, destination] = process.argv.slice(2);
appendFileSync(${JSON.stringify(callsPath,)}, JSON.stringify({ destination, key, name, release, sha256, url }) + '\\n');
writeFileSync(destination, 'stand-in compiled ' + name + ' ' + release + '\\n');
`,
  );
  await chmod(
    programPath,
    0o700,
  );
  /**
   Environment variable naming the compiled-program builder, loaded after the
   disposable home is set so the package's cache paths follow it.
   */
  const { COMPILED_PROGRAM_BUILDER_ENV, } = await import('../dist/final/node/index.mjs');
  process.env[COMPILED_PROGRAM_BUILDER_ENV] = JSON.stringify([programPath,],);
  return callsPath;
}

//endregion Installing
