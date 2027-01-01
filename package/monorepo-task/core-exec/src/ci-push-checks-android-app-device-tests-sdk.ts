/**
 The Android SDK side of the `music-player-android-device-tests` job: finding the locked command-line tools, installing
 the emulator and its system image into the locked SDK, and creating the disposable AVD.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  access,
  mkdir,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ANDROID_AVD_DEVICE,
  ANDROID_AVD_NAME,
  ANDROID_AVD_SDCARD,
  EMULATOR_PACKAGE,
  SYSTEM_IMAGE_PATH,
} from './ci-push-checks-android-app-device-tests-logic.ts';
import { errorTextOf, } from './ci-push-checks-bounded-program.ts';
import {
  runProgram,
  say,
} from './github-actions-step-support.ts';

//region Shared readings

/**
 Whether a path exists.

 @param path - the path to test

 @returns whether it can be reached

 @example
 ```ts
 await exists('/dev/kvm');
 ```
 */
export async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    // A missing path is the answer; any other refusal is thrown on.
    if (
      ((typeof error) === 'object') && (error !== null)
        && ('code' in error)
        && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'))
    ) return false;
    throw error;
  }
}

//endregion Shared readings

//region The AVD's configuration

/**
 How many megabytes the emulator guest gets.
 */
const AVD_MEMORY_MEGABYTES = '4096';

/**
 How many processor cores the emulator guest gets.
 */
const AVD_CORE_COUNT = '2';

/**
 How much data partition space the AVD gets, enough for the debug APKs and the pushed fixtures.
 */
const AVD_DATA_PARTITION_SIZE = '6G';

/**
 The AVD configuration lines the disposable device needs: enough memory and data space, two cores, and an SD card the
 fixtures can be pushed to.
 */
const AVD_CONFIGURATION_LINES: readonly string[] = [
  `hw.cpu.ncore=${AVD_CORE_COUNT}`,
  `hw.ramSize=${AVD_MEMORY_MEGABYTES}`,
  'hw.sdCard=yes',
  `sdcard.size=${ANDROID_AVD_SDCARD}`,
  `disk.dataPartition.size=${AVD_DATA_PARTITION_SIZE}`,
];

//endregion The AVD's configuration

//region The SDK's tools

/**
 The folder of the Android command-line tools the locked SDK was installed with.

 @param androidHome - the SDK root

 @returns the folder holding `bin/android` and `bin/avdmanager`

 @throws {@link Error} When no command-line tools folder is under the SDK

 @example
 ```ts
 const bin = await commandLineToolsBinOf('/sdk');
 ```
 */
export async function commandLineToolsBinOf(androidHome: string,): Promise<string> {
  /**
   The folders under `cmdline-tools`.
   */
  const entries = await readdir(
    join(
      androidHome,
      'cmdline-tools',
    ),
    { withFileTypes: true, },
  );
  /**
   Every folder that carries both `android` and `avdmanager`, `latest` first when a lock ever installs one under that
   name.
   */
  const candidates = entries
    .filter(function isDirectory(entry,) {
      return entry.isDirectory();
    },)
    .map(function nameOf(entry,) {
      return entry.name;
    },)
    .toSorted(function withLatestFirst(
      left: string,
      right: string,
    ): number {
      if (left === right) return 0;
      if (left === 'latest') return -1;
      if (right === 'latest') return 1;
      return left.localeCompare(
        right,
        undefined,
        { numeric: true, },
      );
    },);
  /**
   Every candidate with its bin folder when both programs are there, empty otherwise.
   */
  const complete = await Promise.all(candidates.map(async function binOfCandidate(candidate: string,): Promise<string> {
    /**
     The candidate's bin folder.
     */
    const bin = join(
      androidHome,
      'cmdline-tools',
      candidate,
      'bin',
    );
    return ((await exists(join(
      bin,
      'android',
    ),)) && (await exists(join(
      bin,
      'avdmanager',
    ),)))
      ? bin
      : '';
  },),);
  /**
   The first complete bin folder in the sorted order, when one is there.
   */
  const found = complete.find(function hasPath(bin: string,): boolean {
    return bin !== '';
  },);
  if (found !== undefined) return found;
  throw new Error(`no Android command-line tools with android and avdmanager are under ${join(
    androidHome,
    'cmdline-tools',
  )}`,);
}

/**
 Installs the emulator and its system image into the locked SDK when they are not there yet.

 @param androidHome - the SDK root

 @param binFolder - the command-line tools folder

 @returns how many milliseconds the install took

 @throws {@link Error} When `sdkmanager` does not end green

 @example
 ```ts
 await installEmulatorPackages({ androidHome: '/sdk', binFolder: '/sdk/cmdline-tools/latest/bin' });
 ```
 */
export async function installEmulatorPackages({
  androidHome,
  binFolder,
}: {
  readonly androidHome: string;
  readonly binFolder: string;
},): Promise<number> {
  /**
   The emulator binary the package installs.
   */
  const emulator = join(
    androidHome,
    EMULATOR_PACKAGE,
    'emulator',
  );
  /**
   The system image folder the package installs.
   */
  const systemImage = join(
    androidHome,
    SYSTEM_IMAGE_PATH,
  );
  if ((await exists(emulator,)) && (await exists(systemImage,))) {
    say('The emulator and its system image are already installed in the locked SDK',);
    return 0;
  }
  /**
   When the install started.
   */
  const startedAt = performance.now();
  say(`Installing ${EMULATOR_PACKAGE} and ${SYSTEM_IMAGE_PATH} into ${androidHome}`,);
  /**
   What the installer ended with.
   */
  const result = await runProgram({
    file: join(
      binFolder,
      'sdkmanager',
    ),
    args: [
      `--sdk_root=${androidHome}`,
      '--verbose',
      EMULATOR_PACKAGE,
      SYSTEM_IMAGE_PATH,
    ],
    cwd: process.cwd(),
    env: {
      ANDROID_HOME: androidHome,
      ANDROID_SDK_ROOT: androidHome,
    },
  },);
  if (result.status !== 0) {
    throw new Error(`installing ${EMULATOR_PACKAGE} and ${SYSTEM_IMAGE_PATH} ended with status ${String(result.status,)}`,);
  }
  /**
   The install's wall time.
   */
  const elapsed = performance.now() - startedAt;
  say(`TIMING: android sdk install took ${String(Math.round(elapsed,),)} ms`,);
  return elapsed;
}

//endregion The SDK's tools

//region Creating the AVD

/**
 Reads an AVD's configuration, naming the path when it is absent.

 @param configPath - the AVD's config.ini

 @returns its text

 @throws {@link Error} When the file cannot be read
 */
async function avdConfigTextOf(configPath: string,): Promise<string> {
  try {
    return await readFile(
      configPath,
      'utf8',
    );
  }
  catch (error) {
    throw new Error(
      `the new AVD wrote no configuration at ${configPath}: ${errorTextOf(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Writes the disposable AVD's configuration lines into its config.ini.

 @param configPath - the AVD's config.ini

 @returns the path it wrote

 @throws {@link Error} When the AVD's config.ini is absent
 */
async function shapeAvdConfig(configPath: string,): Promise<string> {
  /**
   The existing configuration.
   */
  const text = await avdConfigTextOf(configPath,);
  /**
   The existing lines without the keys this job sets, then the lines this job sets.
   */
  const kept = text.split('\n',)
    .filter(function isNotOverridden(line: string,): boolean {
      return !AVD_CONFIGURATION_LINES.some(function isKeyOf(configuration: string,): boolean {
        return line.startsWith(`${configuration.split('=',)[0] ?? ''}=`,);
      },);
    },);
  await writeFile(
    configPath,
    [
      ...kept,
      ...AVD_CONFIGURATION_LINES,
      '',
    ].join('\n',),
  );
  return configPath;
}

/**
 Creates the disposable AVD under the job's temporary folder.

 @param avdHome - where the AVD's folder goes

 @param androidHome - the locked SDK root

 @param binFolder - the command-line tools folder

 @param runnerTemp - the runner's temporary folder

 @returns the AVD's folder

 @throws {@link Error} When `avdmanager` does not end green

 @example
 ```ts
 await createAvd({ avdHome: '/tmp/avd', androidHome: '/sdk', binFolder: '/sdk/bin', runnerTemp: '/tmp' });
 ```
 */
export async function createAvd({
  avdHome,
  androidHome,
  binFolder,
  runnerTemp,
}: {
  readonly avdHome: string;
  readonly androidHome: string;
  readonly binFolder: string;
  readonly runnerTemp: string;
},): Promise<string> {
  /**
   When creation started.
   */
  const startedAt = performance.now();
  // `avdmanager` writes the AVD's folder without making the home above it, and reports a missing folder without a
  // failure status; the job creates the disposable home first.
  await mkdir(
    avdHome,
    { recursive: true, },
  );
  /**
   What `avdmanager create avd` ended with.
   */
  const result = await runProgram({
    file: join(
      binFolder,
      'avdmanager',
    ),
    args: [
      'create',
      'avd',
      '--force',
      '--name',
      ANDROID_AVD_NAME,
      '--package',
      SYSTEM_IMAGE_PATH.replaceAll(
        '/',
        ';',
      ),
      '--device',
      ANDROID_AVD_DEVICE,
      '--sdcard',
      ANDROID_AVD_SDCARD,
    ],
    cwd: runnerTemp,
    env: {
      ANDROID_HOME: androidHome,
      ANDROID_SDK_ROOT: androidHome,
      ANDROID_AVD_HOME: avdHome,
    },
  },);
  if (result.status !== 0) {
    throw new Error(`avdmanager create avd ended with status ${String(result.status,)}`,);
  }
  /**
   The new AVD's folder.
   */
  const avdFolder = join(
    avdHome,
    `${ANDROID_AVD_NAME}.avd`,
  );
  await shapeAvdConfig(join(
    avdFolder,
    'config.ini',
  ),);
  say(`TIMING: avdmanager create avd took ${String(Math.round(performance.now() - startedAt,),)} ms`,);
  return avdFolder;
}

//endregion Creating the AVD
