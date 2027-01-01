#!/usr/bin/env node

/**
 What a rented machine does for one leg of the Rust tests: the same steps the job on GitHub has after its checkout, as a
 normal user, because many tests are about permissions the `root` of a fresh machine does not have to ask for
 (doc/decision/ci-provider.md, "What the trial on Google Cloud measured").

 `mvm run-commit` starts it as `root` in the checkout. It then makes a user, gives that user a copy of the checkout and
 starts itself again as that user.

 @example
 ```bash
 PACKAGES='package/fy/cli-rust' SHARD='1/1' GITHUB_EVENT_NAME='workflow_dispatch' node package/monorepo-task/core-exec/src/ci-rented-machine-leg.ts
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

import { valuesOfRunnerFile, } from './ci-rented-machine-rules.ts';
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
      `GITHUB_EVENT_NAME=${requiredEnvironment('GITHUB_EVENT_NAME',)}`,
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
 The runner's files a step may append to.
 */
const RUNNER_FILES = [
  'GITHUB_ENV',
  'GITHUB_OUTPUT',
  'GITHUB_PATH',
  'GITHUB_STEP_SUMMARY',
] as const;

/**
 The step programs in their order on GitHub.
 */
const STEPS = [
  'ci-push-checks-rust-tests-prepare-runner.ts',
  'ci-push-checks-system-libraries-install.ts',
  'rust-toolchain-setup.ts',
  'repo-tools-setup.ts',
  'ci-push-checks-rust-tests-changed.ts',
] as const;

/**
 The milliseconds of one second.
 */
const SECOND = 1_000;

/**
 Environment variables by name.
 */
type Variables = Readonly<Record<string, string>>;

/**
 The environment the first step sees, as a runner of GitHub gives it.

 @param temporary - the folder for what the steps keep

 @returns the variables to add to this process's own

 @example
 ```ts
 firstEnvironment('/home/ci/runner-temp').RUNNER_OS; // 'Linux'
 ```
 */
function firstEnvironment(temporary: string,): Variables {
  /**
   The user's own Cargo folder.
   */
  const cargoHome = join(
    homedir(),
    '.cargo',
  );
  /**
   Number of the user, which names its runtime folder.
   */
  const { uid, } = userInfo();
  return {
    CARGO_HOME: cargoHome,
    CI: 'true',
    CONTAINER_LIMIT_DISK_WEIGHT: 'off',
    GITHUB_ACTIONS: 'true',
    GITHUB_WORKSPACE: process.cwd(),
    PATH: `${join(
      cargoHome,
      'bin',
    )}${delimiter}${requiredEnvironment('PATH',)}`,
    RUNNER_ARCH: 'X64',
    RUNNER_OS: 'Linux',
    RUNNER_PLATFORM: 'Linux-X64',
    RUNNER_TEMP: temporary,
    RUSTUP_HOME: join(
      PREPARED_TOOLS,
      'rustup',
    ),
    RUST_COMPONENTS,
    START_LIMIT_MINUTES: '50',
    XDG_RUNTIME_DIR: `/run/user/${String(uid,)}`,
  };
}

/**
 Runs one step and reads what it hands to the ones after it, as the runner of GitHub does.

 @param step - the step's program

 @param temporary - the folder for what the steps keep

 @param environment - what the steps before it left

 @returns the environment for the next step

 @example
 ```ts
 await runOneStep({ step: 'rust-toolchain-setup.ts', temporary: '/home/ci/runner-temp', environment: {} });
 ```
 */
async function runOneStep({
  step,
  temporary,
  environment,
}: {
  readonly step: string;
  readonly temporary: string;
  readonly environment: Variables;
},): Promise<Variables> {
  /**
   Where each of the runner's files is.
   */
  const files: Variables = Object.fromEntries(RUNNER_FILES.map(function inTemporary(name,) {
    return [
      name,
      join(
        temporary,
        name,
      ),
    ];
  },),);
  await Promise.all(Object.values(files,)
    .map(async function emptied(path,) {
      await writeFile(
        path,
        '',
      );
    },),);
  /**
   When the step began.
   */
  const began = Date.now();
  await runProgramOrEnd({
    file: process.execPath,
    args: [join(
      STEP_FOLDER,
      step,
    ),],
    cwd: process.cwd(),
    env: {
      ...environment,
      ...files,
    },
  },);
  say(`rented machine: ${step} took ${String(Math.round((Date.now() - began) / SECOND,),)} s`,);
  /**
   What the step wrote into each file, in the order of their names.
   */
  const [
    variables = '',
    output = '',
    folders = '',
  ] = await Promise.all(RUNNER_FILES.map(async function textOf(name,) {
    return await readFile(
      join(
        temporary,
        name,
      ),
      'utf8',
    );
  },),);
  /**
   The step's outputs by name.
   */
  const {
    libraries,
    tools,
  } = valuesOfRunnerFile(output,);
  return {
    ...environment,
    ...valuesOfRunnerFile(variables,),
    ...(libraries === undefined ? {} : { LIBRARIES: libraries, }),
    ...(tools === undefined ? {} : { TOOLS: tools, }),
    // A folder added later stands in front of those added before it.
    PATH: [
      ...folders.split('\n',)
        .filter(Boolean,)
        .toReversed(),
      environment.PATH ?? '',
    ].join(delimiter,),
  };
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
  // One after another: each step needs what the one before it left on the machine.
  await STEPS.reduce(
    async function afterTheOneBefore(
      before: Promise<Variables>,
      step,
    ): Promise<Variables> {
      return await runOneStep({
        step,
        temporary,
        environment: await before,
      },);
    },
    Promise.resolve(firstEnvironment(temporary,),),
  );
}

await runStep(process.getuid?.() === 0 ? becomeTheRunnerUser : runLeg,);
