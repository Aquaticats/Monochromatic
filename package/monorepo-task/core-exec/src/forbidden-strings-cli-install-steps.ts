/**
 Reading the forbidden-strings release list and its provenance, failing a step, and downloading and running the
 scanner's programs.

 @module
 */

import {
  failWith,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  archiveOf,
  TAG_PREFIX,
  type ReleaseArchive,
} from './forbidden-strings-cli-install-release.ts';
import type {
  Download,
  Downloader,
  ProgramAnswer,
  ProgramRequest,
  ProgramRunner,
} from './forbidden-strings-cli-install-seams.ts';

/**
 The version whose archive was signed before the organization transfer, which needs its own signing identity and bundle.
 */
const PRE_TRANSFER_VERSION = '0.5.0';

/**
 The workflow whose runs the pre-transfer archive's provenance names.
 */
const PRE_TRANSFER_SIGNER = 'Aquaticat/Monochromatic/.github/workflows/cargo-publish.yml';

/**
 The repository that holds the pre-transfer archive, which moved with its provenance.
 */
const PRE_TRANSFER_REPOSITORY = 'Aquaticat/Monochromatic';

/**
 The committed provenance bundle of the pre-transfer version.
 */
const PRE_TRANSFER_BUNDLE = 'package/forbidden-strings/cli/provenance/0.5.0-x86_64-unknown-linux-gnu.sigstore.jsonl';

/**
 The exit status a step ends with when its own work fails.
 */
const STEP_FAILED_STATUS = 1;

//region Reading the release list and the provenance

/**
 The newest published scanner release, read from the release list.

 @param repository - the repository, `owner/name`

 @param run - what runs `gh`

 @returns the newest release's names

 @throws {@link StepExitError} With status 1 when the list cannot be read or holds no scanner release

 @example
 ```ts
 await newestRelease({ repository: 'o/r', run });
 ```
 */
export async function newestRelease({
  repository,
  run,
}: {
  readonly repository: string;
  readonly run: ProgramRunner;
},): Promise<ReleaseArchive> {
  /**
   What `gh release list` printed: the newest scanner tag, or an empty line.
   */
  const listed = await run({
    file: 'gh',
    args: [
      'release',
      'list',
      '--repo',
      repository,
      '--limit',
      '50',
      '--json',
      'tagName',
      '--jq',
      '[.[].tagName | select(startswith("forbidden-strings-v"))][0] // ""',
    ],
    cwd: process.cwd(),
  },);
  if (listed.status !== 0) {
    fail(`Listing the releases of ${repository} ended with status ${String(listed.status,)}.`,);
  }
  /**
   The newest scanner tag, without its trailing line break.
   */
  const tag = withoutTrailingLineBreaks(listed.stdout,);
  if (tag === '') fail(`No forbidden-strings-v* release found in ${repository}.`,);
  return archiveOf({ version: tag.slice(TAG_PREFIX.length,), },);
}

/**
 Verifies the archive's SLSA build provenance, which binds its SHA-256 to the run that built it.

 @param release - the version whose archive was fetched
 
 @param archivePath - where the archive was written
 
 @param repository - the repository, `owner/name`
 
 @param cwd - the checkout
 
 @param run - what runs `gh`

 @throws {@link StepExitError} With status 1 when `gh` refuses the archive

 @example
 ```ts
 await verifyProvenance({ release, archivePath, repository, cwd, run });
 ```
 */
export async function verifyProvenance({
  release,
  archivePath,
  repository,
  cwd,
  run,
}: {
  readonly release: ReleaseArchive;
  readonly archivePath: string;
  readonly repository: string;
  readonly cwd: string;
  readonly run: ProgramRunner;
},): Promise<void> {
  /**
   The verification's arguments: the pre-transfer release keeps the identity and bundle it was signed with, and every
   later release is verified against the workflow that built the release this run reads.
   */
  const args = release.version === PRE_TRANSFER_VERSION
    ? [
      'attestation',
      'verify',
      archivePath,
      '--repo',
      PRE_TRANSFER_REPOSITORY,
      '--signer-workflow',
      PRE_TRANSFER_SIGNER,
      '--bundle',
      PRE_TRANSFER_BUNDLE,
    ]
    : [
      'attestation',
      'verify',
      archivePath,
      '--repo',
      repository,
    ];
  await runOrFail({
    run,
    request: {
      file: 'gh',
      args,
      cwd,
    },
    what: `verifying the provenance of ${release.archive}`,
  },);
}

//region Failing, downloading one archive, and running one program

/**
 Ends the step with status 1, after naming what went wrong on the step's own error stream.

 @param message - what to say

 @throws {@link StepExitError} Always, with status 1

 @example
 ```ts
 fail('No archive was published.');
 ```
 */
export function fail(message: string,): never {
  failWith({
    message: `::error::${message}`,
    status: STEP_FAILED_STATUS,
  },);
}

/**
 Fetches one archive address and answers what the release replied, ending the step when the download is refused.

 @param download - what fetches an address

 @param url - the address the archive is at

 @param archive - the archive's own name, for the message

 @param repository - the repository, `owner/name`

 @returns the release's answer

 @throws {@link StepExitError} With status 1 when the download is refused

 @example
 ```ts
 await downloadAnswerOrFail({ download, url, archive, repository });
 ```
 */
export async function downloadAnswerOrFail({
  download,
  url,
  archive,
  repository,
}: {
  readonly download: Downloader;
  readonly url: string;
  readonly archive: string;
  readonly repository: string;
},): Promise<Download> {
  try {
    return await download(url,);
  }
  catch (error) {
    return fail(`Downloading ${archive} from ${repository} failed: ${String(error,)}`,);
  }
}

/**
 Downloads one archive, ending the step when the release does not serve it.

 @param download - what fetches an address
 
 @param url - the address the archive is at
 
 @param archive - the archive's own name, for the message
 
 @param repository - the repository, `owner/name`

 @returns the archive's bytes

 @throws {@link StepExitError} With status 1 when the release does not serve a 200

 @example
 ```ts
 await downloadOrFail({ download, url, archive, repository });
 ```
 */
export async function downloadOrFail({
  download,
  url,
  archive,
  repository,
}: {
  readonly download: Downloader;
  readonly url: string;
  readonly archive: string;
  readonly repository: string;
},): Promise<Uint8Array> {
  /**
   What the release answered.
   */
  const answer = await downloadAnswerOrFail({
    download,
    url,
    archive,
    repository,
  },);
  if (answer.bytes === undefined) {
    fail(`Downloading ${archive} from ${repository} returned HTTP ${String(answer.status,)}.`,);
  }
  return answer.bytes;
}

/**
 Runs one program and ends the step with status 1 when it fails.

 @param run - the seam every program goes through
 
 @param request - the program, its arguments and the checkout
 
 @param what - what the step was doing, for the message

 @returns what the program left

 @throws {@link StepExitError} With status 1 when the program does not end with 0

 @example
 ```ts
 await runOrFail({ run, request: { file: 'gh', args: ['attestation', 'verify'], cwd }, what: 'verifying' });
 ```
 */
export async function runOrFail({
  run,
  request,
  what,
}: {
  readonly run: ProgramRunner;
  readonly request: ProgramRequest;
  readonly what: string;
},): Promise<ProgramAnswer> {
  /**
   What the program left.
   */
  const outcome = await run(request,);
  if (outcome.status !== 0) {
    fail(`The step ${what} ended with status ${String(outcome.status,)}.`,);
  }
  return outcome;
}
