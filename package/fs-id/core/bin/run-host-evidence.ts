#!/usr/bin/env node
/**
 Runs the filesystem identity host evidence on this system: the tests of all three Rust crates,
 the build of the native library, and the TypeScript host check, one after another,
 stopping at the first that fails.
 The push checks' `fs-id-linux`, `fs-id-macos` and `fs-id-windows` jobs call it,
 so each of their steps stays one command.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { join, } from 'node:path';

/**
 Root folder of the repository, which every path below is relative to.
 */
const REPOSITORY_DIR = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Runs one program with this process's terminal and waits for it to end.

 @param program - program to start, found on the search path or given as a path

 @param args - words after the program, so each step stays one exact command

 @throws when the program ends with a status other than 0 or by a signal, naming the command
 */
async function runStep({
  program,
  args,
}: {
  readonly program: string;
  readonly args: readonly string[];
},): Promise<void> {
  /**
   Running program, sharing this process's standard streams so its output reaches the job log.
   */
  const child = spawn(
    program,
    args,
    {
      cwd: REPOSITORY_DIR,
      stdio: 'inherit',
    },
  );
  await once(
    child,
    'close',
  );
  if (child.exitCode === 0)
    return;
  /**
   How the program ended, for the error message.
   */
  const ending = child.exitCode === null
    ? `signal ${String(child.signalCode,)}`
    : `exit status ${String(child.exitCode,)}`;
  throw new Error(`${program} ${args.join(' ',)} ended with ${ending}`,);
}

await runStep({
  program: 'cargo',
  args: [
    'test',
    '--locked',
    '--manifest-path',
    'package/fs-id/core-rust/Cargo.toml',
  ],
},);
await runStep({
  program: 'cargo',
  args: [
    'test',
    '--locked',
    '--manifest-path',
    'package/fs-id/c-library/Cargo.toml',
  ],
},);
await runStep({
  program: 'cargo',
  args: [
    'test',
    '--locked',
    '--manifest-path',
    'package/fs-id/cli/Cargo.toml',
  ],
},);
await runStep({
  program: process.execPath,
  args: ['package/fs-id/core/bin/build-rust-library.ts',],
},);
await runStep({
  program: process.execPath,
  args: ['package/fs-id/core/src/host-evidence.ts',],
},);
