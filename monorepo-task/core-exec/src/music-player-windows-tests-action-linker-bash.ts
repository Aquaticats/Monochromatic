/**
 The linker-output and bash version-check steps of `.github/actions/music-player-windows-tests/action.yml`.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  cargoManifestVersion,
  firstLowercaseWord,
} from './music-player-release-action-support.ts';

/**
 The desktop crate folder the window steps ran in.
 */
const APP_FOLDER = join(
  process.cwd(),
  'package/music-player/desktop-app',
);

/**
 How many bytes of the linker arguments the step prints.
 */
const LINKER_HEAD_BYTES = 400;

/**
 Prints the linker rustc ran and checks it against the target's rule, the "Print the linker rustc ran" step.

 @throws {@link StepExitError} With the failing command's status or 1 when a check failed

 @example
 ```ts
 await printWindowsLinker();
 ```
 */
export async function printWindowsLinker(): Promise<void> {
  /**
   The target triple whose linker rule applies.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner temporary folder that holds `link-args.txt`.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The job's flavor, `gnu` for the MinGW target.
   */
  const flavor = requiredEnvironment('FLAVOR',);
  /**
   Where `cargo rustc --print link-args` writes its output.
   */
  const linkArgs = `${runnerTemp}/link-args.txt`;
  /**
   The cargo rustc run that prints the linker command.
   */
  const linkRun = await runProgram({
    file: 'cargo',
    args: [
      'rustc',
      '--locked',
      '--target',
      target,
      '--bin',
      'music-player',
      '--',
      '--print',
      'link-args',
    ],
    cwd: APP_FOLDER,
    captureStdout: true,
  },);
  if (linkRun.status !== 0)
    throw new StepExitError(linkRun.status,);
  await writeFile(
    linkArgs,
    linkRun.stdout,
    'utf8',
  );
  /**
   The first 400 bytes of the linker output.
   */
  const headBytes = Buffer.from(
    linkRun.stdout,
    'utf8',
  )
    .subarray(
    0,
    LINKER_HEAD_BYTES,
    );
  process.stdout
    .write(headBytes,);
  process.stdout
    .write('\n',);
  /**
   The whole linker output for the checks.
   */
  const text = linkRun.stdout;
  /**
   The lowercased first word of the first line.
   */
  const first = firstLowercaseWord(text,);
  if (first.includes('lld',)) {
    say(`::error::rustc linked with lld: ${first}`,);
    throw new StepExitError(1,);
  }
  if (flavor === 'gnu') {
    if (!text.includes('-fuse-ld=bfd',))
      throw new StepExitError(1,);
    if (!text.includes('--subsystem,windows',))
      throw new StepExitError(1,);
  }
  else if (!text.toLowerCase()
    .includes('/subsystem:windows',)) {
    throw new StepExitError(1,);
  }
  say('the linker was told to build a GUI-subsystem program',);
}

/**
 Checks the Windows binary's `--version` and bad-argument output under bash, the "Run the binary (--version and a bad
 argument, bash)" step.

 @throws {@link StepExitError} With the binary's status or 1 when a check failed

 @example
 ```ts
 await runBashVersionChecks();
 ```
 */
export async function runBashVersionChecks(): Promise<void> {
  /**
   The target triple whose debug executable is checked.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner temporary folder that holds the captured output files.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The debug executable path relative to the desktop crate folder.
   */
  const exe = `target/${target}/debug/music-player.exe`;
  /**
   The `Cargo.toml` version text for the expected line.
   */
  const manifest = await readFile(
    join(
      APP_FOLDER,
      'Cargo.toml',
    ),
    'utf8',
  );
  /**
   The exact line `--version` must print.
   */
  const expected = `music-player ${cargoManifestVersion(manifest,)}`;
  /**
   What the binary printed on standard output.
   */
  const versionRun = await runProgram({
    file: exe,
    args: ['--version',],
    captureStdout: true,
    cwd: APP_FOLDER,
  },);
  if (versionRun.status !== 0)
    throw new StepExitError(versionRun.status,);
  /**
   The printed line with the trailing newlines `$(...)` removes.
   */
  const out = withoutTrailingLineBreaks(versionRun.stdout,);
  say(`pipe: ${out}`,);
  if (out !== expected)
    throw new StepExitError(1,);
  /**
   The file that receives a second `--version` output.
   */
  const versionFile = `${runnerTemp}/version-stdout.txt`;
  /**
   The second version run, whose output is written to the comparison file.
   */
  const fileRun = await runProgram({
    file: exe,
    args: ['--version',],
    cwd: APP_FOLDER,
    captureStdout: true,
  },);
  if (fileRun.status !== 0)
    throw new StepExitError(fileRun.status,);
  await writeFile(
    versionFile,
    fileRun.stdout,
    'utf8',
  );
  /**
   The file's text.
   */
  const fileText = fileRun.stdout;
  say(`file: ${withoutTrailingLineBreaks(fileText,)}`,);
  if (withoutTrailingLineBreaks(fileText.replaceAll(
    '\r',
    '',
  ),) !== expected)
    throw new StepExitError(1,);
  /**
   The file that receives the bad argument's standard output.
   */
  const badStdout = `${runnerTemp}/bad-stdout.txt`;
  /**
   The file that receives the bad argument's standard error.
   */
  const badStderr = `${runnerTemp}/bad-stderr.txt`;
  /**
   What the bad argument run left behind.
   */
  const badRun = await runProgram({
    file: exe,
    args: ['--no-such-option',],
    cwd: APP_FOLDER,
    captureStdout: true,
    captureStderr: true,
  },);
  await writeFile(
    badStdout,
    badRun.stdout,
    'utf8',
  );
  await writeFile(
    badStderr,
    badRun.stderr,
    'utf8',
  );
  say(`bad argument exit status: ${badRun.status}`,);
  /**
   The bad argument's standard error text.
   */
  const errorText = badRun.stderr;
  process.stdout
    .write(errorText,);
  if (badRun.status !== 2)
    throw new StepExitError(1,);
  if (!errorText.includes('no-such-option',))
    throw new StepExitError(1,);
}
