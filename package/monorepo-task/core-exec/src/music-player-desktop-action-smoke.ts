/**
 The binary smoke-test step of `.github/actions/music-player-desktop/action.yml`: prints the binary, checks `--version`,
 compares `--licenses` with the notices job's file and checks the crates the notices name.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

/**
 Whether one line of the notices text starts with the crate name and a version digit, as `grep --extended-regexp
 "^CRATE [0-9]"` checks.

 @param text - Whole notices file text

 @param crate - Crate name to look for

 @returns True when a line begins with `crate` and a space followed by a digit

 @example
 ```ts
 const named = noticesNameCrate({ text: 'slint 1.18.1\n', crate: 'slint', },); // true
 ```
 */
function noticesNameCrate(
  {
    text,
    crate,
  }: {
    readonly text: string;
    readonly crate: string;
  },
): boolean {
  /**
   The line prefix a crate entry has.
   */
  const prefix = `${crate} `;
  for (const line of text.split('\n',)) {
    if (!line.startsWith(prefix,))
      continue;
    /**
     The character after the crate name and space.
     */
    const next = line[prefix.length] ?? '';
    if (('0' <= next) && (next <= '9'))
      return true;
  }
  return false;
}

/**
 Runs the built desktop binary's version, notices and crate checks, the "Smoke test the binary (--version)" step.

 @throws {@link StepExitError} With the failing command's status or 1 when a check failed

 @example
 ```ts
 await smokeTestDesktopBinary();
 ```
 */
export async function smokeTestDesktopBinary(): Promise<void> {
  /**
   The target triple the binary was built for.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner OS identifier.
   */
  const operatingSystem = requiredEnvironment('OS',);
  /**
   The product version the binary must print.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The built binary, with the Windows `.exe` suffix when the job builds Windows.
   */
  const bin = `package/music-player/desktop-app/target/${target}/release/music-player${operatingSystem === 'windows' ? '.exe' : ''}`;
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '-la',
      bin,
    ],
    cwd: process.cwd(),
  },);
  /**
   What `--version` printed.
   */
  const versionRun = await runProgram({
    file: bin,
    args: ['--version',],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (versionRun.status !== 0)
    throw new StepExitError(versionRun.status,);
  /**
   The printed version with the trailing newlines `$(...)` removes.
   */
  const out = withoutTrailingLineBreaks(versionRun.stdout,);
  say(out,);
  if (out !== `music-player ${version}`) {
    say(`::error::Expected 'music-player ${version}' from --version, got '${out}'.`,);
    throw new StepExitError(1,);
  }
  /**
   The notices path relative to the repository root.
   */
  const notices = `notices/music-player-${version}-desktop-third-party-licenses.txt`;
  /**
   Where `--licenses` output is written for the byte comparison.
   */
  const licensesPath = `${runnerTemp}/licenses.txt`;
  /**
   The binary run whose standard output is compared with the notices file.
   */
  const licenseRun = await runProgram({
    file: bin,
    args: ['--licenses',],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (licenseRun.status !== 0)
    throw new StepExitError(licenseRun.status,);
  await writeFile(
    licensesPath,
    licenseRun.stdout,
    'utf8',
  );
  /**
   The status of the byte-for-byte comparison with the notices job's file.
   */
  const comparison = await runProgram({
    file: 'cmp',
    args: [
      notices,
      licensesPath,
    ],
    cwd: process.cwd(),
  },);
  if (comparison.status !== 0) {
    say('::error::music-player --licenses does not print the notices the notices job wrote.',);
    throw new StepExitError(1,);
  }
  /**
   The crate names the notices must mention, with `windows` added on Windows.
   */
  const crates = operatingSystem === 'windows'
    ? 'slint symphonia twox-hash turso_core windows'
    : 'slint symphonia twox-hash turso_core';
  /**
   The notices text read for the crate checks.
   */
  const licenses = await readFile(
    licensesPath,
    'utf8',
  );
  for (const crate of crates.split(' ',)) {
    if (!noticesNameCrate({
      text: licenses,
      crate,
    })) {
      say(`::error::The license notices printed by --licenses do not name the crate ${crate}.`,);
      throw new StepExitError(1,);
    }
  }
  /**
   The notices file's size in bytes, as `wc -c < FILE` prints it.
   */
  const bytes = Buffer.byteLength(
    licenses,
    'utf8',
  );
  say(`--licenses printed ${bytes} bytes naming: ${crates}`,);
}
