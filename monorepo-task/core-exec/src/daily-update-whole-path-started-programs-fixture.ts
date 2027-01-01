/**
 What the whole-path run records as started: every call of the stand-in `pants`, and every start of a stand-in for a
 compiler or a linter.

 @module
 */

import { join, } from 'node:path';

import { readTextOrEmpty, } from './daily-update-whole-path-recorded-state-fixture.ts';
import { putExecutable, } from './daily-update-whole-path-repository-fixture.ts';

/**
 A stand-in for a compiler or a linter on `PATH`: it records that it was started and does nothing.
 */
const FAKE_COMPILER = `#!/usr/bin/env node
const { appendFileSync } = require('node:fs');
appendFileSync(process.env.FIXTURE_COMPILER_LOG, process.argv.slice(1).join(' ') + '\\n');
`;

/**
 Names a compile or a check would start by.
 */
const COMPILER_STAND_IN_NAMES: readonly string[] = [
  'cargo',
  'go',
  'node-gyp',
  'oxlint',
  'rustc',
  'tsrs',
];

/**
 What was started during a run.
 */
export type StartedPrograms = {
  /**
   Arguments of every call of the stand-in `pants`, in order.
   */
  readonly pantsCalls: readonly (readonly string[])[];
  /**
   Every start of a compiler or linter stand-in.
   */
  readonly compilerCalls: readonly string[];
};

/**
 The lines of a log that are not empty.

 @param path - absolute path of the log

 @returns the lines, none when the log is not there

 @example
 ```ts
 await linesOf('/r/calls.txt',);
 ```
 */
async function linesOf(path: string,): Promise<readonly string[]> {
  return (await readTextOrEmpty(path,))
    .split('\n',)
    .filter(function nonEmpty(line: string,): boolean {
      return line !== '';
    },);
}

/**
 Puts the compiler stand-ins into the folder of stand-in programs and names the logs.

 @param base - folder of the run, which the logs go in

 @param bin - folder of stand-in programs, the first on `PATH`

 @returns the environment entries the stand-ins read, and a reader of what they recorded

 @example
 ```ts
 const started = await layOutStartedPrograms({ base: '/r', bin: '/r/bin', },);
 ```
 */
export async function layOutStartedPrograms({
  base,
  bin,
}: {
  readonly base: string;
  readonly bin: string;
},): Promise<{
  readonly environment: Readonly<Record<string, string>>;
  readonly read: () => Promise<StartedPrograms>;
}> {
  /**
   The file the stand-in `pants` records its calls in.
   */
  const pantsLog = join(
    base,
    'pants-calls.jsonl',
  );
  /**
   The file the compiler stand-ins record being started in.
   */
  const compilerLog = join(
    base,
    'compiler-calls.txt',
  );
  await Promise.all(COMPILER_STAND_IN_NAMES.map(async function putsCompiler(name: string,) {
    await putExecutable({
      directory: bin,
      name,
      content: FAKE_COMPILER,
    },);
  },),);
  return {
    environment: {
      FIXTURE_PANTS_LOG: pantsLog,
      FIXTURE_COMPILER_LOG: compilerLog,
    },
    read: async function read(): Promise<StartedPrograms> {
      /**
       Both logs' lines.
       */
      const [pantsLines, compilerCalls,] = await Promise.all([
        linesOf(pantsLog,),
        linesOf(compilerLog,),
      ],);
      return {
        pantsCalls: pantsLines.map(function parseCall(line: string,): readonly string[] {
          /**
           The arguments the stand-in wrote.
           */
          const words: unknown = JSON.parse(line,);
          if (!Array.isArray(words,))
            throw new Error(`the stand-in pants recorded a line that is no list of arguments: ${line}`,);
          return words.map(String,);
        },),
        compilerCalls,
      };
    },
  };
}
