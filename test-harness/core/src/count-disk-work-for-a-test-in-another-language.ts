/**
 Counts the disk work of one run for a test that cannot import this package, as the test of a Rust crate cannot,
 and fails as `expectDiskWorkOfRunWithin` does when the run did more than reading each file it needs once.

 ```sh
 node count-disk-work-for-a-test-in-another-language.ts --what <words> --folder <folder> --must-open <file> \
   [--may-miss <path>] -- <program> [<argument>...]
 ```

 `--folder`, `--must-open` and `--may-miss` may be given more than once.
 A path given to `--may-miss` may also be looked for once, and failed to open once, while it is absent.
 Standard input, the environment and the current folder are handed to the program;
 its standard output is written to standard output, and the counts to standard error.
 It exits with a status other than zero, saying why on standard error,
 when the run did more than its job needs or could not be counted.

 Run from its source, so a test needs no build of this package.

 @module
 */

import {
  diskWorkLines,
  expectDiskWorkWithin,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core-expect/ts/disk-work.ts';
import { realpath, } from 'node:fs/promises';
import {
  basename,
  resolve,
} from 'node:path';
import { text, } from 'node:stream/consumers';
import { parseArgs, } from 'node:util';

import {
  allowanceOfText,
  allowedWith,
} from './allowances-beside-the-once-rule.ts';
import { countDiskWork, } from './count-disk-work-of-a-run.ts';
import { readingEachFileOnce, } from './expect-disk-work-of-a-run.ts';

/**
 What the test asked for.
 */
const {
  values,
  positionals,
} = parseArgs({
  allowPositionals: true,
  options: {
    what: { type: 'string', },
    folder: {
      type: 'string',
      multiple: true,
    },
    'must-open': {
      type: 'string',
      multiple: true,
    },
    'may-miss': {
      type: 'string',
      multiple: true,
    },
    starts: {
      type: 'string',
      multiple: true,
    },
    allow: {
      type: 'string',
      multiple: true,
    },
  },
},);

/**
 The program to count and what it is given.
 */
const [command, ...args] = positionals;
if (command === undefined)
  throw new TypeError('name the program to count after --',);

/**
 What was run, in words that begin the message of a failure.
 */
const what = values.what
  ?? command;

/**
 What the run did.
 */
const counted = await countDiskWork({
  command,
  args,
  input: await text(process.stdin,),
  env: process.env,
  cwd: process.cwd(),
  folders: values.folder
    ?? [],
},);
process.stdout
  .write(counted.outputText,);
/**
 The counts, one path on a line.
 */
const lines = diskWorkLines(counted,)
  .join('\n  ',);
process.stderr
  .write(`${counted.errorText}${what}:\n  ${lines}\n`,);

/**
 Paths the program may look for while they are absent.
 */
const mayMiss = new Set((values['may-miss']
  ?? [])
  .map(function absolute(path: string,): string {
    return resolve(path,);
  },),);

/**
 What the test allows beside reading each file once.
 */
const allowances = (values.allow
  ?? [])
  .map(function read(given: string,) {
    return allowanceOfText(given,);
  },);

/**
 What one path may see.

 @param path - path the run touched

 @returns the path with the most the job needs done to it

 @example
 ```ts
 await limitOf('/a/file',);
 ```
 */
async function limitOf(path: string,): Promise<[
  string,
  WorkAllowed,
]> {
  /**
   What reading the path once allows.
   */
  const once = await readingEachFileOnce(path,);
  return [
    path,
    allowedWith({
      path,
      once: mayMiss.has(path,)
        ? {
          stats: 1,
          ...once,
          failedOpens: 1,
        }
        : once,
      allowances,
    },),
  ];
}

/**
 Every path the run touched.
 */
const touched = [...counted.paths
  .keys(),];

/**
 Each of them with the most the job needs done to it.
 */
const perPath = await Promise.all(touched.map(limitOf,),);

/**
 The same, to be asked by path.
 */
const limits = new Map(perPath,);

/**
 The files the job cannot be done without, as the test named them.
 */
const named = values['must-open']
  ?? [];

/**
 Those files as the kernel names them.
 */
const mustOpen = await Promise.all(named.map(async function asTheKernelNames(path: string,): Promise<string> {
  return await realpath(path,);
},),);

/**
 File names of the programs the test says the program starts.
 */
const starts = values.starts
  ?? [];

expectDiskWorkWithin({
  what,
  work: {
    paths: counted.paths,
    // A program in front of another may start it under a path made for this one start,
    // so a started program the test names by its file name is judged by that name; any other keeps its whole path.
    programs: counted.programs
      .map(function asNamed(program: string,): string {
        return starts.includes(basename(program,),) ? basename(program,) : program;
      },),
  },
  allowed: function allowedOf(path: string,): WorkAllowed {
    return limits.get(path,) ?? {};
  },
  mustOpen,
  programs: starts,
},);
