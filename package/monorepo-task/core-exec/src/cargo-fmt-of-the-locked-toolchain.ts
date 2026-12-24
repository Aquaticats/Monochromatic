#!/usr/bin/env node

/**
 `cargo fmt` with the `rustfmt` of the toolchain `chromapm.lock.json` names: the one definition behind a package's
 `format.rust` and `format.rust.check`, so what one writes the other accepts.

 The `cargo` found on `PATH` runs rustup's default toolchain, and a stable one ignores the layout settings of the root
 `rustfmt.toml`. The version of the `rustfmt` taken is printed, so a log says which one judged the files.

 The working directory is the repository top level. The first argument is the package folder, and the rest goes to
 `cargo fmt`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts package/git-policy/cli.e2e --check
 ```
 */

import {
  execFile,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import { promisify, } from 'node:util';

import { rustToolchainChannelFromLock, } from './rust-toolchain-file.ts';

/**
 The lock holding the toolchain the repository pins.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 `execFile` with a promise result, typed through Node's own adapter contract, because the generic `promisify(execFile)`
 form trips `strict-void-return` (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile,) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program and keeps what it printed.
 */
const run: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 The package folder, and the words for `cargo fmt`.
 */
const [
  packageFolder,
  ...cargoFmtArguments
] = process.argv
  .slice(2,);

if (packageFolder === undefined) {
  throw new Error('cargo-fmt-of-the-locked-toolchain: name the package folder as the first argument, '
    + 'as in package/git-policy/cli.e2e',);
}

/**
 The dated toolchain the lock installs.
 */
const toolchain = rustToolchainChannelFromLock(await readFile(
  LOCK_PATH,
  'utf8',
),);

/**
 That toolchain's own `rustfmt`.
 */
const rustfmt = (await run(
  'rustup',
  [
    'which',
    '--toolchain',
    toolchain,
    'rustfmt',
  ],
))
  .stdout
  .trim();

/**
 What that `rustfmt` calls itself.
 */
const version = (await run(
  rustfmt,
  ['--version',],
))
  .stdout;

process.stdout
  .write(`rustfmt of the toolchain chromapm.lock.json names, ${toolchain}: ${version}`,);

/**
 The formatting run, printing straight to this program's own streams.
 */
const child = spawn(
  'rustup',
  [
    'run',
    toolchain,
    'cargo',
    'fmt',
    ...cargoFmtArguments,
  ],
  {
    cwd: packageFolder,
    stdio: 'inherit',
    env: {
      ...process.env,
      RUSTFMT: rustfmt,
    },
  },
);
await once(
  child,
  'close',
);
process.exitCode = child.exitCode ?? 1;
