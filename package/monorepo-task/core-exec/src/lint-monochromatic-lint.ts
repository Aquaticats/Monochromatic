#!/usr/bin/env node

/**
 The root `lint:monochromatic-lint` run: warm the Dylint driver the closure rule `rust/avoidable-closure` loads, then lint
 with the toolchain `chromapm.lock.json` names.

 Two things have to be true before that rule reports a finding, and neither is a person's step:

 - `cargo dylint` builds the library and the driver once per machine and toolchain, and needs the network and `git` while
   it does (`rust-clippy` is cloned when the library names a dated toolchain). The linter itself never fetches, so a driver
   that was never built reads as a skip on every package. This program runs the linter's own warm command first.
 - `cargo dylint` computes the library's toolchain with `RUSTUP_TOOLCHAIN` removed, and the linter's own compiler probe
   reads `rustc` from `PATH`. The rustup proxies first in `PATH` plus the lock's toolchain in `RUSTUP_TOOLCHAIN` make both
   read the compiler the lock installs, which is the one carrying `rustc-dev`.

 The warm is best effort: a warm that fails leaves the linter to report the gap it meets, with the reason in its own
 record, rather than hiding the run behind a step that is not the run.

 @example
 ```bash
 mise run lint:monochromatic-lint -- package/wg/cli-quicker-exempt
 ```
 */

import { spawnSync, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { rustToolchainChannelFromLock, } from './rust-toolchain-file.ts';
import { rustLockDirectoriesForLint, } from './lint-monochromatic-lint-rust-locks.ts';
import { runFetchTask, } from './fetch-rust-dependencies-that-are-missing.ts';

/**
 The linter, found on `PATH` in the mise environment the task runs in.
 */
const LINTER_PROGRAM = 'monochromatic-lint';

/**
 The rule whose driver the warm step builds.
 */
const CLOSURE_RULE = 'rust/avoidable-closure';

/**
 The lock holding the toolchain the library and its driver must be built with.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 One Rust file of the package the warm step lints, so `--print-config` answers with that package's configuration and the
 rule's library path.
 */
const WARM_CONFIG_PROBE_FILE = 'package/wg/cli-quicker-exempt/src/main.rs';

/**
 The manifest the warm run lints: the smallest package that exercises the rule, and the one the linter's own ignored host
 test (`host_real_run_over_wg_quicker_exempt`) and the proposal's measurement arms use.
 */
const WARM_MANIFEST_PATH = 'package/wg/cli-quicker-exempt/Cargo.toml';

/**
 The program that makes a directory of rustup proxies reachable before the repository's shadows.
 */
const PROXY_PROGRAM = 'rustup';

/**
 The rule options `--print-config` answers with, as far as this program reads them.
 */
type PrintedConfig = {
  readonly rules?: Readonly<Record<string, { readonly library?: unknown } | undefined>>;
};

/**
 Finds the directory holding the rustup proxies, which is the first `PATH` entry that holds `rustup` itself.

 The repository's shadows come earlier on the mise `PATH`, and a shadow restores no toolchain for the children `cargo
 dylint` starts; the proxies do, from the library directory's toolchain file.

 @param pathValue - a `PATH` value

 @param holdsProgram - whether a directory holds the program

 @returns the first such directory, or `null` when `PATH` names none

 @example
 ```ts
 const proxies = proxyDirectory(process.env.PATH ?? '', (name) => existsSync(name));
 ```
 */
export function proxyDirectory({
  pathValue,
  holdsProgram,
}: {
  readonly pathValue: string;
  readonly holdsProgram: (program: string,) => boolean;
},): string | null {
  /**
   Every directory on `PATH`, in order.
   */
  const entries = pathValue.split(':',);
  for (const entry of entries) {
    if ((entry !== '') && holdsProgram(join(entry, PROXY_PROGRAM,),)) {
      return entry;
    }
  }
  return null;
}

/**
 Runs one program and returns its status.

 @param command - program and arguments

 @param environment - the whole environment the child gets

 @param streams - what to do with its output

 @returns the child's exit status, or `1` when the program could not start

 @example
 ```ts
 const status = run({ command: ['cargo', 'dylint', '--version'], environment: process.env, streams: 'quiet' });
 ```
 */
function run({
  command,
  environment,
  streams,
}: {
  readonly command: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
  readonly streams: 'inherit' | 'quiet';
},): number {
  /**
   The started child.
   */
  const child = spawnSync(command[0] as string, command.slice(1,), {
    env: environment,
    stdio: streams === 'inherit' ? 'inherit' : ['ignore', 'ignore', 'inherit',],
  },);
  if (child.error !== undefined) {
    console.error(`lint:monochromatic-lint: could not start ${command[0] as string}: ${child.error.message}`,);
    return 1;
  }
  return child.status ?? 1;
}

/**
 The library path the closure rule's configuration names, read from the linter's own `--print-config`.

 @param environment - the environment the linter runs in

 @returns the library path, or `null` when the rule is not configured ou the linter could not be asked

 @example
 ```ts
 const library = closureLibrary(environment);
 ```
 */
function closureLibrary(environment: NodeJS.ProcessEnv,): string | null {
  /**
   The printed configuration, as the linter's stdout.
   */
  const printed = spawnSync(LINTER_PROGRAM, ['--print-config', WARM_CONFIG_PROBE_FILE,], {
    env: environment,
    encoding: 'utf8',
  },);
  if (printed.error !== undefined) {
    console.error(`lint:monochromatic-lint: could not ask ${LINTER_PROGRAM} for its configuration: `
      + printed.error.message,);
    return null;
  }
  if (printed.status !== 0) return null;
  /**
   The rule's options.
   */
  const options = (JSON.parse(printed.stdout,) as PrintedConfig).rules?.[CLOSURE_RULE];
  /**
   The configured library directory.
   */
  const library = options?.library;
  return (typeof library === 'string') && (library !== '') ? library : null;
}

/**
 Builds the driver by running the linter's own warm command: `cargo dylint` over the warm package, with the network
 allowed and the lock's toolchain in the environment.

 @param warm - what the warm needs

 @returns the warm run's exit status

 @example
 ```ts
 const status = warmDriver({ library: 'package/linter/monochromatic-lint-closure', environment });
 ```
 */
function warmDriver({
  library,
  environment,
}: {
  readonly library: string;
  readonly environment: NodeJS.ProcessEnv;
},): number {
  /**
   The warm environment: the same one the linter gets, minus the offline setting, because this step is the run that fills
   the caches its children read offline.
   */
  const warmEnvironment: NodeJS.ProcessEnv = { ...environment };
  delete warmEnvironment.CARGO_NET_OFFLINE;
  return run({
    command: ['cargo', 'dylint', '--path', library, '--manifest-path', WARM_MANIFEST_PATH, '--', '--locked',],
    environment: warmEnvironment,
    streams: 'quiet',
  },);
}

/**
 The repository root: mise names the monorepo root of the checkout it runs in.
 */
const repository = process.env.MISE_MONOREPO_ROOT ?? process.cwd();

/**
 The lock directories this run's linter inputs need fetched before its offline closure check reads the Cargo cache.
 */
const selection = await rustLockDirectoriesForLint({
  args: process.argv.slice(2,),
  cwd: process.cwd(),
},);
await runFetchTask(selection.fetchAll ? {} : { directories: selection.directories, },);

/**
 The lock's whole text.
 */
const lockText = await readFile(join(repository, LOCK_PATH,), 'utf8',);

/**
 The toolchain the lock installs: the compiler of the library and of its driver.
 */
const toolchain = rustToolchainChannelFromLock(lockText,);

/**
 Where the rustup proxies are, or `null` when this machine's `PATH` holds none.
 */
const proxies = proxyDirectory({
  pathValue: process.env.PATH ?? '',
  holdsProgram: function exists(program,) {
    return spawnSync('test', ['-f', program,],).status === 0;
  },
},);

/**
 The environment every child of this run gets: the proxies first, and the lock's toolchain for the probe the linter runs
 itself.
 */
const environment: NodeJS.ProcessEnv = {
  ...process.env,
  RUSTUP_TOOLCHAIN: toolchain,
  PATH: proxies === null ? (process.env.PATH ?? '') : [proxies, process.env.PATH ?? '',].join(':',),
};

if (proxies === null) {
  console.error('lint:monochromatic-lint: no rustup proxy directory on PATH, so the closure rule reads whatever the '
    + 'repository shadows resolve and may skip every package for a missing rustc-dev',);
}

/**
 The closure rule's library directory, or `null` when the rule is not configured.
 */
const library = closureLibrary(environment,);

if (library !== null) {
  /**
   The warm run's exit status.
   */
  const warmStatus = warmDriver({ library, environment, },);
  if (warmStatus !== 0) {
    console.error(`lint:monochromatic-lint: the Dylint driver warm step exited ${String(warmStatus,)}; the lint run `
      + 'continues, and the closure rule reports the gap it meets beside its findings',);
  }
}

process.exitCode = run({
  command: [LINTER_PROGRAM, ...process.argv.slice(2,),],
  environment,
  streams: 'inherit',
},);
