#!/usr/bin/env node

/**
 What a rented machine does for one leg of a check: the same steps the check's job on GitHub has after its checkout.
 `mvm run-commit --as-normal-user` starts it in the checkout, as an ordinary user with `sudo`, because many tests are about
 permissions that `root` does not have to ask for (doc/decision/ci-provider.md).

 @example
 ```bash
 CHECK='rust-tests' PACKAGES='package/fy/cli-rust' SHARD='1/1' GITHUB_EVENT_NAME='workflow_dispatch' node package/monorepo-task/core-exec/src/ci-rented-machine-leg.ts
 ```
 */

import {
  mkdir,
  readFile,
  statfs,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
  userInfo,
} from 'node:os';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';

import {
  isRentedCheckId,
  type RentedCheck,
  RENTED_CHECKS,
} from './ci-rented-checks.data.ts';
import {
  PREPARATION_FAILED_STATUS,
  valuesOfRunnerFile,
} from './ci-rented-machine-rules.ts';
import {
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { keepOnlyUbuntusPrograms, } from './ci-rented-machine-keeps-ubuntus-programs.ts';
import { takeTheLimitsOfGitHub, } from './ci-rented-machine-takes-the-limits-of-github.ts';
import { installUbuntuPackages, } from './namespace-machine-setup-machine.ts';

/**
 Where the steps keep what a runner keeps, from the root of the checkout. `mvm` brings a file back from there.
 */
const TEMPORARY = '.cache/ci-runner-temp';

/**
 Where `mvm` keeps the tools it prepared, the Rust toolchains among them.
 */
const PREPARED_TOOLS = '/opt/mvm-dev-tools';

/**
 Where `rustup` and its stand-ins for `cargo`, `rustc` and the others are. Called through them, a program learns its
 toolchain from `RUSTUP_TOOLCHAIN`, which the driver of the closure rule cannot be built without; the links `mvm` puts on
 the search path name the toolchain's own programs instead.
 */
const RUSTUP_PROGRAMS = join(
  PREPARED_TOOLS,
  'rustup-cargo/bin',
);

/**
 The folders of programs of a machine of GitHub, in its order. They come before the folders `mvm` adds.
 */
const SYSTEM_PROGRAMS = [
  '/usr/local/sbin',
  '/usr/local/bin',
  '/usr/sbin',
  '/usr/bin',
  '/sbin',
  '/bin',
] as const;

/**
 Folder of the step programs, from the root of the checkout.
 */
const STEP_FOLDER = 'package/monorepo-task/core-exec/src';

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
 The milliseconds of one second.
 */
const SECOND = 1_000;

/**
 The bytes of one gigabyte.
 */
const GIGABYTE = 1_000_000_000;

/**
 Environment variables by name.
 */
type Variables = Readonly<Record<string, string>>;

/**
 The environment the first step sees, as a runner of GitHub gives it.

 @param temporary - the folder for what the steps keep

 @param rented - the check this machine is rented for

 @returns the variables to add to this process's own

 @example
 ```ts
 firstEnvironment({ temporary: '/work/.cache/ci-runner-temp', rented: RENTED_CHECKS['rust-lint'] }).RUNNER_OS; // 'Linux'
 ```
 */
function firstEnvironment({
  temporary,
  rented,
}: {
  readonly temporary: string;
  readonly rented: RentedCheck;
},): Variables {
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
  /**
   The variables the command line carried to this machine.
   */
  const carried: Record<string, string> = {};
  for (const name of rented.environment ?? []) {
    /**
     The variable's value, absent when the command line did not carry it.
     */
    const value = process.env[name];
    if (value !== undefined) carried[name] = value;
  }
  return {
    ...carried,
    CARGO_HOME: cargoHome,
    CI: 'true',
    CONTAINER_LIMIT_DISK_WEIGHT: 'off',
    GITHUB_ACTIONS: 'true',
    GITHUB_WORKSPACE: process.cwd(),
    PATH: [
      join(
        cargoHome,
        'bin',
      ),
      RUSTUP_PROGRAMS,
      ...SYSTEM_PROGRAMS,
      requiredEnvironment('PATH',),
    ].join(delimiter,),
    RUNNER_ARCH: 'X64',
    RUNNER_OS: 'Linux',
    RUNNER_PLATFORM: 'Linux-X64',
    RUNNER_TEMP: temporary,
    RUNNER_WORKSPACE: dirname(requiredEnvironment('CARGO_HOME',),),
    RUSTUP_HOME: join(
      PREPARED_TOOLS,
      'rustup',
    ),
    RUST_COMPONENTS: rented.components,
    START_LIMIT_MINUTES: rented.startLimitMinutes,
    TOOLS: rented.tools,
    XDG_RUNTIME_DIR: `/run/user/${String(uid,)}`,
  };
}

/**
 Runs one step and reads what it hands to the ones after it, as the runner of GitHub does.

 @param step - the step's program

 @param checks - whether it is the step that checks, whose status is the leg's own

 @param temporary - the folder for what the steps keep

 @param environment - what the steps before it left

 @returns the environment for the next step

 @example
 ```ts
 await runOneStep({ step: 'rust-toolchain-setup.ts', checks: false, temporary: '/work/.cache/ci-runner-temp', environment: {} });
 ```
 */
async function runOneStep({
  step,
  checks,
  temporary,
  environment,
}: {
  readonly step: string;
  readonly checks: boolean;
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
  /**
   How the step ended.
   */
  const { status, } = await runProgram({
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
  /**
   How full the disk is now.
   */
  const {
    blocks,
    bfree,
    bsize,
  } = await statfs(process.cwd(),);
  say(`rented machine: ${step} took ${String(Math.round((Date.now() - began) / SECOND,),)} s, ${String(Math.round(((blocks - bfree) * bsize) / GIGABYTE,),)} GB of the disk are used`,);
  if (status !== 0) throw new StepExitError(checks ? status : PREPARATION_FAILED_STATUS,);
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
    // What every crate of the check needs stands there already.
    ...(tools === undefined ? {} : { TOOLS: `${environment.TOOLS ?? ''} ${tools}`, }),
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
  /**
   The check this machine is rented for.
   */
  const check = requiredEnvironment('CHECK',);
  /**
   The checks it could be.
   */
  const known = Object
    .keys(RENTED_CHECKS,)
    .join(' and ',);
  if (!isRentedCheckId(check,))
    failWith({
      message: `::error::CHECK names ${check}, and a rented machine knows the steps of ${known} only.`,
      status: 1,
    },);
  /**
   What the machine does for it.
   */
  const rented: RentedCheck = RENTED_CHECKS[check];
  await refuseAMachineWithRights();
  /**
   Where the steps keep what a runner keeps.
   */
  const temporary = join(
    process.cwd(),
    TEMPORARY,
  );
  await mkdir(
    temporary,
    { recursive: true, },
  );
  // Where `rustup` looks for toolchains without `RUSTUP_HOME`: a task hands on only the variables it names.
  await runProgramOrEnd({
    file: 'ln',
    args: [
      '--symbolic',
      '--force',
      '--no-dereference',
      join(
        PREPARED_TOOLS,
        'rustup',
      ),
      join(
        homedir(),
        '.rustup',
      ),
    ],
    cwd: process.cwd(),
  },);
  await keepOnlyUbuntusPrograms();
  await takeTheLimitsOfGitHub();
  // What a GitHub machine has on board, as a Namespace machine gets it too.
  await installUbuntuPackages({
    containers: true,
    cwd: process.cwd(),
  },);
  // One after another: each step needs what the one before it left on the machine.
  await [
    ...rented.preparation,
    rented.check,
  ].reduce(
    async function afterTheOneBefore(
      before: Promise<Variables>,
      step: string,
    ): Promise<Variables> {
      return await runOneStep({
        step,
        checks: step === rented.check,
        temporary,
        environment: await before,
      },);
    },
    Promise.resolve(firstEnvironment({
      temporary,
      rented,
    },),),
  );
}

await runStep(runLeg,);
