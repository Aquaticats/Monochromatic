/**
 The Dylint driver warm step the closure rule needs before any package is checked, and the rustup proxy directory the
 `cargo` that builds the driver must be.

 Imports only `node:` builtins and sibling files that do, because the push-checks closure job runs the warm step with
 the runner's own Node before any dependency is installed.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { rustToolchainChannelFromLock, } from './rust-toolchain-file.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region The paths the warm step reads

/**
 The lock holding the toolchain the library and its driver must be built with.
 */
export const LOCK_PATH = 'chromapm.lock.json';

/**
 The rule whose driver the warm step builds.
 */
export const CLOSURE_RULE = 'rust/avoidable-closure';

/**
 The library folder the closure rule loads, relative to the checkout root.
 */
export const CLOSURE_LIBRARY_PATH = 'package/linter/monochromatic-lint-closure';

/**
 One Rust file of the package the warm step lints, so `--print-config` answers with that package's configuration and the
 rule's library path.
 */
export const WARM_CONFIG_PROBE_FILE = 'package/wg/cli-quicker-exempt/src/main.rs';

/**
 The manifest the warm run lints: the smallest package that exercises the rule, and the one the linter's own ignored host
 test (`host_real_run_over_wg_quicker_exempt`) and the proposal's measurement arms use.
 */
export const WARM_MANIFEST_PATH = 'package/wg/cli-quicker-exempt/Cargo.toml';

/**
 The program that makes a directory of rustup proxies reachable before the repository's shadows.
 */
const PROXY_PROGRAM = 'rustup';

//endregion The paths the warm step reads

//region The rustup proxy directory

/**
 Finds the directory holding the rustup proxies, which is the first `PATH` entry that holds `rustup` itself.

 @param pathValue - a `PATH` value

 @param holdsProgram - whether a directory holds the program

 @returns the first such directory, or {@link NOTHING_FOUND} when `PATH` names none

 @example
 ```ts
 const proxies = await proxyDirectory({ pathValue: process.env.PATH ?? '', holdsProgram });
 ```
 */
export async function proxyDirectory({
  pathValue,
  holdsProgram,
}: {
  readonly pathValue: string;
  readonly holdsProgram: (program: string,) => Promise<boolean>;
},): Promise<Absence<string>> {
  /**
   Every directory on `PATH`, in order.
   */
  const entries = pathValue.split(':',);
  /**
   Whether each directory holds the program, in the same order.
   */
  const held = await Promise.all(entries.map(function testEntry(entry,) {
    return entry === '' ? Promise.resolve(false,) : holdsProgram(join(
      entry,
      PROXY_PROGRAM,
    ),);
  },),);
  /**
   Position of the first directory that holds it.
   */
  const at = held.indexOf(true,);
  if (at === (-1)) return NOTHING_FOUND;
  /**
   The first such directory.
   */
  const found = entries[at];
  return found === undefined ? NOTHING_FOUND : present(found,);
}

/**
 Whether a program is a file at that path.

 @param program - the program's absolute path

 @returns true when the path can be reached

 @example
 ```ts
 await isProgramFile('/usr/bin/rustup');
 ```
 */
export async function isProgramFile(program: string,): Promise<boolean> {
  try {
    await access(program,);
    return true;
  }
  catch (error) {
    void String(error,);
    return false;
  }
}

//endregion The rustup proxy directory

//region The environment the linter and its driver build read

/**
 The environment the linter and its children get: the lock's toolchain, and the rustup proxies first on `PATH`.

 @param baseEnvironment - the environment the step started with

 @param lockText - the whole text of `chromapm.lock.json`

 @param holdsProgram - whether a directory holds the rustup program

 @returns the environment, and whether any rustup proxy directory was found

 @example
 ```ts
 const built = await environmentForLinter({ baseEnvironment: process.env, lockText, holdsProgram: isProgramFile });
 ```
 */
export async function environmentForLinter({
  baseEnvironment,
  lockText,
  holdsProgram,
}: {
  readonly baseEnvironment: NodeJS.ProcessEnv;
  readonly lockText: string;
  readonly holdsProgram: (program: string,) => Promise<boolean>;
},): Promise<{
  readonly environment: NodeJS.ProcessEnv;
  readonly proxiesPresent: boolean
}> {
  /**
   The toolchain the lock installs: the compiler of the library and of its driver.
   */
  const toolchain = rustToolchainChannelFromLock(lockText,);
  /**
   Where the rustup proxies are, or {@link NOTHING_FOUND} when this machine's `PATH` holds none.
   */
  const proxies = await proxyDirectory({
    pathValue: baseEnvironment
      .PATH
      ?? '',
    holdsProgram,
  },);
  /**
   The path the children get, with the proxies first.
   */
  const path = !proxies.present ? (baseEnvironment
    .PATH
    ?? '') : [
      proxies.value,
      baseEnvironment
        .PATH
        ?? '',
    ].join(':',);
  return {
    proxiesPresent: proxies.present,
    environment: {
      ...baseEnvironment,
      RUSTUP_TOOLCHAIN: toolchain,
      PATH: path,
    },
  };
}

/**
 The whole environment the warm run gets, which is the linter's environment minus the offline setting, because the warm
 run is the one that fills the caches its children read offline.

 @param environment - the linter's environment

 @returns the warm run's environment

 @example
 ```ts
 const warm = warmEnvironmentOf({ environment });
 ```
 */
export function warmEnvironmentOf({ environment, }: {
  readonly environment: NodeJS.ProcessEnv;
},): NodeJS.ProcessEnv {
  /**
   The environment with the offline setting removed.
   */
  const warm: NodeJS.ProcessEnv = { ...environment, };
  delete warm.CARGO_NET_OFFLINE;
  return warm;
}

//endregion The environment the linter and its driver build read

//region Warming the driver

/**
 Runs one program and returns its status.

 @param command - program and arguments

 @param environment - the whole environment the child gets

 @param cwd - the directory the child runs in

 @returns the child's exit status, or `1` when the program could not start

 @example
 ```ts
 const status = await runQuiet({ command: ['cargo', 'dylint', '--version'], environment: process.env, cwd: process.cwd() });
 ```
 */
async function runQuiet({
  command,
  environment,
  cwd,
}: {
  readonly command: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
  readonly cwd: string;
},): Promise<number> {
  /**
   The program's name.
   */
  const [program,] = command;
  if (program === undefined) return 1;
  /**
   The started child, which inherits standard error so cargo's own failure text reaches the log.
   */
  const child = spawn(
    program,
    command.slice(1,),
    {
      cwd,
      env: environment,
      stdio: [
        'ignore',
        'ignore',
        'inherit',
      ],
    },
  );
  try {
    await once(
      child,
      'close',
    );
    return child.exitCode ?? 1;
  }
  catch (error) {
    console.error(`lint-monochromatic-lint: could not start ${program}: ${String(error,)}`,);
    return 1;
  }
}

/**
 Builds the driver by running the linter's own warm command: `cargo dylint` over the warm package, with the network
 allowed and the lock's toolchain in the environment.

 @param library - the closure rule's configured library directory

 @param environment - the linter's environment

 @param cwd - the checkout root

 @returns the warm run's exit status

 @example
 ```ts
 const status = await warmDylintDriver({ library: CLOSURE_LIBRARY_PATH, environment, cwd: process.cwd() });
 ```
 */
export async function warmDylintDriver({
  library,
  environment,
  cwd,
}: {
  readonly library: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly cwd: string;
},): Promise<number> {
  return await runQuiet({
    command: [
      'cargo',
      'dylint',
      '--path',
      library,
      '--manifest-path',
      WARM_MANIFEST_PATH,
      '--',
      '--locked',
    ],
    environment: warmEnvironmentOf({ environment, },),
    cwd,
  },);
}

/**
 Reads the lock's text and warms the closure rule's Dylint driver for the box the caller runs on.

 @param cwd - the checkout root

 @param baseEnvironment - the environment the step started with

 @param holdsProgram - whether a directory holds the rustup program

 @param library - the library folder the closure rule loads

 @returns the warm run's exit status, and the environment the linter runs in

 @example
 ```ts
 const warm = await warmClosureDriver({ cwd: process.cwd(), baseEnvironment: process.env, holdsProgram: isProgramFile, library: CLOSURE_LIBRARY_PATH });
 ```
 */
export async function warmClosureDriver({
  cwd,
  baseEnvironment,
  holdsProgram,
  library,
}: {
  readonly cwd: string;
  readonly baseEnvironment: NodeJS.ProcessEnv;
  readonly holdsProgram: (program: string,) => Promise<boolean>;
  readonly library: string;
},): Promise<{
  readonly status: number;
  readonly environment: NodeJS.ProcessEnv;
  readonly proxiesPresent: boolean
}> {
  /**
   The lock's whole text.
   */
  const lockText = await readFile(
    join(
      cwd,
      LOCK_PATH,
    ),
    'utf8',
  );
  /**
   The linter's environment, with the proxies first and the lock's toolchain.
   */
  const built = await environmentForLinter({
    baseEnvironment,
    lockText,
    holdsProgram,
  },);
  /**
   The warm run's exit status.
   */
  const status = await warmDylintDriver({
    library,
    environment: built.environment,
    cwd,
  },);
  return {
    status,
    environment: built.environment,
    proxiesPresent: built.proxiesPresent,
  };
}

//endregion Warming the driver
