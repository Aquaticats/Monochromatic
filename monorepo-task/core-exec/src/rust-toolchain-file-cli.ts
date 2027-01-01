#!/usr/bin/env node

/**
 Writes `package/linter/monochromatic-lint-closure/rust-toolchain.toml` from `chromapm.lock.json`'s `rust` row: the
 compiler the Dylint library `rust/avoidable-closure` is built with, and the name its driver is filed under.

 The generator is one command, `pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file`, which
 `chromapm:update:daily` runs in the same commit as the lock move. The control that fails when the two disagree is
 `rust-toolchain-file.unit.test.ts`; this program writes, and never decides whether the result is right.

 @example
 ```bash
 pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file
 ```
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  RUST_TOOLCHAIN_FILE_PATH,
  rustToolchainChannelFromLock,
  rustToolchainFileText,
} from './rust-toolchain-file.ts';

/**
 What this program reads, writes and reports.
 */
type ToolchainFileWrite = {
  /**
   Repository root the paths are joined onto.
   */
  readonly repository: string;
};

/**
 The repository root: the working directory the target runs in.
 */
const repository = process.cwd();

/**
 Writes the wanted text and returns what changed.

 @param repository - the repository root

 @param text - the text the lock asks for

 @returns `'wrote'` when the file changed, `'unchanged'` when it already held that text

 @example
 ```ts
 const outcome = await writeToolchainFile({ repository, text });
 ```
 */
async function writeToolchainFile({
  repository: root,
  text,
}: ToolchainFileWrite & {
  readonly text: string;
},): Promise<'wrote' | 'unchanged'> {
  /**
   Absolute path of the generated file.
   */
  const path = join(
    root,
    RUST_TOOLCHAIN_FILE_PATH,
  );
  try {
    /**
     What the file held before this run.
     */
    const before = await readFile(
      path,
      'utf8',
    );
    if (before === text) {
      return 'unchanged';
    }
  }
  catch (error) {
    // A file that cannot be read is written, as it was when the read returned no text.
    void String(error,);
  }
  await writeFile(
    path,
    text,
    'utf8',
  );
  return 'wrote';
}

/**
 The lock's whole text.
 */
const lockText = await readFile(
  join(
    repository,
    'chromapm.lock.json',
  ),
  'utf8',
);

/**
 The dated nightly the lock installs, which the file names.
 */
const channel = rustToolchainChannelFromLock(lockText,);

/**
 Whether the file changed.
 */
const outcome = await writeToolchainFile({
  repository,
  text: rustToolchainFileText({ channel, },),
},);

console.log(`chromapm:rust-toolchain-file: ${outcome} ${RUST_TOOLCHAIN_FILE_PATH} (channel ${channel})`,);
