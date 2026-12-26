/**
 The release files of a public music-player release, fetched as a stranger would: the asset list from the public release
 page over HTTPS with no token, each file from its public download address, the SHA-256 of every file against the
 release's `SHA256SUMS`, and each file's GitHub build attestation through `gh attestation verify`.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  pathFacts,
  runProgram,
  say,
} from './github-actions-step-support.ts';
import {
  arrivedAtHttp200,
  downloadPublicFile,
  HTTP_OK_STATUS,
  probeHttp,
} from './music-player-release-public-http.ts';
import {
  type ReleaseCheckFailure,
  recordFailure,
} from './music-player-release-public-result.ts';
import {
  CHECKSUMS_RELEASE_FILE,
} from './music-player-release-platforms.ts';

/**
 Length of a SHA-256 digest in hexadecimal characters.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Longest piece of a tool's error output kept in one failure message.
 */
const MAXIMUM_ERROR_TEXT_LENGTH = 400;

/**
 Shortens captured tool output for one line of a failure message.

 @param text - Captured output

 @returns One line of at most {@link MAXIMUM_ERROR_TEXT_LENGTH} characters

 @example
 ```ts
 const detail = shortErrorText(stderr);
 ```
 */
function shortErrorText(text: string,): string {
  /**
   The output with its line breaks turned into spaces.
   */
  const oneLine = text.trim()
    .replaceAll('\n', ' ',);
  return oneLine.length <= MAXIMUM_ERROR_TEXT_LENGTH
    ? oneLine
    : `${oneLine.slice(0, MAXIMUM_ERROR_TEXT_LENGTH,)}...`;
}

/**
 The asset names the public release page lists for one tag.

 @param repo - Repository in `owner/name` form

 @param tag - Release tag

 @param workDir - Scratch folder for the fetched page

 @param failures - Failure list the check collects into

 @returns The asset names, or undefined when the page did not answer 200

 @example
 ```ts
 const names = await publishedAssetNames({ repo, tag, workDir, failures });
 ```
 */
async function publishedAssetNames(
  {
    repo,
    tag,
    workDir,
    failures,
  }: {
    readonly repo: string;
    readonly tag: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<readonly string[] | undefined> {
  /**
   The public page that lists the release's expanded assets.
   */
  const url = `https://github.com/${repo}/releases/expanded_assets/${tag}`;
  /**
   File the page is written into.
   */
  const pagePath = join(
    workDir,
    'expanded-assets.html',
  );
  const answer = await probeHttp({
    url,
    scratchFile: pagePath,
    cwd: workDir,
  },);
  if ((answer.httpStatus !== HTTP_OK_STATUS) || (answer.exitStatus !== 0)) {
    /**
     Curl's own explanation, when the request never got an HTTP status.
     */
    const transport = answer.exitStatus === 0
      ? ''
      : ` (curl exit ${String(answer.exitStatus,)}: ${shortErrorText(answer.stderr,)})`;
    recordFailure(failures, `The public release page ${url} answered HTTP ${String(answer.httpStatus,)}${transport}; expected 200. A release of ${tag} does not exist publicly, or the repository name is wrong.`,);
    return undefined;
  }
  /**
   The expanded assets page text.
   */
  const page = await readFile(
    pagePath,
    'utf8',
  );
  /**
   Asset names in links to this tag's download addresses.
   */
  const names = new Set<string>();
  /**
   Where the next download address begins.
   */
  let at = 0;
  while (at >= 0) {
    at = page.indexOf('/releases/download/', at,);
    if (at < 0) break;
    /**
     One link's download path and file name.
     */
    const match = page.slice(at,)
      .match(/^\/releases\/download\/[^/"]+\/([^"/?#]+)/u,);
    if (match === null) {
      at += 1;
      continue;
    }
    names.add(decodeURIComponent(match[1] ?? '',),);
    at += match[0].length;
  }
  return [...names,].toSorted();
}

/**
 Parses one line of a `SHA256SUMS` file.

 @param line - One line without its line break

 @returns The digest and name, or the problem

 @example
 ```ts
 const parsed = parseChecksumLine('a'.repeat(64) + '  music-player-0.2.0-linux-x64.tar.gz');
 ```
 */
export function parseChecksumLine(line: string,): {
  /**
   Digest recorded on the line, lowercase hexadecimal.
   */
  readonly digest?: string;
  /**
   File name recorded on the line.
   */
  readonly name?: string;
  /**
   Why the line is not a checksum line, when it is not.
   */
  readonly problem?: string;
} {
  /**
   Where the two spaces separate digest and name.
   */
  const separator = line.indexOf('  ',);
  if (separator < 0) return { problem: 'is not "<sha256>  <file name>"', };
  /**
   Digest part of the line.
   */
  const digest = line.slice(
    0,
    separator,
  );
  /**
   File name part of the line.
   */
  const name = line.slice(separator + 2,);
  if ((digest.length !== SHA256_HEX_LENGTH) || (!/^[0-9a-f]+$/u.test(digest,))) {
    return { problem: `has a digest that is not ${String(SHA256_HEX_LENGTH,)} lowercase hex characters`, };
  }
  if (name === '') return { problem: 'has no file name', };
  return {
    digest,
    name,
  };
}

/**
 The SHA-256 of one file as lowercase hex.

 @param path - File to hash

 @returns Its digest

 @example
 ```ts
 const digest = await sha256File('assets/a');
 ```
 */
async function sha256File(path: string,): Promise<string> {
  return createHash('sha256',)
    .update(await readFile(path,),)
    .digest('hex',);
}

/**
 Compares the downloaded release files with `SHA256SUMS`, naming every file whose digest differs and every entry that
 does not match the downloaded set.

 @param downloads - Folder holding the downloaded release files

 @param expected - File names the release publishes, `SHA256SUMS` included

 @param failures - Failure list the check collects into

 @example
 ```ts
 await compareDownloadedFiles({ downloads, expected, failures });
 ```
 */
async function compareDownloadedFiles(
  {
    downloads,
    expected,
    failures,
  }: {
    readonly downloads: string;
    readonly expected: readonly string[];
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<void> {
  /**
   Path of `SHA256SUMS`.
   */
  const sumsPath = join(
    downloads,
    CHECKSUMS_RELEASE_FILE,
  );
  if (!(await pathFacts(sumsPath,)).isFile) {
    recordFailure(failures, `${CHECKSUMS_RELEASE_FILE} was not downloaded, so the release files could not be compared with their recorded SHA-256.`,);
    return;
  }
  /**
   Lines of `SHA256SUMS`.
   */
  const lines = (await readFile(
    sumsPath,
    'utf8',
  )).split('\n',)
    .filter(function notEmpty(line: string,): boolean {
      return line !== '';
    },);
  /**
   Recorded digests by file name.
   */
  const recorded = new Map<string, string>();
  for (const [index, line,] of lines.entries()) {
    /**
     What one line holds.
     */
    const parsed = parseChecksumLine(line,);
    if (parsed.problem !== undefined) {
      recordFailure(failures, `${CHECKSUMS_RELEASE_FILE} line ${String(index + 1,)} ${parsed.problem}: "${line}".`,);
      continue;
    }
    if (recorded.has(parsed.name ?? '',)) {
      recordFailure(failures, `${CHECKSUMS_RELEASE_FILE} lists ${parsed.name ?? ''} more than once.`,);
      continue;
    }
    recorded.set(
      parsed.name ?? '',
      parsed.digest ?? '',
    );
  }
  for (const name of expected) {
    if (name === CHECKSUMS_RELEASE_FILE) continue;
    /**
     Digest recorded for this file.
     */
    const digest = recorded.get(name,);
    if (digest === undefined) {
      recordFailure(failures, `${CHECKSUMS_RELEASE_FILE} does not list ${name}, though the release publishes it.`,);
      continue;
    }
    /**
     Path of the downloaded file.
     */
    const file = join(
      downloads,
      name,
    );
    if (!(await pathFacts(file,)).isFile) {
      recordFailure(failures, `${name} was not downloaded, so its SHA-256 could not be compared with ${CHECKSUMS_RELEASE_FILE}.`,);
      continue;
    }
    /**
     Digest of the downloaded bytes.
     */
    const actual = await sha256File(file,);
    if (actual !== digest) {
      recordFailure(failures, `The file ${name} does not match ${CHECKSUMS_RELEASE_FILE}: the downloaded bytes hash to ${actual}, and ${CHECKSUMS_RELEASE_FILE} records ${digest}.`,);
    }
  }
  for (const name of recorded.keys()) {
    if (!expected.includes(name,)) {
      recordFailure(failures, `${CHECKSUMS_RELEASE_FILE} lists ${name}, which the release page does not list.`,);
    }
  }
}

/**
 Checks every file's GitHub build attestation with `gh attestation verify`.

 @param names - Downloaded file names

 @param downloads - Folder holding them

 @param repo - Repository in `owner/name` form

 @param failures - Failure list the check collects into

 @example
 ```ts
 await checkAttestations({ names, downloads, repo, failures });
 ```
 */
async function checkAttestations(
  {
    names,
    downloads,
    repo,
    failures,
  }: {
    readonly names: readonly string[];
    readonly downloads: string;
    readonly repo: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<void> {
  for (const name of names) {
    /**
     What `gh attestation verify` left.
     */
    const run = await runProgram({
      file: 'gh',
      args: [
        'attestation',
        'verify',
        join(
          downloads,
          name,
        ),
        '--repo',
        repo,
      ],
      captureStdout: true,
      captureStderr: true,
      cwd: downloads,
    },);
    if (run.status !== 0) {
      recordFailure(failures, `The file ${name} failed its GitHub attestation check (gh attestation verify exited ${String(run.status,)}): ${shortErrorText(run.stderr || run.stdout,)}`,);
      continue;
    }
    say(`attested ${name}`,);
  }
}

/**
 Downloads and checks every file of a public release: asset set, `SHA256SUMS`, and each attestation.

 @param repo - Repository in `owner/name` form

 @param tag - Public release tag

 @param workDir - Scratch folder for the downloaded files

 @param failures - Failure list the check collects into

 @returns Folder holding the downloaded release files

 @example
 ```ts
 const downloads = await checkReleaseFiles({ repo, tag, workDir, failures });
 ```
 */
export async function checkReleaseFiles(
  {
    repo,
    tag,
    workDir,
    failures,
  }: {
    readonly repo: string;
    readonly tag: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<string> {
  /**
   Where this release's downloaded files go.
   */
  const downloads = join(
    workDir,
    'downloads',
  );
  await mkdir(
    downloads,
    { recursive: true, },
  );
  /**
   Files the public release page lists.
   */
  const published = await publishedAssetNames({
    repo,
    tag,
    workDir,
    failures,
  },);
  if (published === undefined) return downloads;
  if (!published.includes(CHECKSUMS_RELEASE_FILE,)) {
    recordFailure(failures, `The public release ${tag} does not list ${CHECKSUMS_RELEASE_FILE}, so the release files cannot be compared with their recorded SHA-256.`,);
  }
  for (const name of published) {
    /**
     Public download address of this release file.
     */
    const url = `https://github.com/${repo}/releases/download/${tag}/${encodeURIComponent(name,)}`;
    /**
     Where it is saved.
     */
    const output = join(
      downloads,
      name,
    );
    const answer = await downloadPublicFile({
      url,
      output,
      cwd: downloads,
    },);
    if (!arrivedAtHttp200(answer,)) {
      /**
       Curl's own error text, when it printed any.
       */
      const detail = answer.stderr.trim() === ''
        ? ''
        : `: ${shortErrorText(answer.stderr,)}`;
      recordFailure(failures, `The file ${name} of the public release ${tag} could not be downloaded from ${url} (curl exit ${String(answer.exitStatus,)}, HTTP ${String(answer.httpStatus,)}${detail}).`,);
      continue;
    }
    say(`downloaded ${name}`,);
  }
  await compareDownloadedFiles({
    downloads,
    expected: published,
    failures,
  },);
  /**
   Files that arrived, `SHA256SUMS` included.
   */
  const arrived: string[] = [];
  for (const name of published) {
    if ((await pathFacts(join(
      downloads,
      name,
    ),)).isFile) arrived.push(name,);
  }
  await checkAttestations({
    names: arrived,
    downloads,
    repo,
    failures,
  },);
  return downloads;
}
