/**
 The scanner install of `.github/workflows/push-checks.yml`: the `forbidden-strings` release archive this repository's
 `cargo-publish.yml` publishes, verified against its SLSA build provenance and unpacked onto `PATH`.

 The replaced `forbidden-strings.yml` held this as forty lines of shell, which a new workflow file's step budget (two code
 lines and no shell construct) does not allow. The work is unchanged: the version the checkout's `Cargo.toml` names first,
 so the scanner matches the tree it scans; the newest `forbidden-strings-v*` release when that version has no archive yet,
 which covers the window between a version bump merging and `cargo-publish.yml` finishing; then `gh attestation verify`,
 which binds the archive's SHA-256 to the run that built it, so a swapped-out release asset fails here.

 The archive is fetched with `fetch` rather than `gh release download` because `gh`'s own download shares the installation
 REST quota and can report an HTTP 403 as a 404.

 The entry beside this module, `forbidden-strings-cli-install.ts`, reads `RUNNER_TEMP` and `GITHUB_REPOSITORY` and gives
 the install its three seams. Nothing here reads the environment, so a case drives the whole install without `gh`, `tar`
 or a network.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

//region The release this installs

/**
 The crate whose `Cargo.toml` names the version to install.
 */
export const CARGO_MANIFEST_PATH = 'package/forbidden-strings/cli/Cargo.toml';

/**
 The platform this install fetches: the Linux x86-64 archive `cargo-publish.yml` attaches.
 */
const TARGET_TRIPLE = 'x86_64-unknown-linux-gnu';

/**
 The prefix every release tag of this scanner carries.
 */
const TAG_PREFIX = 'forbidden-strings-v';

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
 The status a release serves for an asset it does not hold yet.
 */
const NOT_FOUND_STATUS = 404;

/**
 The status a release serves for an asset it holds.
 */
const OK_STATUS = 200;

/**
 The exit status a step ends with when its own work fails.
 */
const STEP_FAILED_STATUS = 1;

/**
 The archive names one version of the scanner.
 */
export type ReleaseArchive = {
  /**
   The release's tag, as `forbidden-strings-v<version>`.
   */
  readonly tag: string;
  /**
   The crate's own version.
   */
  readonly version: string;
  /**
   The archive's file name.
   */
  readonly archive: string;
  /**
   The program's path inside the archive, which names the folder `--strip-components=1` removes.
   */
  readonly member: string;
};

/**
 The version the checkout's own `Cargo.toml` names.

 A crate manifest opens its package table with the package's own `version = ` line, and a dependency's version stands on a
 nested line that opens with the dependency's name, so the first line opening with `version = ` is the package's.

 @param text - the manifest's text

 @returns the version, without its quotes

 @throws {@link Error} When the manifest names no quoted version

 @example
 ```ts
 versionOfCargoToml({ text: '[package]\nversion = "1.2.3"\n' }); // '1.2.3'
 ```
 */
export function versionOfCargoToml({ text, }: { readonly text: string; },): string {
  /**
   The line that names the package's version, or nothing when the manifest holds none.
   */
  const line = text.split('\n',)
    .find(function namesVersion(candidate: string,): boolean {
      return candidate.startsWith('version = ',);
    },);
  if (line === undefined) throw new Error(`${CARGO_MANIFEST_PATH} names no version`,);
  /**
   Where the version's opening quote stands.
   */
  const opensAt = line.indexOf('"',);
  /**
   Where it ends, or a negative number when the line holds one quote alone.
   */
  const closesAt = opensAt === (-1) ? (-1) : line.indexOf(
    '"',
    opensAt + 1,
  );
  if ((opensAt === (-1)) || (closesAt === (-1))) {
    throw new Error(`${CARGO_MANIFEST_PATH} names a version that is not quoted: ${line}`,);
  }
  return line.slice(
    opensAt + 1,
    closesAt,
  );
}

/**
 The tag, the archive and the member path of one version.

 @param version - the crate's version

 @returns the names `cargo-publish.yml` gave the release

 @example
 ```ts
 archiveOf({ version: '0.5.0' }).archive;
 ```
 */
export function archiveOf({ version, }: { readonly version: string; },): ReleaseArchive {
  /**
   The folder the release archive unpacks to, which every archive of this crate names for its version and target.
   */
  const folder = `forbidden-strings-${version}-${TARGET_TRIPLE}`;
  return {
    tag: `${TAG_PREFIX}${version}`,
    version,
    archive: `${folder}.tar.gz`,
    member: `${folder}/forbidden-strings`,
  };
}

/**
 The archive's download address on the repository's releases.

 @param repository - the repository, `owner/name`

 @param release - the version's own names

 @returns the HTTPS address the archive is fetched from

 @example
 ```ts
 archiveUrlOf({ repository: 'o/r', release: archiveOf({ version: '0.5.0' }) });
 ```
 */
export function archiveUrlOf({
  repository,
  release,
}: {
  readonly repository: string;
  readonly release: ReleaseArchive;
},): string {
  return `https://github.com/${repository}/releases/download/${release.tag}/${release.archive}`;
}

//endregion The release this installs

//region What the install runs through

/**
 One program's answer, as far as the install reads it.
 */
export type ProgramAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Its standard output, captured.
   */
  readonly stdout: string;
};

/**
 One program to run, with no shell between the step and it.
 */
export type ProgramRequest = {
  /**
   The program's name, found on `PATH`, or its path.
   */
  readonly file: string;
  /**
   The arguments, each arriving as one argument.
   */
  readonly args: readonly string[];
  /**
   The directory to run in.
   */
  readonly cwd: string;
};

/**
 Runs one program.

 Injection is how the tests reach the install without `gh`, `tar` or a network: a stand-in answers instead.
 */
export type ProgramRunner = (request: ProgramRequest,) => Promise<ProgramAnswer>;

/**
 One download's answer.
 */
export type Download = {
  /**
   The HTTP status the release served.
   */
  readonly status: number;
  /**
   The archive's bytes, or nothing when the status is not 200.
   */
  readonly bytes?: Uint8Array;
};

/**
 Fetches one address.

 Injection is how a test answers a release without a network.
 */
export type Downloader = (url: string,) => Promise<Download>;

/**
 Fetches one address with `fetch`, which is Node's own and needs no dependency installed.

 @param url - the address to fetch

 @returns the status, and the bytes when the status is 200

 @example
 ```ts
 await fetchOf('https://example.invalid/archive.tar.gz');
 ```
 */
export async function fetchOf(url: string,): Promise<Download> {
  /**
   What the server answered.
   */
  const response = await fetch(url,);
  if (response.status !== OK_STATUS) return { status: response.status, };
  return {
    status: response.status,
    bytes: new Uint8Array(await response.arrayBuffer(),),
  };
}

//endregion What the install runs through

//region Reading the release list and the provenance

/**
 The newest published scanner release, read from the release list.

 @param repository - the repository, `owner/name`

 @param run - what runs `gh`

 @returns the newest release's names

 * @throws {@link StepExitError} With status 1 when the list cannot be read or holds no scanner release

 @example
 ```ts
 await newestRelease({ repository: 'o/r', run });
 ```
 */
async function newestRelease({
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
async function verifyProvenance({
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

//endregion Reading the release list and the provenance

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
function fail(message: string,): never {
  failWith({
    message: `::error::${message}`,
    status: STEP_FAILED_STATUS,
  },);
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
async function downloadOrFail({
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
  const answer = await download(url,);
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

//endregion Failing, downloading one archive, and running one program

//region The install

/**
 Installs the scanner for one checkout, verifying its provenance and putting it on the runner's `PATH`.

 @param repository - the repository, `owner/name`
 @param runnerTemp - the runner's temporary folder
 @param cwd - the checkout
 @param download - what fetches an address
 @param run - what runs a program whose output the step shows
 @param runCaptured - what runs a program whose standard output the step reads
 @param appendPath - what puts a folder on the runner's `PATH`

 @returns the release it installed

 @throws {@link StepExitError} With status 1 when the archive cannot be fetched, verified or unpacked

 @example
 ```ts
 await installScanner({ repository, runnerTemp, cwd, download: fetchOf, run, appendPath });
 ```
 */
export async function installScanner({
  repository,
  runnerTemp,
  cwd,
  download,
  run,
  runCaptured,
  appendPath,
}: {
  readonly repository: string;
  readonly runnerTemp: string;
  readonly cwd: string;
  readonly download: Downloader;
  /**
   The seam every program goes through except the version read, which answers nothing captured.
   */
  readonly run: ProgramRunner;
  /**
   The seam the archive's own `--version` goes through, whose standard output the log carries.
   */
  readonly runCaptured: ProgramRunner;
  readonly appendPath: (directory: string,) => Promise<void>;
},): Promise<ReleaseArchive> {
  /**
   The version this checkout names.
   */
  const version = versionOfCargoToml({
    text: await readFile(
      join(
        cwd,
        CARGO_MANIFEST_PATH,
      ),
      'utf8',
    ),
  },);
  /**
   The names its release carries.
   */
  const named = archiveOf({ version, },);
  /**
   What the first download answered for the version this checkout names.
   */
  const first = await download(archiveUrlOf({
    repository,
    release: named,
  },),);
  if ((first.status !== NOT_FOUND_STATUS) && (first.status !== OK_STATUS)) {
    fail(`Downloading ${named.archive} from ${repository} returned HTTP ${String(first.status,)}.`,);
  }
  /**
   The release the install ends up fetching: the one this checkout names, or the newest when that version has no archive.
   */
  const release = first.status === OK_STATUS
    ? named
    : await fallbackRelease({
      repository,
      named,
      run,
    },);
  /**
   The archive's bytes: the first answer's, or a download of the release the fallback named.
   */
  const bytes = first.bytes ?? await downloadOrFail({
    download,
    url: archiveUrlOf({
      repository,
      release,
    },),
    archive: release.archive,
    repository,
  },);
  /**
   Where the archive is written, and what every later program is given as its path.
   */
  const archivePath = join(
    runnerTemp,
    release.archive,
  );
  await writeFile(
    archivePath,
    bytes,
  );
  await verifyProvenance({
    release,
    archivePath,
    repository,
    cwd,
    run,
  },);
  /**
   The folder the program is unpacked into, which is on `PATH` for every later step.
   */
  const binDirectory = join(
    runnerTemp,
    'forbidden-strings',
  );
  await mkdir(
    binDirectory,
    { recursive: true, },
  );
  await runOrFail({
    run,
    request: {
      file: 'tar',
      args: [
        '-xzf',
        archivePath,
        '--strip-components=1',
        '-C',
        binDirectory,
        release.member,
      ],
      cwd,
    },
    what: `unpacking ${release.archive}`,
  },);
  /**
   The unpacked program.
   */
  const program = join(
    binDirectory,
    'forbidden-strings',
  );
  try {
    await chmod(
      program,
      0o755,
    );
  }
  catch (error) {
    fail(`The archive ${release.archive} did not unpack ${release.member} into ${binDirectory}: ${String(error,)}`,);
  }
  await appendPath(binDirectory,);
  /**
   What the program says about itself, which the run's log carries so a reader sees the version that scanned.
   */
  const printed = await runOrFail({
    run: runCaptured,
    request: {
      file: program,
      args: ['--version',],
      cwd,
    },
    what: `asking ${program} for its version`,
  },);
  say(withoutTrailingLineBreaks(printed.stdout,),);
  return release;
}

/**
 The fallback release: the newest `forbidden-strings-v*` release, when the version this checkout names has no archive yet.

 @param repository - the repository, `owner/name`
 @param named - the version this checkout names
 @param run - what runs `gh`

 @returns the newest release's names

 @throws {@link StepExitError} With status 1 when the repository holds no scanner release

 @example
 ```ts
 await fallbackRelease({ repository, named: archiveOf({ version: '9.9.9' }), run });
 ```
 */
async function fallbackRelease({
  repository,
  named,
  run,
}: {
  readonly repository: string;
  readonly named: ReleaseArchive;
  readonly run: ProgramRunner;
},): Promise<ReleaseArchive> {
  say(`::notice::Release ${named.tag} not yet published; falling back to latest forbidden-strings-v* release.`,);
  /**
   The newest scanner release, which the release list answers.
   */
  const release = await newestRelease({
    repository,
    run,
  },);
  say(`Using fallback release: ${release.tag}`,);
  return release;
}

//endregion The install
