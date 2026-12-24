#!/usr/bin/env node

/**
 The "Install cargo-nextest" step of a Windows job of `.github/workflows/push-checks.yml`: cargo-nextest at the version
 `chromapm.lock.json` records, so a Windows job and a developer's machine run one version and the daily update moves
 both.

 The lock holds the version and no Windows archive, so the SHA-256 the archive is checked against is the one the release
 publishes beside it. That catches a damaged or cut-off download, and not a release that was replaced together with its
 checksum file.

 Reads `chromapm.lock.json` from the current directory. Imports only `node:` modules and sibling files that do, because
 the workflow runs it with the runner's Node.

 @example
 ```bash
 RUNNER_TEMP="$RUNNER_TEMP" node package/monorepo-task/core-exec/src/windows-nextest-setup.ts
 ```

 @module
 */

import {
  failWith,
  jsonAt,
  readJsonFile,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  DOWNLOAD_ARGUMENTS,
  installNextestOnWindows,
  releaseAddressOf,
  releaseNameOf,
} from './windows-nextest-install.ts';

//region The lock's row and the runner's target

/**
 File the version is read from, at the repository root.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 Keys of the row that records the nextest version in {@link LOCK_PATH}.
 */
const NEXTEST_VERSION_KEYS = [
  'tools',
  'cargo:cargo-nextest',
  'version',
] as const;

/**
 The CPU part of a release archive's name, by what Node calls the runner's processor.
 */
const TARGET_OF_ARCHITECTURE: ReadonlyMap<string, string> = new Map([
  [
    'x64',
    'x86_64-pc-windows-msvc',
  ],
  [
    'arm64',
    'aarch64-pc-windows-msvc',
  ],
],);

//endregion The lock's row and the runner's target

//region Reading the published checksum

/**
 The SHA-256 one checksum file of a release records for one archive.

 A checksum file holds one line for each archive, as `sha256sum` writes them: the digest, a blank, a star, the name.

 @param text - the checksum file's text

 @param archive - the archive's name

 @returns the digest

 @throws {@link StepExitError} With status 1 when the file records no digest for the archive

 @example
 ```ts
 publishedDigestOf({ text: '${digest} *cargo-nextest-0.9.154-x86_64-pc-windows-msvc.tar.gz', archive });
 ```
 */
export function publishedDigestOf({
  text,
  archive,
}: {
  readonly text: string;
  readonly archive: string;
},): string {
  for (const line of text.split('\n',)) {
    /**
     The line's digest and file name, which blanks separate.
     */
    const [digest, name,] = line.trim()
      .split(' ',)
      .filter(function hasText(word: string,): boolean {
        return word !== '';
      },);
    if ((digest !== undefined) && ((name === `*${archive}`) || (name === archive))) return digest;
  }
  return failWith({
    message: `::error::The checksum file of the nextest release records no SHA-256 for ${archive}, so nothing was installed. It holds: ${text.trim()}`,
    status: 1,
  },);
}

//endregion Reading the published checksum

//region The step

/**
 Installs cargo-nextest at the version the lock records.

 @throws {@link StepExitError} With status 1 when the lock records no version or the runner's processor has no archive,
 or with the failing download's or check's status

 @example
 ```ts
 await installLockedNextest();
 ```
 */
async function installLockedNextest(): Promise<void> {
  /**
   The version the lock records, of any JSON type.
   */
  const version: unknown = jsonAt({
    value: await readJsonFile(LOCK_PATH,),
    keys: NEXTEST_VERSION_KEYS,
  },);
  if (((typeof version) !== 'string') || (version === '')) {
    failWith({
      message: `::error::${LOCK_PATH} records no version of cargo-nextest at .tools."cargo:cargo-nextest".version, so nothing was installed.`,
      status: 1,
    },);
  }
  /**
   The release archive's CPU part for this runner.
   */
  const target = TARGET_OF_ARCHITECTURE.get(process.arch,);
  if (target === undefined) {
    failWith({
      message: `::error::This step installs cargo-nextest on x64 and arm64 Windows runners, and this one is ${process.arch}.`,
      status: 1,
    },);
  }
  /**
   The name the release publishes this version and target under.
   */
  const releaseName = releaseNameOf({
    version,
    target,
  },);
  /**
   The release's checksum file.
   */
  const checksums = await runProgram({
    file: 'curl',
    args: [
      ...DOWNLOAD_ARGUMENTS,
      releaseAddressOf({
        version,
        file: `${releaseName}.sha256`,
      },),
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (checksums.status !== 0) throw new StepExitError(checksums.status,);
  await installNextestOnWindows({
    version,
    target,
    sha256: publishedDigestOf({
      text: checksums.stdout,
      archive: `${releaseName}.tar.gz`,
    },),
    runnerTemp: requiredEnvironment('RUNNER_TEMP',),
  },);
  say(`windows-nextest-setup: installed cargo-nextest ${version} for ${target}`,);
}

//endregion The step

if (import.meta.main) await runStep(installLockedNextest,);
