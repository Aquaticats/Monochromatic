#!/usr/bin/env node

/**
 What a rented machine does for one leg of the Rust tests: the same steps the job on GitHub has after its checkout.
 `mvm run-commit --as-normal-user` starts it in the checkout, as an ordinary user with `sudo`, because many tests are about
 permissions that `root` does not have to ask for (doc/decision/ci-provider.md).

 @example
 ```bash
 PACKAGES='package/fy/cli-rust' SHARD='1/1' GITHUB_EVENT_NAME='workflow_dispatch' node package/monorepo-task/core-exec/src/ci-rented-machine-leg.ts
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
  join,
} from 'node:path';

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
 The programs `mvm` links into `/usr/local/bin` although Ubuntu brings them too. A machine of GitHub has each of them once,
 and a program of ours that looks in the usual folders without a search path would find another version than its test.
 */
const PROGRAMS_THAT_ARE_THERE_TWICE = [
  'crun',
  'fuse-overlayfs',
  'fusermount3',
  'git',
  'git-lfs',
  'passt',
  'passt.avx2',
  'pasta',
  'pasta.avx2',
  'podman',
  'runc',
  'scp',
  'sftp',
  'ssh',
  'ssh-add',
  'ssh-agent',
  'ssh-keygen',
  'ssh-keyscan',
] as const;

/**
 The settings `mvm` places for the Podman it brings. Ubuntu's Podman would read them too, and start a helper that was
 built without the system's journal.
 */
const SETTINGS_OF_THE_OTHER_PODMAN = [
  'containers.conf',
  'policy.json',
  'registries.conf',
  'storage.conf',
] as const;

/**
 The setting with which Google's Ubuntu asks for packages built for newer processors. The source of the newer Git has none
 of those, so Git would stay as old as Ubuntu's own.
 */
const SETTING_FOR_NEWER_PROCESSORS = '/etc/apt/apt.conf.d/90arch-variant';

/**
 The system's own folders of programs. They come first, as on a machine of GitHub, because tests name programs such as
 `/usr/bin/git`; the folders `mvm` adds bring a Git and a Podman of their own.
 */
const SYSTEM_PROGRAMS = [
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
 The components the crates' tests read, as the job on GitHub names them.
 */
const RUST_COMPONENTS = 'rust-src clippy rustfmt rustc-dev llvm-tools';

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
 The step that tests; those before it prepare the machine.
 */
const TEST_STEP = 'ci-push-checks-rust-tests-changed.ts';

/**
 The step programs in their order on GitHub.
 */
const STEPS = [
  'ci-push-checks-rust-tests-prepare-runner.ts',
  'ci-push-checks-system-libraries-install.ts',
  'rust-toolchain-setup.ts',
  'repo-tools-setup.ts',
  TEST_STEP,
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

 @returns the variables to add to this process's own

 @example
 ```ts
 firstEnvironment('/work/.cache/ci-runner-temp').RUNNER_OS; // 'Linux'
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
 await runOneStep({ step: 'rust-toolchain-setup.ts', temporary: '/work/.cache/ci-runner-temp', environment: {} });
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
  if (status !== 0) throw new StepExitError(step === TEST_STEP ? status : PREPARATION_FAILED_STATUS,);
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
 Takes away what `mvm` brought although Ubuntu has it too, before Ubuntu's packages are installed. `mvm` also puts its own
 Git in the place of `/usr/bin/git`, and Ubuntu's comes back there.

 @example
 ```ts
 await keepOnlyUbuntusPrograms();
 ```
 */
async function keepOnlyUbuntusPrograms(): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'rm',
      '--force',
      '/usr/bin/git',
      SETTING_FOR_NEWER_PROCESSORS,
      ...PROGRAMS_THAT_ARE_THERE_TWICE.map(function linkOf(program,) {
        return `/usr/local/bin/${program}`;
      },),
      ...SETTINGS_OF_THE_OTHER_PODMAN.map(function settingsOf(name,) {
        return `/etc/containers/${name}`;
      },),
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'dpkg-divert',
      '--local',
      '--rename',
      '--remove',
      '/usr/bin/git',
    ],
    cwd: process.cwd(),
  },);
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
  // What a GitHub machine has on board, as a Namespace machine gets it too.
  await installUbuntuPackages({
    containers: true,
    cwd: process.cwd(),
  },);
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

await runStep(runLeg,);
