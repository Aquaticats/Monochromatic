#!/usr/bin/env node

/**
 The "Record the toolchain of the build image" step of a release build: runs a bounded Podman container of the image
 that will compile the release, fails unless its compiler targets the runner's machine, and writes its
 `rustc --version` line to a file for the release notes.

 The containers carry the same kinds of limits the build tasks pass (CPU, memory, processes, open files), so a runner
 that refuses one of them fails here and not far into the build. `podman --version` is printed first, for the log.

 The one argument is the image. Reads `CONTAINER_MEMORY`, `CONTAINER_CPUS`, `CONTAINER_EXTRA_OPTIONS` (further options,
 split on whitespace), `MACHINE` and `TOOLCHAIN_FILE` (where the version line goes).

 It imports `rustc-host.ts` and `shell-word-splitting.ts`, which Node before 24 cannot parse, so run it after the step
 that installs the pinned Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/record-rust-toolchain-of-container-image.ts localhost/monochromatic/ide-release
 ```
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { rustcHost, } from './rustc-host.ts';
import { wordsOf, } from './shell-word-splitting.ts';

/**
 The open-file limit of the probe that runs the three version commands, soft and hard.
 */
const OPEN_FILE_LIMIT = 4_096;

/**
 The limits of each probe container that the workflow gives in variables: memory, CPUs and the further options of
 `CONTAINER_EXTRA_OPTIONS`, the process limit among them.

 @returns One argument per limit

 @throws {@link StepExitError} With status 1 when the memory or CPU variable is not set

 @example
 ```ts
 const limits = runLimitArguments(); // ['--memory=12g', '--cpus=4', '--pids-limit=1024']
 ```
 */
function runLimitArguments(): readonly string[] {
  return [
    `--memory=${requiredEnvironment('CONTAINER_MEMORY',)}`,
    `--cpus=${requiredEnvironment('CONTAINER_CPUS',)}`,
    ...wordsOf(process.env
      .CONTAINER_EXTRA_OPTIONS
      ?? '',),
  ];
}

await runStep(async function recordRustToolchain(): Promise<void> {
  /**
   The image that compiles the release.
   */
  const image = process.argv[2]
    ?? failWith({
      message: '::error::No image was named. Pass the image that compiles the release as the argument of this step.',
      status: 1,
    },);
  await runProgramOrEnd({
    file: 'podman',
    args: ['--version',],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'podman',
    args: [
      'run',
      '--rm',
      '--network=none',
      '--security-opt',
      'label=disable',
      ...runLimitArguments(),
      '--ulimit',
      `nofile=${String(OPEN_FILE_LIMIT,)}:${String(OPEN_FILE_LIMIT,)}`,
      image,
      'sh',
      '-c',
      'rustc --version --verbose && cargo --version && cargo-about --version',
    ],
    cwd: process.cwd(),
  },);
  /**
   The compiler's long version report, whose first line is what `rustc --version` prints.
   */
  const report = await runProgram({
    file: 'podman',
    args: [
      'run',
      '--rm',
      '--network=none',
      ...runLimitArguments(),
      '--security-opt',
      'label=disable',
      image,
      'rustc',
      '--version',
      '--verbose',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (report.status !== 0)
    throw new StepExitError(report.status,);
  /**
   The target the compiler builds for by default.
   */
  const host = rustcHost(report.stdout,);
  say(`rustc host triple: ${host}`,);
  /**
   The target a native build of this runner has.
   */
  const expected = `${requiredEnvironment('MACHINE',)}-unknown-linux-gnu`;
  if (host !== expected) {
    say(`::error::The build image compiles for '${host}', expected '${expected}'.`,);
    throw new StepExitError(1,);
  }
  /**
   Where the release job's notes read the compiler version from.
   */
  const file = requiredEnvironment('TOOLCHAIN_FILE',);
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  await writeFile(
    file,
    `${report.stdout
      .split('\n',)[0]
      ?? ''}\n`,
    'utf8',
  );
  await runProgramOrEnd({
    file: 'df',
    args: [
      '--human-readable',
      '/',
    ],
    cwd: process.cwd(),
  },);
},);
