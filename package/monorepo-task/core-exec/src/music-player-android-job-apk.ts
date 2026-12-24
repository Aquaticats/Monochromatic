/**
 The "Verify and package the APK" step of the Android job of `.github/workflows/music-player-release.yml`: copies the
 license notices and one APK per ABI into `dist/` under their release names, checks each APK with the locked build-tools
 and `unzip`, and publishes the file names as the `assets` and `notices` step outputs.

 Imports only `node:` modules and sibling files that do, because a step runs before any workspace dependency is
 installed.

 @module
 */

import {
  copyFile,
  mkdir,
  open,
} from 'node:fs/promises';

import {
  appendToRunnerFile,
  failWith,
  readJsonFile,
  readTextIfPresent,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  badgingProblems,
  certificateDigest,
  certificateProblems,
  listingProblems,
  missingNoticeNames,
} from './music-player-android-job-apk-checks.ts';
import { buildToolsVersionOf, } from './music-player-android-job-lock.ts';
import {
  ANDROID_ABIS,
  ANDROID_NOTICES_RELEASE_FILE,
  androidApkReleaseFile,
  type AndroidAbi,
} from './music-player-release-platforms.ts';

//region Where Gradle and the notices task write

/**
 Folder Gradle writes the release APKs into.
 */
const BUILT_APK_DIRECTORY = 'package/music-player/android-app/app/build/outputs/apk/release';

/**
 The one license notices file, written by the notices task.
 */
const NOTICES_PATH = 'package/music-player/android-app/app/build/third-party-licenses/THIRD-PARTY-LICENSES.txt';

/**
 Where the same notices sit inside an APK.
 */
const PACKAGED_NOTICES_ENTRY = 'assets/THIRD-PARTY-LICENSES.txt';

/**
 Folder the release files are staged in.
 */
const STAGE_DIRECTORY = 'dist';

/**
 How many lines of `aapt2 dump badging` the log shows.
 */
const BADGING_LINES_SHOWN = 3;

//endregion Where Gradle and the notices task write

//region One APK

/**
 Everything the checks of one APK read.
 */
type ApkRequest = {
  /**
   ABI the APK is for.
   */
  readonly abi: AndroidAbi;
  /**
   Product version.
   */
  readonly version: string;
  /**
   Folder of the locked build-tools.
   */
  readonly tools: string;
  /**
   File the notices inside the APK are unpacked into.
   */
  readonly unpacked: string;
};

/**
 Runs a program and returns what it printed, ending the step with its status when it fails.

 @param file - Program to run

 @param args - Arguments passed without a shell

 @returns Standard output without its trailing line breaks, as `$(...)` gives it

 @throws {@link StepExitError} With the program's status

 @example
 ```ts
 const listing = await outputOf({ file: 'unzip', args: ['-Z1', 'a.apk',], },);
 ```
 */
async function outputOf(
  {
    file,
    args,
  }: {
    readonly file: string;
    readonly args: readonly string[];
  },
): Promise<string> {
  /**
   What the program left.
   */
  const result = await runProgram({
    file,
    args,
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (result.status !== 0)
    throw new StepExitError(result.status,);
  return withoutTrailingLineBreaks(result.stdout,);
}

/**
 Ends the step with a check's first complaint, when it has one.

 @param problems - The complaints a check made

 @throws {@link StepExitError} With status 1 and the complaint as an error annotation

 @example
 ```ts
 endOnProblems(listingProblems({ listing, abi: 'x86_64', asset: 'a.apk', },),);
 ```
 */
function endOnProblems(problems: readonly string[],): void {
  /**
   The first complaint.
   */
  const [problem,] = problems;
  if (problem !== undefined) {
    failWith({
      message: `::error::${problem}`,
      status: 1,
    },);
  }
}

/**
 Compares the notices packaged in an APK byte for byte with the notices the notices task wrote.

 @param asset - APK under `dist/`

 @param unpacked - File the packaged notices are unpacked into

 @throws {@link StepExitError} With `unzip`'s status when the APK holds no notices, or with status 1 when they differ

 @example
 ```ts
 await checkPackagedNotices({ asset: 'dist/a.apk', unpacked: '/tmp/x.txt', },);
 ```
 */
async function checkPackagedNotices(
  {
    asset,
    unpacked,
  }: {
    readonly asset: string;
    readonly unpacked: string;
  },
): Promise<void> {
  {
    /**
     The file the packaged notices go into, closed before it is read.
     */
    await using handle = await open(
      unpacked,
      'w',
    );
    await runProgramOrEnd({
      file: 'unzip',
      args: [
        '-p',
        `${STAGE_DIRECTORY}/${asset}`,
        PACKAGED_NOTICES_ENTRY,
      ],
      stdoutFd: handle.fd,
      cwd: process.cwd(),
    },);
  }
  /**
   How the byte comparison ended; `cmp` prints where the two differ.
   */
  const { status, } = await runProgram({
    file: 'cmp',
    args: [
      NOTICES_PATH,
      unpacked,
    ],
    cwd: process.cwd(),
  },);
  if (status !== 0) {
    failWith({
      message: `::error::${PACKAGED_NOTICES_ENTRY} in ${asset} differs from the notices the notices task wrote.`,
      status: 1,
    },);
  }
}

/**
 Stages one ABI's APK under its release name and checks everything a release promises about it: identity, notices,
 native libraries and signature.

 @param abi - ABI the APK is for

 @param version - Product version

 @param tools - Folder of the locked build-tools

 @param unpacked - File the packaged notices are unpacked into

 @returns The staged path, as the step output lists it

 @throws {@link StepExitError} With status 1 when the APK is not what a release promises, or with a tool's status

 @example
 ```ts
 const path = await verifyApk({ abi: 'x86_64', version: '0.1.0', tools, unpacked, },);
 ```
 */
async function verifyApk(
  {
    abi,
    version,
    tools,
    unpacked,
  }: ApkRequest,
): Promise<string> {
  /**
   Release file name of this APK.
   */
  const asset = `music-player-${version}-${androidApkReleaseFile(abi,)}`;
  /**
   The staged path.
   */
  const staged = `${STAGE_DIRECTORY}/${asset}`;
  await copyFile(
    `${BUILT_APK_DIRECTORY}/app-${abi}-release.apk`,
    staged,
  );
  /**
   The identity dump.
   */
  const badging = await outputOf({
    file: `${tools}/aapt2`,
    args: [
      'dump',
      'badging',
      staged,
    ],
  },);
  /**
   The lines of the dump.
   */
  const badgingLines = badging.split('\n',);
  say(badgingLines.slice(
    0,
    BADGING_LINES_SHOWN,
  )
    .join('\n',),);
  // Version rule: the APK must carry the version the detect job computed.
  endOnProblems(badgingProblems({
    badging,
    asset,
    expectedPackage: requiredEnvironment('EXPECTED_PACKAGE',),
    versionCode: requiredEnvironment('VERSION_CODE',),
    version,
  },),);
  await checkPackagedNotices({
    asset,
    unpacked,
  },);
  // The native library of this ABI must be inside and no other ABI's.
  endOnProblems(listingProblems({
    listing: await outputOf({
      file: 'unzip',
      args: [
        '-Z1',
        staged,
      ],
    },),
    abi,
    asset,
  },),);
  /**
   What the signature verification printed.
   */
  const certificates = await outputOf({
    file: `${tools}/apksigner`,
    args: [
      'verify',
      '--verbose',
      '--print-certs',
      staged,
    ],
  },);
  say(certificates,);
  endOnProblems(certificateProblems({
    digest: certificateDigest(certificates,),
    asset,
    useReleaseKey: requiredEnvironment('USE_RELEASE_KEY',) === 'true',
    projectDigest: requiredEnvironment('EXPECTED_ANDROID_CERT_SHA256',),
  },),);
  return staged;
}

//endregion One APK

/**
 Runs the whole step.

 @throws {@link StepExitError} With status 1 when the notices or an APK are not what a release promises, or with a tool's
 status

 @example
 ```ts
 await verifyAndPackageApks();
 ```
 */
export async function verifyAndPackageApks(): Promise<void> {
  /**
   The SDK the toolchain installed, or the usual folder, as `${ANDROID_HOME:-$HOME/Android/Sdk}` picks it.
   */
  const sdk = (process.env
    .ANDROID_HOME
    ?? '') === ''
    ? `${requiredEnvironment('HOME',)}/Android/Sdk`
    : process.env
      .ANDROID_HOME;
  /**
   Folder of the locked build-tools, one owner of which is the lock's package list.
   */
  const tools = `${sdk}/build-tools/${buildToolsVersionOf(await readJsonFile('chromapm.lock.json',),)}`;
  /**
   Product version.
   */
  const version = requiredEnvironment('VERSION',);
  await mkdir(
    STAGE_DIRECTORY,
    { recursive: true, },
  );
  /**
   The license notices the notices task wrote; empty when it wrote none, which names no entry.
   */
  const notices = await readTextIfPresent(NOTICES_PATH,);
  /**
   The first required entry the notices do not name.
   */
  const [missing,] = missingNoticeNames(notices,);
  if (missing !== undefined) {
    failWith({
      message: `::error::The APK's license notices do not name ${missing}`,
      status: 1,
    },);
  }
  /**
   Release file name of the notices, which are a release file of their own beside the APKs.
   */
  const noticesAsset = `music-player-${version}-${ANDROID_NOTICES_RELEASE_FILE}`;
  await copyFile(
    NOTICES_PATH,
    `${STAGE_DIRECTORY}/${noticesAsset}`,
  );
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `notices=${STAGE_DIRECTORY}/${noticesAsset}\n`,
  },);
  /**
   File the packaged notices of each APK are unpacked into.
   */
  const unpacked = `${requiredEnvironment('RUNNER_TEMP',)}/apk-licenses.txt`;
  /**
   The staged APKs, one after another so each APK's lines stay together in the log and the first failure ends the step.
   */
  const assets = await ANDROID_ABIS.reduce(
    async function addApk(
      previous: Promise<readonly string[]>,
      abi: AndroidAbi,
    ): Promise<readonly string[]> {
      /**
       The APKs staged so far.
       */
      const done = await previous;
      return [
        ...done,
        await verifyApk({
          abi,
          version,
          tools,
          unpacked,
        },),
      ];
    },
    Promise.resolve([],),
  );
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: [
      'assets<<ANDROID_ASSETS_EOF',
      ...assets,
      'ANDROID_ASSETS_EOF',
      '',
    ].join('\n',),
  },);
}
