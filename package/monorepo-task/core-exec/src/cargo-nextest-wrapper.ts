#!/usr/bin/env node

/**
 The `cargo-nextest` the Rust tests job puts first on `PATH`: it adds `--no-fail-fast` to a `nextest run` that names no
 fail-fast option, then becomes the real `cargo-nextest`, so exit status, output and signals are that program's own.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- the real program is found once, before this process is replaced. */

import {
  accessSync,
  constants as fileConstants,
  realpathSync,
  statSync,
  writeSync,
} from 'node:fs';
import {
  delimiter,
  join,
  resolve,
} from 'node:path';

import { replaceWithProgram, } from './pants-hand-over.ts';

/**
 The program this wrapper stands in for.
 */
const PROGRAM_NAME = 'cargo-nextest';

/**
 The file descriptor of standard error.
 */
const STANDARD_ERROR = 2;

/**
 The options that already decide whether a failing test ends a `nextest run`.
 */
const FAIL_FAST_OPTIONS: readonly string[] = [
  '--fail-fast',
  '--no-fail-fast',
  '--max-fail',
  '--ff',
  '--nff',
];

/**
 The arguments with `--no-fail-fast` behind `nextest run`, or unchanged for another call or one naming a fail-fast
 option.

 @param args - arguments after the program path

 @returns arguments for the real program

 @example
 ```ts
 withNoFailFast(['nextest', 'run', '--lib']); // ['nextest', 'run', '--no-fail-fast', '--lib']
 ```
 */
function withNoFailFast(args: readonly string[],): readonly string[] {
  /**
   Where the `run` subcommand stands, or -1 when this is no run call.
   */
  const runAt = (args[0] === 'nextest') && (args[1] === 'run')
    ? 1
    : (args[0] === 'run' ? 0 : (-1));
  /**
   Whether the call already decides when a failure ends it.
   */
  const hasFailFastOption = args.some(function namesOption(word: string,): boolean {
    return FAIL_FAST_OPTIONS.some(function matchesOption(option: string,): boolean {
      return (word === option) || word.startsWith(`${option}=`,);
    },);
  },);
  if ((runAt === (-1)) || hasFailFastOption) return args;
  return [
    ...args.slice(
      0,
      runAt + 1,
    ),
    '--no-fail-fast',
    ...args.slice(runAt + 1,),
  ];
}

/**
 The real `cargo-nextest` in Cargo's search order: `PATH`, with the `bin` folder of Cargo's home first unless `PATH`
 already lists it, skipping this wrapper's own link.

 @param environment - process environment

 @param ownProgram - real path of this wrapper's file

 @returns the real program's path, or an empty string when none is found

 @example
 ```ts
 realNextestOf({ environment: process.env, ownProgram: '/repo/wrapper.ts' });
 ```
 */
function realNextestOf({
  environment,
  ownProgram,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly ownProgram: string;
},): string {
  /**
   Cargo's home folder, read as `${CARGO_HOME:-$HOME/.cargo}`.
   */
  const cargoHome = (environment
    .CARGO_HOME
    ?? '') !== ''
    ? (environment
      .CARGO_HOME
      ?? '')
    : join(
      environment
        .HOME
        ?? '',
      '.cargo',
    );
  /**
   The folders `PATH` lists, in order.
   */
  const pathFolders = (environment
    .PATH
    ?? '')
    .split(delimiter,)
    .filter(function nonEmpty(folder: string,): boolean {
      return folder !== '';
    },);
  /**
   The `bin` folder of Cargo's home.
   */
  const homeBin = join(
    cargoHome,
    'bin',
  );
  /**
   The folders Cargo searches, with Cargo's preference of its home over `PATH`.
   */
  const searchFolders = pathFolders.some(function isHomeBin(folder: string,): boolean {
    return resolve(folder,) === resolve(homeBin,);
  },)
    ? pathFolders
    : [
      homeBin,
      ...pathFolders,
    ];
  for (const folder of searchFolders) {
    /**
     The real program's candidate in this folder.
     */
    const candidate = resolve(
      folder,
      PROGRAM_NAME,
    );
    try {
      /**
       What stands at the candidate's path, when anything does.
       */
      const found = statSync(
        candidate,
        { throwIfNoEntry: false, },
      );
      if ((found === undefined) || (!found.isFile())) continue;
      accessSync(
        candidate,
        fileConstants.X_OK,
      );
      if (realpathSync(candidate,) !== ownProgram) return candidate;
    }
    catch (error) {
      // Opening `process.stderr` would leave its pipe non-blocking for the program this process becomes.
      writeSync(
        STANDARD_ERROR,
        `the cargo-nextest wrapper leaves out ${candidate}: ${String(error,)}\n`,
      );
    }
  }
  return '';
}

/**
 Real path of this wrapper's file.
 */
const ownProgram = realpathSync(process.argv[1] ?? import.meta.filename,);

/**
 The real program to become.
 */
const realProgram = realNextestOf({
  environment: process.env,
  ownProgram,
},);

if (realProgram === '') {
  throw new Error(`the cargo-nextest wrapper found no real ${PROGRAM_NAME} on PATH or in CARGO_HOME/bin`,);
}

/**
 Arguments to hand to the real program.
 */
const rawArguments = process.argv
  .slice(2,);

replaceWithProgram({
  program: realProgram,
  words: withNoFailFast(rawArguments,),
  environment: process.env,
},);
