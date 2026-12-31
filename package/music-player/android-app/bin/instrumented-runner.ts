#!/usr/bin/env node
/**
 Prepares disposable synthetic audio fixtures on a connected Android device,
 verifies the permission and MediaStore index, runs the instrumented suite,
 and fails loudly when required decoder or playback coverage is missing.

 The fixtures live under the app-specific shared media directory, never under
 the user's Music library, and are removed after the run. The same pure checks
 are exported for host-side unit tests that need no device.

 @example
 ```bash
 node bin/instrumented-runner.ts full
 node bin/instrumented-runner.ts device
 ```
 */

import { execFileSync, spawnSync, } from 'node:child_process';
import {
  mkdirSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

/** Package root, from this script's bin folder. */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/** Application id of the debug app under test. */
export const APP_ID = 'dev.monochromatic.musicplayer';

/** Permission the app needs to query MediaStore audio rows. */
export const MEDIA_PERMISSION = 'android.permission.READ_MEDIA_AUDIO';

/** Fixture task command printed in failure messages. */
export const PREPARE_COMMAND = 'pants --no-pantsd export-codegen //package/music-player/android-app:test.instrumented';

/** Device directory holding the disposable indexed fixtures, outside the user's Music folder. */
export const DEVICE_FIXTURE_DIRECTORY =
  '/sdcard/Android/media/dev.monochromatic.musicplayer/MonochromaticTestFixtures';

/** Device directory holding the benchmark fixtures the app reads through getExternalFilesDir. */
export const DEVICE_FILES_DIRECTORY = '/sdcard/Android/data/dev.monochromatic.musicplayer/files';

/** Host directory under the package build tree holding generated audio. */
const HOST_FIXTURE_DIRECTORY = join(PACKAGE_ROOT, 'app', 'build', 'instrumented-fixtures',);

/** Tone frequency in hertz of every generated audio fixture. */
const TONE_HERTZ = 440;

/** Nominal fixture length in seconds, long enough for playback and seek checks. */
const TONE_SECONDS = 10;

/** Audio formats the decoder coverage needs indexed. */
const REQUIRED_EXTENSIONS = [
  'flac',
  'opus',
  'mp3',
] as const;

/** Indexed fixture file names, one per required format. */
export const REQUIRED_FIXTURE_NAMES = [
  'monochromatic-test-1.flac',
  'monochromatic-test-2.opus',
  'monochromatic-test-3.mp3',
] as const;

/** Private benchmark fixture names the app reads from its external files directory. */
export const BENCH_FIXTURE_NAMES = [
  'bench.opus',
  'bench.flac',
] as const;

/**
 Android decodes the stream into progress dots by default.
 The parser needs the raw class, test, stack and status fields for each case.

 @param testClass - Restricts coverage only for a named device run.
 @returns Arguments shared by the complete and named runs.
 */
export function instrumentationArguments(testClass?: string,): string[] {
  const args = ['shell', 'am', 'instrument', '-w', '-r',];
  if (testClass !== undefined)
    args.push('-e', 'class', testClass,);
  args.push(INSTRUMENTATION_RUNNER,);
  return args;
}

/** Instrumented classes the full-suite route must select and report. */
export const FULL_SUITE_CLASSES = [
  'dev.monochromatic.musicplayer.LicenseNoticesAssetTest',
  'dev.monochromatic.musicplayer.NativeBridgeTest',
  'dev.monochromatic.musicplayer.PeakSweepWorkerTest',
  'dev.monochromatic.musicplayer.RustEngineLoadFailureTest',
  'dev.monochromatic.musicplayer.RustEngineTest',
  'dev.monochromatic.musicplayer.TrackFingerprintMediaStoreValueTest',
] as const;

/** AndroidJUnitRunner component that runs the instrumented tests. */
const INSTRUMENTATION_RUNNER =
  'dev.monochromatic.musicplayer.test/androidx.test.runner.AndroidJUnitRunner';

/** Milliseconds between MediaStore index polls. */
const INDEX_POLL_MS = 1_000;

/** Maximum milliseconds to wait for the prepared fixtures to appear in MediaStore. */
const INDEX_TIMEOUT_MS = 60_000;

/**
 One skipped or failed instrumentation case.
 */
type CaseOutcome = {
  readonly className: string;
  readonly stack: string;
  readonly testName: string;
};

/**
 Parsed `am instrument` output: selected classes and case outcomes.
 */
export type InstrumentationSummary = {
  readonly failures: readonly (CaseOutcome & { readonly code: number; })[];
  readonly passed: number;
  readonly selectedClasses: readonly string[];
  readonly skipped: readonly CaseOutcome[];
  readonly total: number;
};

/**
 Parses one `content query` projection result into the audio display names.
 Builds on the `Row: n _display_name=x` shape read by
 `package/music-player/readme-gallery/src/android/library-push.ts`.

 @param options - Captured `adb shell content query` output.

 @returns Display names in row order.

 @example
 ```ts
 parseContentQueryNames({ output: 'Row: 1 _display_name=a.flac' });
 ```
 */
export function parseContentQueryNames(options: { readonly output: string; },): readonly string[] {
  /** Marker before a projected display name. */
  const marker = ' _display_name=';
  /** Parsed names in row order. */
  const names: string[] = [];
  for (const line of options.output.split('\n',)) {
    /** Position of the display-name marker in this line. */
    const markerIndex = line.indexOf(marker,);
    if (markerIndex === -1)
      continue;
    /** Raw text after the marker, possibly followed by another column. */
    let value = line
      .slice(markerIndex + marker.length,)
      .trim();
    /** Comma separating subsequent projected columns. */
    const commaIndex = value.indexOf(',',);
    if (commaIndex !== -1)
      value = value
        .slice(0, commaIndex,)
        .trim();
    if (value.length > 0)
      names.push(value,);
  }
  return names;
}

/**
 Fails loudly when MediaStore does not hold every prepared fixture name.

 @param options - Indexed row names and expected fixture names.

 @throws Error naming missing fixtures and what MediaStore held instead.

 @example
 ```ts
 verifyPreparedFixtures({ indexedNames: REQUIRED_FIXTURE_NAMES });
 ```
 */
export function verifyPreparedFixtures(options: {
  readonly expectedNames?: readonly string[];
  readonly indexedNames: readonly string[];
},): void {
  /** Names that ought to be indexed. */
  const expected = options.expectedNames ?? REQUIRED_FIXTURE_NAMES;
  /** Expected names absent from MediaStore. */
  const missing = expected.filter(function isMissing(name,): boolean {
    return !options.indexedNames.includes(name,);
  },);
  if (missing.length > 0) {
    throw new Error(
      `prepared audio fixtures are not indexed in MediaStore: missing ${missing.join(', ')}; `
        + `MediaStore holds ${options.indexedNames.join(', ') || 'no audio rows'}. `
        + `Run \`${PREPARE_COMMAND}\` on a connected device.`,
    );
  }
  for (const extension of REQUIRED_EXTENSIONS) {
    /** Expected fixture carrying this extension. */
    const expectedForExtension = expected.find(function hasExtension(name,): boolean {
      return name.endsWith(`.${extension}`,);
    },);
    if (expectedForExtension === undefined)
      throw new Error(`prepared fixtures do not cover the required .${extension} decoder`,);
  }
}

/**
 Fails loudly unless `dumpsys package` reports the media permission granted.

 @param options - Captured package dump and the permission to verify.

 @throws Error naming the package and ungranted permission.

 @example
 ```ts
 requireGrantedPermission({ packageDump });
 ```
 */
export function requireGrantedPermission(options: {
  readonly packageDump: string;
  readonly permission?: string;
},): void {
  /** Permission whose grant is required. */
  const permission = options.permission ?? MEDIA_PERMISSION;
  if (!options.packageDump.includes(`${permission}: granted=true`,)) {
    throw new Error(
      `${APP_ID} does not hold ${permission}; run \`${PREPARE_COMMAND}\` on a connected device so the fixture `
        + 'preparation can grant it before playback coverage runs.',
    );
  }
}

/**
 Parses `am instrument -w -r` status lines into selected classes and outcomes.

 @param options - Combined instrumentation stdout and stderr.

 @returns Selected classes, pass total, and skipped or failed cases.

 @example
 ```ts
 parseInstrumentationOutput({ output });
 ```
 */
export function parseInstrumentationOutput(options: { readonly output: string; },): InstrumentationSummary {
  /** Class of the status block being read. */
  let currentClass = '';
  /** Test of the status block being read. */
  let currentTest = '';
  /** Stack reported for the status block being read. */
  let currentStack = '';
  /** Classes that actually ran at least one case. */
  const selectedClasses = new Set<string>();
  /** Cases that ended with an assumption skip. */
  const skipped: CaseOutcome[] = [];
  /** Cases that failed or errored. */
  const failures: (CaseOutcome & { readonly code: number; })[] = [];
  /** Cases that passed. */
  let passed = 0;
  for (const line of options.output.split('\n',)) {
    if (line.startsWith('INSTRUMENTATION_STATUS: class=',)) {
      currentClass = line
        .slice('INSTRUMENTATION_STATUS: class='.length,)
        .trim();
      continue;
    }
    if (line.startsWith('INSTRUMENTATION_STATUS: test=',)) {
      currentTest = line
        .slice('INSTRUMENTATION_STATUS: test='.length,)
        .trim();
      continue;
    }
    if (line.startsWith('INSTRUMENTATION_STATUS: stack=',)) {
      currentStack = line
        .slice('INSTRUMENTATION_STATUS: stack='.length,)
        .trim();
      continue;
    }
    if (!line.startsWith('INSTRUMENTATION_STATUS_CODE:',))
      continue;
    /** Numeric runner status code for the current case block. */
    const code = Number.parseInt(
      line
        .slice('INSTRUMENTATION_STATUS_CODE:'.length,)
        .trim(),
      10,
    );
    if (code === 1) {
      currentStack = '';
      continue;
    }
    if (currentClass.length === 0 || currentTest.length === 0)
      continue;
    selectedClasses.add(currentClass,);
    if (code === 0) {
      passed += 1;
    }
    else if (code === -4) {
      skipped.push({
        className: currentClass,
        stack: currentStack,
        testName: currentTest,
      },);
    }
    else {
      failures.push({
        className: currentClass,
        code,
        stack: currentStack,
        testName: currentTest,
      },);
    }
    currentStack = '';
  }
  return {
    failures,
    passed,
    selectedClasses: [...selectedClasses,].sort(),
    skipped,
    total: passed + skipped.length + failures.length,
  };
}

/**
 Fails loudly when optional status codes include failures, skips, or missing
 required classes; returns the recorded summary when coverage is complete.

 @param options - Captured output and classes the route required.

 @returns Parsed summary with selected classes and skip total.

 @throws Error naming failed, skipped, or missing coverage.

 @example
 ```ts
 checkInstrumentationResult({ output, expectedClasses: FULL_SUITE_CLASSES });
 ```
 */
export function checkInstrumentationResult(options: {
  readonly expectedClasses: readonly string[];
  readonly output: string;
},): InstrumentationSummary {
  /** Parsed status summary. */
  const summary = parseInstrumentationOutput({ output: options.output, },);
  /** Required classes absent from the run. */
  const missingClasses = options.expectedClasses.filter(function isMissing(className,): boolean {
    return !summary.selectedClasses.includes(className,);
  },);
  /** One-line description of skipped cases. */
  const skippedText = summary.skipped
    .map(function skippedCase(entry,): string {
      return `${entry.className}#${entry.testName}: ${entry.stack}`;
    },)
    .join('; ');
  /** One-line description of failed cases. */
  const failedText = summary.failures
    .map(function failedCase(entry,): string {
      return `${entry.className}#${entry.testName} (code ${String(entry.code,)}): ${entry.stack}`;
    },)
    .join('; ');
  if (summary.total === 0) {
    throw new Error(
      `instrumented run reported no executed cases; selected classes: ${
        summary.selectedClasses.join(', ') || 'none'
      }`,
    );
  }
  if (missingClasses.length > 0) {
    throw new Error(
      `instrumented run did not select required coverage classes: ${missingClasses.join(', ')}; `
        + `selected: ${summary.selectedClasses.join(', ')}`,
    );
  }
  if (summary.skipped.length > 0) {
    throw new Error(
      `instrumented run skipped ${String(summary.skipped.length,)} required case(s): ${skippedText}. `
        + `Decoder and playback coverage is incomplete; run \`${PREPARE_COMMAND}\` on a connected device.`,
    );
  }
  if (summary.failures.length > 0) {
    throw new Error(
      `instrumented run failed ${String(summary.failures.length,)} case(s): ${failedText}`,
    );
  }
  return summary;
}

/**
 Resolves the adb executable from the provisioned Android SDK.

 @returns Absolute adb path.

 @throws Error when ANDROID_HOME or ANDROID_SDK_ROOT is unset.

 @example
 ```ts
 const adb = adbPath();
 ```
 */
function adbPath(): string {
  /** Android SDK directory in the environment. */
  const sdk = process.env
    .ANDROID_HOME
    ?? process.env
      .ANDROID_SDK_ROOT;
  if ((sdk === undefined) || (sdk.trim().length === 0)) {
    throw new Error(
      'ANDROID_HOME is unset; the android-sdk tool exports it. Run `pants --no-pantsd run //:chromapm.install` at the repo root and start the run with the repository environment.',
    );
  }
  return join(
    sdk,
    'platform-tools',
    'adb',
  );
}

/**
 Builds the adb argument prefix, pinning ANDROID_SERIAL when set.

 @param args - Words after adb.

 @returns Arguments with the selected serial first.

 @example
 ```ts
 adbArguments({ args: ['get-state'] });
 ```
 */
function adbArguments(args: readonly string[],): string[] {
  /** Serial chosen by the environment. */
  const serial = process.env
    .ANDROID_SERIAL
    ?.trim();
  if ((serial === undefined) || (serial.length === 0))
    return [...args,];
  return [
    '-s',
    serial,
    ...args,
  ];
}

/**
 Runs adb and returns captured output, failing loudly on nonzero status.

 @param adb - adb executable.

 @param args - adb arguments.

 @returns Captured stdout.

 @throws Error with stderr and status when adb fails.
 */
function adbCapture(adb: string, args: readonly string[],): string {
  /** Completed adb invocation. */
  const result = spawnSync(
    adb,
    adbArguments(args,),
    {
      encoding: 'utf8',
      maxBuffer: 16 * 1024 * 1024,
    },
  );
  if (result.error !== undefined)
    throw new Error(`adb ${args.join(' ',)} failed to start: ${result.error.message}`,);
  if (result.status !== 0) {
    throw new Error(
      `adb ${args.join(' ',)} failed with status ${String(result.status,)}: ${result.stderr.trim()}`,
    );
  }
  return result.stdout;
}

/**
 Runs adb with inherited stdio and throws on nonzero status.

 @param adb - adb executable.

 @param args - adb arguments.

 @throws Error when adb fails.
 */
function adbInherit(adb: string, args: readonly string[],): void {
  execFileSync(
    adb,
    adbArguments(args,),
    { stdio: 'inherit', },
  );
}

/**
 Generates the host audio files with ffmpeg: 440 Hz stereo 48 kHz tones for
 each required decoder format.

 @param outputDirectory - Host directory receiving the generated files.

 @throws Error when ffmpeg is unavailable or exits nonzero.
 */
export function generateFixtureFiles(outputDirectory: string,): void {
  mkdirSync(outputDirectory, { recursive: true, },);
  /** Per-format ffmpeg codec and muxer arguments. */
  const formats: readonly {
    readonly args: readonly string[];
    readonly fileName: string;
    readonly muxer: string;
  }[] = [
    {
      args: [],
      fileName: REQUIRED_FIXTURE_NAMES[0],
      muxer: 'flac',
    },
    {
      args: ['-c:a', 'libopus',],
      fileName: REQUIRED_FIXTURE_NAMES[1],
      muxer: 'opus',
    },
    {
      args: ['-c:a', 'libmp3lame',],
      fileName: REQUIRED_FIXTURE_NAMES[2],
      muxer: 'mp3',
    },
  ];
  for (const format of formats) {
    /** Output file for this format. */
    const outputFile = join(outputDirectory, format.fileName,);
    /** ffmpeg process writing the encoded bytes to stdout. */
    const encoded = spawnSync(
      'ffmpeg',
      [
        '-hide_banner',
        '-loglevel',
        'error',
        '-f',
        'lavfi',
        '-i',
        `sine=frequency=${String(TONE_HERTZ,)}:duration=${String(TONE_SECONDS,)}`,
        '-ac',
        '2',
        '-ar',
        '48000',
        ...format.args,
        '-f',
        format.muxer,
        'pipe:1',
      ],
      { maxBuffer: 64 * 1024 * 1024, },
    );
    if (encoded.error !== undefined) {
      throw new Error(
        `ffmpeg could not generate ${outputFile}: ${encoded.error.message}`,
      );
    }
    if (encoded.status !== 0) {
      throw new Error(
        `ffmpeg could not generate ${outputFile}: ${encoded.stderr.toString()}`,
      );
    }
    writeFileSync(outputFile, encoded.stdout,);
    if (statSync(outputFile,).size === 0)
      throw new Error(`ffmpeg wrote an empty fixture ${outputFile}`,);
  }
}

/**
 Installs both APKs, prepares and verifies disposable fixtures, grants the
 media permission, runs instrumentation, and cleans the device fixtures up.

 @param options - Selected mode and optional device class.

 @throws Error when preparation, permission, coverage, or cleanup fails.
 */
async function runInstrumentedSuite(options: {
  readonly testClass?: string;
},): Promise<void> {
  /** adb executable from the toolchain. */
  const adb = adbPath();
  /** Connected device state, failing loudly when no device is available. */
  const state = adbCapture(adb, ['get-state',],).trim();
  if (state !== 'device') {
    throw new Error(
      `no Android device is connected in state "device" (adb get-state answered "${state}"); `
        + `connect a device or set ANDROID_SERIAL, then run \`${PREPARE_COMMAND}\`.`,
    );
  }
  /** Primary failure to rethrow after cleanup. */
  let primaryError: unknown;
  /** Whether cleanup should remove prepared device fixtures. */
  let prepared = false;
  try {
    adbInherit(adb, ['install', '-r', 'app/build/outputs/apk/debug/app-debug.apk',],);
    adbInherit(adb, ['install', '-r', 'app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk',],);
    generateFixtureFiles(HOST_FIXTURE_DIRECTORY,);
    adbInherit(adb, [
      'shell',
      'rm',
      '-rf',
      '/sdcard/Android/media/dev.monochromatic.musicplayer/MonochromaticTestFixtures',
    ],);
    adbInherit(adb, ['shell', 'mkdir', '-p', DEVICE_FIXTURE_DIRECTORY,],);
    for (const fixtureName of REQUIRED_FIXTURE_NAMES) {
      adbInherit(adb, ['push', join(HOST_FIXTURE_DIRECTORY, fixtureName,), `${DEVICE_FIXTURE_DIRECTORY}/`,],);
    }
    adbInherit(adb, ['shell', 'mkdir', '-p', DEVICE_FILES_DIRECTORY,],);
    adbInherit(adb, [
      'push',
      join(HOST_FIXTURE_DIRECTORY, REQUIRED_FIXTURE_NAMES[1],),
      `${DEVICE_FILES_DIRECTORY}/bench.opus`,
    ],);
    adbInherit(adb, [
      'push',
      join(HOST_FIXTURE_DIRECTORY, REQUIRED_FIXTURE_NAMES[0],),
      `${DEVICE_FILES_DIRECTORY}/bench.flac`,
    ],);
    prepared = true;
    const scanArgs = [
      'shell',
      'content',
      'call',
      '--uri',
      'content://media/external_primary',
      '--method',
      'scan_volume',
      '--arg',
      'external_primary',
    ];
    adbInherit(adb, scanArgs,);
    adbInherit(adb, scanArgs,);
    /** Clock reading at which index polling gives up. */
    const deadline = Date.now() + INDEX_TIMEOUT_MS;
    /** Indexed audio display names last returned by MediaStore. */
    let indexedNames: readonly string[] = [];
    let verificationError: unknown;
    while (Date.now() < deadline) {
      /** Captured MediaStore audio display names. */
      indexedNames = parseContentQueryNames({
        output: adbCapture(adb, [
          'shell',
          'content',
          'query',
          '--uri',
          'content://media/external_primary/audio/media',
          '--projection',
          '_display_name',
        ],),
      },);
      try {
        verifyPreparedFixtures({ indexedNames, },);
        verificationError = undefined;
        break;
      }
      catch (error) {
        verificationError = error;
      }
      await new Promise(function settle(resolve,): void {
        setTimeout(resolve, INDEX_POLL_MS,);
      },);
    }
    if (verificationError !== undefined)
      throw verificationError;
    adbCapture(adb, ['shell', 'pm', 'grant', APP_ID, MEDIA_PERMISSION,],);
    /** Package dump used to verify the granted permission. */
    const packageDump = adbCapture(adb, ['shell', 'dumpsys', 'package', APP_ID,],);
    requireGrantedPermission({ packageDump, },);
    /** Expected classes for this invocation. */
    const expectedClasses = options.testClass === undefined
      ? FULL_SUITE_CLASSES
      : options.testClass
        .split(',',)
        .map(function trimClass(value,): string {
          return value.trim();
        },)
        .filter(function isNamed(value,): boolean {
          return value.length > 0;
        },);
    /** Combined stdout and stderr from `am instrument`. */
    const output = adbCapture(adb, instrumentationArguments(options.testClass,),);
    // The runner writes its status stream to stdout; keep a copy visible to the caller.
    process.stdout.write(output,);
    /** Verified summary of selected classes, skips, and failures. */
    const summary = checkInstrumentationResult({
      expectedClasses,
      output,
    },);
    console.log(
      `Selected classes: ${summary.selectedClasses.join(', ')}; `
        + `tests: ${String(summary.total,)}; passed: ${String(summary.passed,)}; `
        + `skipped: ${String(summary.skipped.length,)}; failed: ${String(summary.failures.length,)}`,
    );
  }
  catch (error) {
    primaryError = error;
  }
  finally {
    if (prepared) {
      try {
        adbInherit(adb, [
          'shell',
          'rm',
          '-rf',
          '/sdcard/Android/media/dev.monochromatic.musicplayer/MonochromaticTestFixtures',
        ],);
        adbInherit(adb, [
          'shell',
          'rm',
          '-f',
          '/sdcard/Android/data/dev.monochromatic.musicplayer/files/bench.opus',
          '/sdcard/Android/data/dev.monochromatic.musicplayer/files/bench.flac',
        ],);
        const scanArgs = [
          'shell',
          'content',
          'call',
          '--uri',
          'content://media/external_primary',
          '--method',
          'scan_volume',
          '--arg',
          'external_primary',
        ];
        adbInherit(adb, scanArgs,);
        adbInherit(adb, scanArgs,);
      }
      catch (cleanupError) {
        if (primaryError === undefined)
          primaryError = cleanupError;
        else
          console.error(`fixture cleanup also failed: ${String(cleanupError,)}`,);
      }
    }
  }
  if (primaryError !== undefined)
    throw primaryError;
}

/** Mode named on the command line. */
const mode = process.argv[2];

if (import.meta.main) {
  if (mode === 'full') {
    await runInstrumentedSuite({},);
  }
  else if (mode === 'device') {
    /** Fully-qualified test class requested by the task, or its silent default. */
    const requested = (process.env
      .usage_class ?? 'dev.monochromatic.musicplayer.PeakSweepWorkerTest')
      .trim();
    await runInstrumentedSuite({
      testClass: requested.length === 0
        ? 'dev.monochromatic.musicplayer.PeakSweepWorkerTest'
        : requested,
    },);
  }
  else {
    throw new Error('usage: node bin/instrumented-runner.ts full|device',);
  }
}
