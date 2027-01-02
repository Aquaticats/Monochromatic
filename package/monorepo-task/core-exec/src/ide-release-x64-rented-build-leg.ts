/**
 The build leg of the x64 IDE release on a rented machine: the release image, the bundle, the notices and archive, and
 the checks that need the build tree. What comes back is checked again on the GitHub machine.

 Imports only `node:` and sibling files that need no installed package.

 @module
 */

import {
  homedir,
} from 'node:os';
import { join, } from 'node:path';

import {
  afterStep,
  runStepProgram,
  stepPathOf,
} from './ide-release-x64-rented-steps.ts';
import {
  RENTED_LEG_CACHE,
} from './ide-release-x64-rented-machines.ts';
import {
  failWith,
  requiredEnvironment,
  runProgramOrEnd,
} from './github-actions-step-support.ts';

/**
 Bounds the task containers to this machine.

 @param environment - The variables the build leg has so far

 @returns The variables with the container CPU and memory bounds

 @example
 ```ts
 await environmentWithContainerBound(environment);
 ```
 */
async function environmentWithContainerBound(environment: Readonly<Record<string, string>>,): Promise<Record<string, string>> {
  /**
   What the container bound step left.
   */
  const step = await runStepProgram({
    program: 'package/ide/app/bin/container-bounds-for-ci-runner.ts',
    cwd: process.cwd(),
    environment,
  },);
  /**
   The outputs the container bound step wrote.
   */
  const { outputs, } = step;
  return {
    ...afterStep({
      environment,
      result: step,
    },),
    CONTAINER_CPUS: outputs.cpus
      ?? failWith({
        message: '::error::container-bounds-for-ci-runner.ts wrote no cpus output, so the build containers cannot be bounded.',
        status: 1,
      },),
    CONTAINER_MEMORY: outputs.memory
      ?? failWith({
        message: '::error::container-bounds-for-ci-runner.ts wrote no memory output, so the build containers cannot be bounded.',
        status: 1,
      },),
  };
}

/**
 Installs the host tools the checks of the built files need.

 @param environment - The variables the build leg has so far

 @example
 ```ts
 await installHostTools(environment);
 ```
 */
async function installHostTools(environment: Readonly<Record<string, string>>,): Promise<void> {
  /**
   The checkout root all steps run in.
   */
  const cwd = process.cwd();
  await runStepProgram({
    program: stepPathOf('apt-get-update-for-ubuntu-package-lists.ts',),
    cwd,
    environment,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      'install',
      '--yes',
      '--no-install-recommends',
      'libfontconfig1',
      'desktop-file-utils',
      'binutils',
      'file',
    ],
    cwd,
    env: environment,
  },);
  /**
   Where the bundle check keeps its scratch, which refuses a folder open to group or others.
   */
  const scratchRoot = join(
    environment.HOME ?? homedir(),
    'temp',
    'agent',
  );
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '--parents',
      scratchRoot,
    ],
    cwd,
    env: environment,
  },);
  await runProgramOrEnd({
    file: 'chmod',
    args: [
      '700',
      scratchRoot,
    ],
    cwd,
    env: environment,
  },);
}

/**
 The build of the executable, its checks that need the build tree, the notices and the archive.

 @param environment - The variables the build leg has so far

 @example
 ```ts
 await buildAndPackage(environment);
 ```
 */
async function buildAndPackage(environment: Readonly<Record<string, string>>,): Promise<void> {
  /**
   The checkout root all steps run in.
   */
  const cwd = process.cwd();
  await runProgramOrEnd({
    file: 'pants',
    args: [
      '--no-pantsd',
      'export-codegen',
      '//package/ide/app:image.release',
    ],
    cwd,
    env: environment,
  },);
  await runStepProgram({
    program: stepPathOf('record-rust-toolchain-of-container-image.ts',),
    args: ['localhost/monochromatic/ide-release',],
    cwd,
    environment,
  },);
  await runProgramOrEnd({
    file: 'pants',
    args: [
      '--no-pantsd',
      'export-codegen',
      '//package/ide/app:bundle',
    ],
    cwd,
    env: environment,
  },);
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '--format=long',
      environment.PROGRAM ?? '',
    ],
    cwd,
    env: environment,
  },);
  await runProgramOrEnd({
    file: 'df',
    args: [
      '--human-readable',
      '/',
    ],
    cwd,
    env: environment,
  },);
  await runStepProgram({
    program: stepPathOf('check-tracked-files-unchanged.ts',),
    args: ['package/ide/app/Cargo.lock',],
    cwd,
    environment,
  },);
  await runProgramOrEnd({
    file: 'pants',
    args: [
      '--no-pantsd',
      'export-codegen',
      '//package/ide/app:inspect.no-software-renderer',
    ],
    cwd,
    env: environment,
  },);
  await runProgramOrEnd({
    file: 'pants',
    args: [
      '--no-pantsd',
      'export-codegen',
      '//package/ide/app:linked-crates',
    ],
    cwd,
    env: environment,
  },);
  await runProgramOrEnd({
    file: 'pants',
    args: [
      '--no-pantsd',
      'run',
      '//:node',
      '--',
      'bin/inspect-bundle.ts',
    ],
    cwd: join(
      cwd,
      'package/ide/app',
    ),
    env: {
      ...environment,
      usage_only: 'inventory,license-texts,crate-licenses',
    },
  },);
  /**
   The released version the notices and the archive carry.
   */
  const version = environment.VERSION ?? '';
  await runStepProgram({
    program: stepPathOf('write-license-notices-of-program.ts',),
    cwd,
    environment: {
      ...environment,
      FIRST_LINE_PREFIX: `Monochromatic IDE ${version} carries `,
      NOTICES_FILE: join(
        environment.RUNNER_TEMP ?? '',
        'ide-assets',
        `ide-${version}-third-party-licenses.txt`,
      ),
    },
  },);
  await runStepProgram({
    program: stepPathOf('ide-release-archive.ts',),
    args: ['package',],
    cwd,
    environment,
  },);
}

/**
 Runs the build leg: the release image, the bundle, the notices and archive, and the checks that need the build tree.

 @param start - The variables the leg starts with

 @example
 ```ts
 await runBuildLeg(initialEnvironment());
 ```
 */
export async function runBuildLeg(start: Readonly<Record<string, string>>,): Promise<void> {
  /**
   The checkout root all steps run in.
   */
  const cwd = process.cwd();
  /**
   The released version.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   Where the leg keeps its runner files and the files it brings back.
   */
  const runFolder = join(
    cwd,
    RENTED_LEG_CACHE,
  );
  /**
   The variables the build leg starts with.
   */
  const startEnvironment: Readonly<Record<string, string>> = {
    ...start,
    ARCH: 'x64',
    CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024',
    CONTAINER_LIMIT_DISK_WEIGHT: 'off',
    EXPECTED_NEEDED: 'ld-linux-x86-64.so.2 libc.so.6 libfontconfig.so.1 libgcc_s.so.1 libm.so.6',
    GLIBC_FLOOR: '2.39',
    IDE_RELEASE: '1',
    MACHINE: 'x86_64',
    PROGRAM: 'package/ide/app/dist/monochromatic-ide',
    RUNNER_TEMP: runFolder,
    TOOLCHAIN_FILE: join(
      runFolder,
      'ide-meta',
      'rustc-x64.txt',
    ),
    VERSION: version,
  };
  await runStepProgram({
    program: stepPathOf('check-runner-architecture.ts',),
    cwd,
    environment: startEnvironment,
  },);
  await installHostTools(startEnvironment,);
  /**
   The variables after the task containers are bounded.
   */
  const environment = await environmentWithContainerBound(startEnvironment,);
  await buildAndPackage(environment,);
}
