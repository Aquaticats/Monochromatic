/**
 Fetching and checking the release archive one crate tool publishes, with the checksums file of its release.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  jsonAt,
  rawJsonTextOrEmpty,
  requiredEnvironment,
  runProgramOrEnd,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

//region Fetching one archive

/**
 The download flags every fetch uses: fail on an HTTP error, print nothing but errors, follow redirects.
 */
const CURL_FLAGS = [
  '--fail',
  '--silent',
  '--show-error',
  '--location',
] as const;

/**
 Downloads a file with `curl`.

 @param url - Address to fetch

 @param output - File to write

 @throws {@link StepExitError} With curl's status when the download fails

 @example
 ```ts
 download({ url: 'https://example.invalid/a.tar.gz', output: '/path/a.tar.gz', },);
 ```
 */
export async function download(
  {
    url,
    output,
  }: {
    readonly url: string;
    readonly output: string;
  },
): Promise<void> {
  /**
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  await runProgramOrEnd({
    file: 'curl',
    args: [
      ...CURL_FLAGS,
      ...curlDownloadRetryFlags(),
      '--output',
      output,
      url,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Checks lines of `<sha256>  <file>` with `sha256sum --check`, which prints one `<file>: OK` line per file.

 @param lines - Lines to check; none gives `sha256sum`'s own "no properly formatted checksum lines" failure

 @param cwd - Directory the file names in the lines are relative to

 @throws {@link StepExitError} With status 1 when `sha256sum` rejects a line

 @example
 ```ts
 checkSha256({ lines: [`${sum}  ${archive}`,], },);
 ```
 */
export async function checkSha256(
  {
    lines,
    cwd,
  }: {
    readonly lines: readonly string[];
    readonly cwd: string;
  },
): Promise<void> {
  await runProgramOrEnd({
    file: 'sha256sum',
    args: ['--check',],
    input: lines.map(function lineWithBreak(line: string,) {
      return `${line}\n`;
    },)
      .join('',),
    cwd,
  },);
}

/**
 Fetches the release archive of a crate version and checks it against the checksums file of that release.

 @param lock - Parsed `chromapm.lock.json`

 @param crate - Crate name, whose lock row is `cargo:<crate>`

 @param work - Empty folder to download into

 @param target - Rust target triple of this runner

 @returns Path of the checked archive

 @throws {@link StepExitError} With status 1 when the lock has no row for the crate, or with the status of the failing `curl`
   or `sha256sum`

 @example
 ```ts
 const archive = fetchReleaseArchive({ lock, crate: 'monochromatic-file-enforcer-cli', work, target, },);
 ```
 */
export async function fetchReleaseArchive(
  {
    lock,
    crate,
    work,
    target,
  }: {
    readonly lock: unknown;
    readonly crate: string;
    readonly work: string;
    readonly target: string;
  },
): Promise<string> {
  /**
   Version the lock records for the crate.
   */
  const version = rawJsonTextOrEmpty(jsonAt({
    value: lock,
    keys: [
      'tools',
      `cargo:${crate}`,
      'version',
    ],
  },),);
  if (version === '') {
    sayOnStandardError(
      `::error::repo-tools-setup: chromapm.lock.json has no cargo:${crate} row; run 'chromapm update'`,
    );
    throw new StepExitError(1,);
  }
  /**
   File name of the archive in the release.
   */
  const name = `${crate}-${version}-${target}.tar.gz`;
  /**
   File name of the release's checksums file.
   */
  const sums = `${crate}-${version}-sha256sums.txt`;
  /**
   Where the release's files are.
   */
  const base = `https://github.com/${requiredEnvironment('GITHUB_REPOSITORY',)}/releases/download/${crate}-v${version}`;
  /**
   Where the archive lands.
   */
  const archive = join(
    work,
    name,
  );
  await download({
    url: `${base}/${name}`,
    output: archive,
  },);
  await download({
    url: `${base}/${sums}`,
    output: join(
      work,
      sums,
    ),
  },);
  /**
   Lines of the checksums file; the shell step read them with `grep`.
   */
  const matching = await checksumLinesFor({
    path: join(
      work,
      sums,
    ),
    name,
  },);
  await checkSha256({
    lines: matching,
    cwd: work,
  },);
  return archive;
}

/**
 Reads the lines of a checksums file that end with an archive's file name, as `grep " <name>$"` selects them.

 @param path - Checksums file

 @param name - Archive file name

 @returns The matching lines, none when no line names the archive

 @example
 ```ts
 const lines = checksumLinesFor({ path: sums, name: 'a.tar.gz', },);
 ```
 */
async function checksumLinesFor(
  {
    path,
    name,
  }: {
    readonly path: string;
    readonly name: string;
  },
): Promise<readonly string[]> {
  return (await readFile(
    path,
    'utf8',
  ))
    .split('\n',)
    .filter(function namesArchive(line: string,) {
      return line.endsWith(` ${name}`,);
    },);
}

//endregion Fetching one archive
