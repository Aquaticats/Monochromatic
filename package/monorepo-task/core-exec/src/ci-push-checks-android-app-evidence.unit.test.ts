/**
 What shows that a task of the Android app did its work: the words its tool prints, its report, or its APKs.

 The output lines were captured on 2026-12-24 from this package's tasks on the development host: cargo-nextest 0.9.154,
 cargo-ndk 4.1.2, Node 26, and detekt's Gradle task. The Lint report's warning was captured the same day from Android
 Lint 9.5.3 with its long explanation cut; the error beside it is that element with its severity, id and words changed, a
 stand-in for an error.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  usingTempDirectory,
  type TemporaryDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  aapt2PathOf,
  ANDROID_APP_ABIS,
  ANDROID_APP_APK,
  ANDROID_APP_DEVICE_TEST_APK,
  ANDROID_APP_LINT_REPORT,
  apkEvidenceOf,
  clippyEvidenceOf,
  detektEvidenceOf,
  lintReportEvidenceOf,
  nativeTestEvidenceOf,
  RUST_PART_CACHED_LEAD,
  typeScriptTestEvidenceOf,
  type CapturedRun,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';

/**
 cargo-nextest's closing line for the native library's tests.
 */
const NEXTEST_SUMMARY = '     Summary [   7.379s] 181 tests run: 181 passed, 0 skipped';

/**
 What cargo-ndk and Cargo printed for Clippy over both ABIs.
 */
const CLIPPY_LINES: readonly string[] = [
  '17:13:03.99 [WARN]     Building arm64-v8a (aarch64-linux-android)',
  '    Finished `release` profile [optimized] target(s) in 27.45s',
  '    Building x86_64 (x86_64-linux-android)',
  '    Finished `release` profile [optimized] target(s) in 5.93s',
];

/**
 A disposable checkout that holds the given files.

 @param files - each file's text by its path

 @returns the checkout, removed when its scope ends

 @example
 ```ts
 await using checkout = await checkoutWith({ 'a/b.txt': 'c' });
 ```
 */
async function checkoutWith(files: Readonly<Record<string, string>>,): Promise<TemporaryDirectory> {
  /**
   The disposable checkout.
   */
  const checkout = await usingTempDirectory({ prefix: 'android-app-evidence-', },);
  await Promise.all(Object.keys(files,)
    .map(async function writeOne(path: string,): Promise<void> {
      /**
       Where the file goes.
       */
      const file = join(
        checkout.path,
        path,
      );
      await mkdir(
        dirname(file,),
        { recursive: true, },
      );
      await writeFile(
        file,
        files[path] ?? '',
      );
    },),);
  return checkout;
}

/**
 A stand-in for `aapt2` and `unzip` that answers what the real ones print for the app's APK.

 @param entries - the entries the listing answers

 @returns the stand-in

 @example
 ```ts
 standInRun({ entries: [] });
 ```
 */
function standInRun({ entries, }: { readonly entries: readonly string[]; },): CapturedRun {
  return async function answer({ file, },) {
    return {
      status: 0,
      stdout: file === 'unzip'
        ? entries.join('\n',)
        // The first line `aapt2 dump badging` of build-tools 37.0.0 printed for the app's debug APK, shortened.
        : "package: name='dev.monochromatic.musicplayer' versionCode='121' versionName='0.1.21'\nminSdkVersion:'26'\n",
    };
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: nativeTestEvidenceOf.name,
      children: [
        it({
          name: 'counts the tests of nextest\'s summary',
          fn: async () => {
            expect(nativeTestEvidenceOf(['noise', NEXTEST_SUMMARY,],)
              .found,).toBe(true,);
          },
        },),
        it({
          name: 'refuses output with no summary, or a summary of no test',
          fn: async () => {
            expect(nativeTestEvidenceOf(['Compiling musicplayer-native',],)
              .found,).toBe(false,);
            expect(nativeTestEvidenceOf(['     Summary [   0.000s] 0 tests run: 0 passed, 0 skipped',],)
              .found,).toBe(false,);
          },
        },),
        it({
          name: 'says a test failed when the summary does',
          fn: async () => {
            expect(nativeTestEvidenceOf(['     Summary [   7.4s] 181 tests run: 180 passed, 1 failed, 0 skipped',],)
              .testsFailed,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: typeScriptTestEvidenceOf.name,
      children: [
        it({
          name: 'counts the tests of both of Node\'s reporters, and refuses none',
          fn: async () => {
            expect(typeScriptTestEvidenceOf(['ℹ tests 9',],)
              .found,).toBe(true,);
            expect(typeScriptTestEvidenceOf(['# tests 9',],)
              .found,).toBe(true,);
            expect(typeScriptTestEvidenceOf(['ℹ tests 0',],)
              .found,).toBe(false,);
            expect(typeScriptTestEvidenceOf([],)
              .found,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: clippyEvidenceOf.name,
      children: [
        it({
          name: 'asks that each ABI\'s build finished',
          fn: async () => {
            expect(clippyEvidenceOf(CLIPPY_LINES,)
              .found,).toBe(true,);
          },
        },),
        it({
          name: 'accepts its cached-pass line, which the host tests never accept',
          fn: async () => {
            /**
             The line the app's Clippy task prints when its restored key is cached.
             */
            const cached = `${RUST_PART_CACHED_LEAD} //package/music-player/android-app:lint.clippy`;
            expect(clippyEvidenceOf([cached,],),).toStrictEqual({
              found: true,
              testsFailed: false,
              lines: [cached,],
            },);
            expect(nativeTestEvidenceOf([cached,],).found,).toBe(false,);
          },
        },),
        it({
          name: 'refuses a run that finished the first ABI alone, and one that named no ABI',
          fn: async () => {
            expect(clippyEvidenceOf(CLIPPY_LINES.slice(
              0,
              ANDROID_APP_ABIS.length + 1,
            ),)
              .found,).toBe(false,);
            expect(clippyEvidenceOf(['    Finished `release` profile [optimized] target(s) in 1s',],)
              .found,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: detektEvidenceOf.name,
      children: [
        it({
          name: 'asks that Gradle ran the task and succeeded, and takes no up-to-date task for a run',
          fn: async () => {
            expect(detektEvidenceOf(['> Task :detektCheck', 'BUILD SUCCESSFUL in 23s',],)
              .found,).toBe(true,);
            expect(detektEvidenceOf(['> Task :detektCheck UP-TO-DATE', 'BUILD SUCCESSFUL in 1s',],)
              .found,).toBe(false,);
            expect(detektEvidenceOf(['> Task :detektCheck', 'BUILD FAILED in 24s',],)
              .found,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: lintReportEvidenceOf.name,
      children: [
        it({
          name: 'counts the report\'s errors and warnings, and names each error\'s file and line below the checkout',
          fn: async () => {
            /**
             A checkout the report's paths point into.
             */
            await using checkout = await checkoutWith({},);
            /**
             Where the report goes.
             */
            const report = join(
              checkout.path,
              ANDROID_APP_LINT_REPORT,
            );
            await mkdir(
              dirname(report,),
              { recursive: true, },
            );
            await writeFile(
              report,
              `<?xml version="1.0" encoding="UTF-8"?>
<issues format="6" by="lint 9.5.3">
    <issue
        id="InlinedApi"
        severity="Warning"
        message="Field requires API level 33 (current min is 26): \`android.Manifest.permission#POST_NOTIFICATIONS\`">
        <location file="${checkout.path}/package/a/First.kt" line="126" column="72"/>
    </issue>
    <issue
        id="NewApi"
        severity="Error"
        message="Call requires API level 33">
        <location file="${checkout.path}/package/a/Second.kt" line="7" column="1"/>
        <location file="${checkout.path}/package/a/Third.kt" line="9" column="1"/>
    </issue>
</issues>
`,
            );
            /**
             What the report says.
             */
            const evidence = await lintReportEvidenceOf({ checkout: checkout.path, },);
            expect(evidence.found,).toBe(true,);
            expect(evidence.lines,).toStrictEqual([
              'package/a/Second.kt:7: [NewApi] Call requires API level 33',
              'Android Lint: 1 errors, 1 warnings and hints',
            ],);
          },
        },),
        it({
          name: 'refuses a run that wrote no report',
          fn: async () => {
            /**
             An empty checkout.
             */
            await using checkout = await checkoutWith({},);
            /**
             What it shows.
             */
            const evidence = await lintReportEvidenceOf({ checkout: checkout.path, },);
            expect(evidence.found,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: apkEvidenceOf.name,
      children: [
        it({
          name: 'asks for both APKs and the native library of each ABI, and says they were not run on a device',
          fn: async () => {
            /**
             A checkout with both APKs.
             */
            await using checkout = await checkoutWith({
              [ANDROID_APP_APK]: 'app',
              [ANDROID_APP_DEVICE_TEST_APK]: 'tests',
            },);
            /**
             What a build with both libraries shows.
             */
            const whole = await apkEvidenceOf({
              checkout: checkout.path,
              aapt2: 'aapt2',
              run: standInRun({
                entries: ANDROID_APP_ABIS.map(function libraryOf(abi: string,): string {
                  return `lib/${abi}/libmusicplayer_native.so`;
                },),
              },),
            },);
            expect(whole.found,).toBe(true,);
            expect(whole.lines
              .filter(function saysNotRun(line: string,): boolean {
                return line.startsWith('built, not run on a device: ',);
              },)
              .length,).toBe(2,);
            /**
             What a build that lacks one ABI's library shows.
             */
            const partial = await apkEvidenceOf({
              checkout: checkout.path,
              aapt2: 'aapt2',
              run: standInRun({ entries: ['lib/arm64-v8a/libmusicplayer_native.so',], },),
            },);
            expect(partial.found,).toBe(false,);
            expect(partial.lines,).toContain('libmusicplayer_native.so for x86_64: not in the app APK',);
          },
        },),
        it({
          name: 'names the APK the build did not make',
          fn: async () => {
            /**
             A checkout with the app's APK alone, as a build leaves when the device tests do not compile.
             */
            await using checkout = await checkoutWith({ [ANDROID_APP_APK]: 'app', },);
            /**
             What that build shows.
             */
            const evidence = await apkEvidenceOf({
              checkout: checkout.path,
              aapt2: 'aapt2',
              run: standInRun({ entries: [], },),
            },);
            expect(evidence.found,).toBe(false,);
            expect(evidence.lines,).toContain(`not built: ${ANDROID_APP_DEVICE_TEST_APK}`,);
          },
        },),
      ],
    },),
    describe({
      name: aapt2PathOf.name,
      children: [
        it({
          name: 'takes the build tools the lock names, and refuses a lock that names none',
          fn: async () => {
            expect(aapt2PathOf({
              lock: { tools: { 'android-sdk': { options: { androidPackages: ['platform-tools', 'build-tools/1.2.3',], }, }, }, },
              androidHome: '/sdk',
            },),).toBe(join(
              '/sdk',
              'build-tools',
              '1.2.3',
              'aapt2',
            ),);
            expect(aapt2PathOf({
              lock: {
                tools: {
                  'android-sdk': { options: { androidPackages: ['build-tools/36.0.0', 'platform-tools', 'build-tools/37.0.0',], }, },
                },
              },
              androidHome: '/sdk',
            },),).toBe(join(
              '/sdk',
              'build-tools',
              '37.0.0',
              'aapt2',
            ),);
            let caught: unknown;
            try {
              aapt2PathOf({
                lock: {},
                androidHome: '/sdk',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(String(caught,),).toContain('build-tools/',);
          },
        },),
      ],
    },),
  ],
},);
