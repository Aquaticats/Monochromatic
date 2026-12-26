/**
 The release files of a public music-player release, fetched as a stranger would: the asset list from the public release
 page over HTTPS with no token, each file from its public download address, its SHA-256 against the release's
 `SHA256SUMS`, and each file's GitHub build attestation through `gh attestation verify`.

 @module
 */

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
  compareDownloadedFiles,
} from './music-player-release-public-release-checksums.ts';
import {
  failureRecorder,
  type ReleaseCheckFailure,
  shortErrorText,
} from './music-player-release-public-result.ts';
import {
  CHECKSUMS_RELEASE_FILE,
} from './music-player-release-platforms.ts';

/**
 Marker returned when the public release page could not be read.
 */
const PAGE_UNREADABLE: unique symbol = Symbol('public release page could not be read',);

/**
 Cuts a file name off at its query string or fragment.

 @param rest - Link path after the tag's slash

 @returns The file name without query or fragment

 @example
 ```ts
 fileNameFromLink('SHA256SUMS?raw=1'); // 'SHA256SUMS'
 ```
 */
function fileNameFromLink(rest: string,): string {
  for (let at = 0; at < rest.length; at += 1) {
    if ((rest[at] === '?') || (rest[at] === '#')) return rest.slice(
      0,
      at,
    );
  }
  return rest;
}

/**
 The asset names the public release page lists for one tag.

 @param repo - Repository in `owner/name` form

 @param tag - Release tag

 @param workDir - Scratch folder for the fetched page

 @param failures - Failure list the check collects into

 @returns The asset names, or {@link PAGE_UNREADABLE} when the page did not answer 200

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
): Promise<readonly string[] | typeof PAGE_UNREADABLE> {
  /**
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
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
  /**
   The page probe's answer.
   */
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
    recordFailure(`The public release page ${url} answered HTTP ${String(answer.httpStatus,)}${transport}; expected 200. A release of ${tag} does not exist publicly, or the repository name is wrong.`,);
    return PAGE_UNREADABLE;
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
   Prefix each download link holds before the tag and file name.
   */
  const prefix = '/releases/download/';
  for (let at = page.indexOf(prefix,); at !== (-1); at = page.indexOf(
    prefix,
    at + 1,
  )) {
    /**
     Where the link's text begins after the download prefix.
     */
    const restStart = at + prefix.length;
    /**
     Where the link's address ends at its closing quote.
     */
    const end = page.indexOf(
      '"',
      restStart,
    );
    if (end === (-1)) continue;
    /**
     The address path after the prefix: tag, slash and file name.
     */
    const link = page.slice(
      restStart,
      end,
    );
    /**
     Where the tag segment ends.
     */
    const slash = link.indexOf('/',);
    if (slash === (-1)) continue;
    /**
     File name with any query or fragment cut off.
     */
    const name = fileNameFromLink(link.slice(slash + 1,),);
    if (name !== '') names.add(decodeURIComponent(name,),);
  }
  return [...names,].toSorted();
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
  /**
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
  for (const name of names) {
    /**
     What `gh attestation verify` left.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- attestation lookups run one at a time so rate limits stay gentle.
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
      recordFailure(`The file ${name} failed its GitHub attestation check (gh attestation verify exited ${String(run.status,)}): ${shortErrorText(run.stderr || run.stdout,)}`,);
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
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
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
  if (published === PAGE_UNREADABLE) return downloads;
  if (!published.includes(CHECKSUMS_RELEASE_FILE,)) {
    recordFailure(`The public release ${tag} does not list ${CHECKSUMS_RELEASE_FILE}, so the release files cannot be compared with their recorded SHA-256.`,);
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
    /**
     How the download ended.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- downloads run one at a time so one failed file names itself before the next starts.
    const answer = await downloadPublicFile({
      url,
      output,
      cwd: downloads,
    },);
    if (!arrivedAtHttp200(answer,)) {
      /**
       Curl's error text.
       */
      const { stderr } = answer;
      /**
       Curl's error text with surrounding spaces removed.
       */
      const stderrText = stderr.trim();
      /**
       Curl's own error text, when it printed any.
       */
      const detail = stderrText === ''
        ? ''
        : `: ${shortErrorText(answer.stderr,)}`;
      recordFailure(`The file ${name} of the public release ${tag} could not be downloaded from ${url} (curl exit ${String(answer.exitStatus,)}, HTTP ${String(answer.httpStatus,)}${detail}).`,);
      continue;
    }
    say(`downloaded ${name}`,);
  }
  await compareDownloadedFiles({
    downloads,
    published,
    failures,
  },);
  /**
   Files that arrived, `SHA256SUMS` included.
   */
  const arrived: string[] = [];
  for (const name of published) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each path is checked in order to list arrived files by name.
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
