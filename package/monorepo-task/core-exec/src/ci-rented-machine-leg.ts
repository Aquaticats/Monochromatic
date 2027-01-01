#!/usr/bin/env node

/**
 What a rented machine does for one leg of the Rust tests: the same steps the job on GitHub has after its checkout, as a
 normal user, because many tests are about permissions the `root` of a fresh machine does not have to ask for
 (doc/decision/ci-provider.md, "What the trial on Google Cloud measured").

 `mvm run-commit` starts it as `root` in the checkout. It then makes a user, gives that user a copy of the checkout and
 starts itself again as that user.

 @example
 ```bash
 PACKAGES='package/fy/cli-rust' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-rented-machine-leg.ts
 ```
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
  userInfo,
} from 'node:os';
import {
  delimiter,
  join,
} from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The user the tests run as.
 */
const RUNNER_USER = 'ci';

/**
 Where that user's checkout is.
 */
const RUNNER_CHECKOUT = `/home/${RUNNER_USER}/checkout`;

/**
 Where `mvm` keeps the tools it prepared, the Rust toolchains among them.
 */
const PREPARED_TOOLS = '/opt/mvm-dev-tools';

/**
 Folder of the step programs, from the root of the checkout.
 */
const STEP_FOLDER = 'package/monorepo-task/core-exec/src';

/**
 The components the crates' tests read, as the job on GitHub names them.
 */
const RUST_COMPONENTS = 'rust-src clippy rustfmt rustc-dev llvm-tools';

/**
 Makes the user and its checkout and starts this program again as that user.

 @example
 ```ts
 await becomeTheRunnerUser();
 ```
 */
async function becomeTheRunnerUser(): Promise<void> {
  /**
   Whether a prepared disk has the user already.
   */
  const known = await runProgram({
    file: 'id',
    args: [RUNNER_USER,],
    cwd: '/',
    captureStdout: true,
    discardStderr: true,
  },);
  if (known.status !== 0) {
    await runProgramOrEnd({
      file: 'useradd',
      args: [
        '--create-home',
        '--shell',
        '/bin/bash',
        RUNNER_USER,
      ],
      cwd: '/',
    },);
  }
  await writeFile(
    '/etc/sudoers.d/ci-runner',
    `${RUNNER_USER} ALL=(ALL) NOPASSWD:ALL\n`,
    { mode: 0o440, },
  );
  await runProgramOrEnd({
    file: 'loginctl',
    args: [
      'enable-linger',
      RUNNER_USER,
    ],
    cwd: '/',
  },);
  await mkdir(
    RUNNER_CHECKOUT,
    { recursive: true, },
  );
  await runProgramOrEnd({
    file: 'rsync',
    args: [
      '--archive',
      '--delete',
      '--exclude=target',
      `${process.cwd()}/`,
      `${RUNNER_CHECKOUT}/`,
    ],
    cwd: '/',
  },);
  // The step that sets up Rust appends to this file and expects a machine that never had it.
  await rm(
    `/home/${RUNNER_USER}/.cargo/config.toml`,
    { force: true, },
  );
  await runProgramOrEnd({
    file: 'chown',
    args: [
      '--recursive',
      `${RUNNER_USER}:${RUNNER_USER}`,
      `/home/${RUNNER_USER}`,
      PREPARED_TOOLS,
    ],
    cwd: '/',
  },);
  /**
   How the leg ended.
   */
  const leg = await runProgram({
    file: 'runuser',
    args: [
      '--user',
      RUNNER_USER,
      '--',
      'env',
      `HOME=/home/${RUNNER_USER}`,
      `PATH=${requiredEnvironment('PATH',)}`,
      `PACKAGES=${requiredEnvironment('PACKAGES',)}`,
      `SHARD=${requiredEnvironment('SHARD',)}`,
      process.execPath,
      join(
        STEP_FOLDER,
        'ci-rented-machine-leg.ts',
      ),
    ],
    cwd: RUNNER_CHECKOUT,
  },);
  throw new StepExitError(leg.status,);
}

/**
 Reads the lines `name=value` a step appended to one of the runner's files.

 @param path - the file

 @returns the values by name

 @example
 ```ts
 await valuesIn('/home/ci/runner-temp/output');
 ```
 */
async function valuesIn(path: string,): Promise<Readonly<Record<string, string>>> {
  return Object.fromEntries((await readFile(
    path,
    'utf8',
  )).split('\n',)
    .filter(function isNamed(line,) {
      return line.includes('=',);
    },)
    .map(function nameAndValue(line,) {
      return [
        line.slice(0, line.indexOf('=',),),
        line.slice(line.indexOf('=',) + 1,),
      ];
    },),);
}

/**
 Ends the leg when the machine carries an account of ours at Google, because the tests, and every package they install,
 could then act with its rights. `mvm` makes its machines without one.

 @example
 ```ts
 await refuseAMachineWithRights();
 ```
 */
async function refuseAMachineWithRights(): Promise<void> {
  /**
   What the machine's own information service says about its accounts.
   */
  const answer = await fetch(
    'http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/',
    { headers: { 'Metadata-Flavor': 'Google', }, },
  );
  /**
   The accounts, empty when it has none.
   */
  const accounts = answer.ok ? (await answer.text()).trim() : '';
  if (accounts !== '')
    failWith({
      message: '::error::This rented machine carries an account of ours at Google, so no test runs on it. `mvm` has to make it with no service account.',
      status: 1,
    },);
  say('rented machine: it carries no account at Google',);
}

/**
 Runs the steps one after another, each seeing what the ones before it gave the runner.

 @example
 ```ts
 await runLeg();
 ```
 */
async function runLeg(): Promise<void> {
  await refuseAMachineWithRights();
  /**
   Where the steps keep what a runner keeps.
   */
  const temporary = join(
    homedir(),
    'runner-temp',
  );
  await mkdir(
    temporary,
    { recursive: true, },
  );
  Object.assign(
    process.env,
    {
      CARGO_HOME: join(homedir(), '.cargo',),
      CI: 'true',
      CONTAINER_LIMIT_DISK_WEIGHT: 'off',
      GITHUB_ACTIONS: 'true',
      GITHUB_WORKSPACE: process.cwd(),
      PATH: [join(homedir(), '.cargo', 'bin',), requiredEnvironment('PATH',),].join(delimiter,),
      RUNNER_ARCH: 'X64',
      RUNNER_OS: 'Linux',
      RUNNER_PLATFORM: 'Linux-X64',
      RUNNER_TEMP: temporary,
      RUSTUP_HOME: join(PREPARED_TOOLS, 'rustup',),
      RUST_COMPONENTS,
      START_LIMIT_MINUTES: '50',
      XDG_RUNTIME_DIR: `/run/user/${String(userInfo().uid,)}`,
    },
  );
  /**
   The step programs in their order on GitHub.
   */
  const steps = [
    'ci-push-checks-rust-tests-prepare-runner.ts',
    'ci-push-checks-system-libraries-install.ts',
    'rust-toolchain-setup.ts',
    'repo-tools-setup.ts',
    'ci-push-checks-rust-tests-changed.ts',
  ];
  for (const step of steps) {
    /**
     The files this step may append to.
     */
    const files = Object.fromEntries([
      'GITHUB_ENV',
      'GITHUB_OUTPUT',
      'GITHUB_PATH',
      'GITHUB_STEP_SUMMARY',
    ].map(function inTemporary(name,) {
      return [
        name,
        join(temporary, name,),
      ];
    },),);
    for (const path of Object.values(files,)) {
      await writeFile(
        path,
        '',
      );
    }
    Object.assign(process.env, files,);
    /**
     When the step began.
     */
    const began = Date.now();
    await runProgramOrEnd({
      file: process.execPath,
      args: [join(STEP_FOLDER, step,),],
      cwd: process.cwd(),
    },);
    say(`rented machine: ${step} took ${String(Math.round((Date.now() - began) / 1000,),)} s`,);
    /**
     What the step handed to the ones after it.
     */
    const output = await valuesIn(join(temporary, 'GITHUB_OUTPUT',),);
    Object.assign(
      process.env,
      await valuesIn(join(temporary, 'GITHUB_ENV',),),
      output.libraries === undefined ? {} : { LIBRARIES: output.libraries, },
      output.tools === undefined ? {} : { TOOLS: output.tools, },
    );
    process.env.PATH = [
      ...(await readFile(join(temporary, 'GITHUB_PATH',), 'utf8',)).split('\n',)
        .filter(Boolean,)
        .reverse(),
      requiredEnvironment('PATH',),
    ].join(delimiter,);
  }
}

await runStep(process.getuid?.() === 0 ? becomeTheRunnerUser : runLeg,);
