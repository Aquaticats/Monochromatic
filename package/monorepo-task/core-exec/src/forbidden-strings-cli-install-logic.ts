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
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  archiveOf as archiveOfRelease,
  archiveUrlOf as archiveUrlOfRelease,
  CARGO_MANIFEST_PATH as CARGO_MANIFEST_PATH_RELEASE,
  type ReleaseArchive as ReleaseArchiveShape,
  versionOfCargoToml as versionOfCargoTomlRelease,
} from './forbidden-strings-cli-install-release.ts';
import {
  OK_STATUS,
  type Download as DownloadShape,
  type Downloader as DownloaderShape,
  type ProgramAnswer as ProgramAnswerShape,
  type ProgramRequest as ProgramRequestShape,
  type ProgramRunner as ProgramRunnerShape,
} from './forbidden-strings-cli-install-seams.ts';
import {
  downloadOrFail,
  fail,
  newestRelease,
  runOrFail as runOrFailStep,
  verifyProvenance,
} from './forbidden-strings-cli-install-steps.ts';

export { fetchOf, } from './forbidden-strings-cli-install-seams.ts';

/**
 One download's answer.
 */
export type Download = DownloadShape;

/**
 Fetches one address.
 */
export type Downloader = DownloaderShape;

/**
 One program's answer, as far as the install reads it.
 */
export type ProgramAnswer = ProgramAnswerShape;

/**
 One program to run, with no shell between the step and it.
 */
export type ProgramRequest = ProgramRequestShape;

/**
 Runs one program.
 */
export type ProgramRunner = ProgramRunnerShape;

/**
 The crate whose `Cargo.toml` names the version to install.
 */
export const CARGO_MANIFEST_PATH: string = CARGO_MANIFEST_PATH_RELEASE;

/**
 The archive names one version of the scanner.
 */
export type ReleaseArchive = ReleaseArchiveShape;

/**
 The version the checkout's own `Cargo.toml` names.
 */
export const versionOfCargoToml: typeof versionOfCargoTomlRelease = versionOfCargoTomlRelease;

/**
 The release archive names one version of the scanner.
 */
export const archiveOf: typeof archiveOfRelease = archiveOfRelease;

/**
 The HTTPS address a release archive is fetched from.
 */
export const archiveUrlOf: typeof archiveUrlOfRelease = archiveUrlOfRelease;

/**
 Runs one program and ends the step with status 1 when it fails.
 */
export const runOrFail: typeof runOrFailStep = runOrFailStep;

//region The release this installs

/**
 The status a release serves for an asset it does not hold yet.
 */
const NOT_FOUND_STATUS = 404;

/**
 The mode the unpacked scanner program is given, so the runner can execute it.
 */
const EXECUTABLE_MODE = 0o755;

//endregion The release this installs

//endregion What the install runs through

//endregion Reading the release list and the provenance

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
   What the first download answered for the version this checkout names, or why the download was refused.
   */
  let first: DownloadShape;
  try {
    first = await download(archiveUrlOf({
      repository,
      release: named,
    },),);
  }
  catch (error) {
    fail(`Downloading ${named.archive} from ${repository} failed: ${String(error,)}`,);
  }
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
      EXECUTABLE_MODE,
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
