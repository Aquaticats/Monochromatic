/**
 What a task's files must hold before a green exit status counts: Android Lint's report, and the APKs of the
 instrumented build.

 @module
 */

import { createHash, } from 'node:crypto';
import { createReadStream, } from 'node:fs';
import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ANDROID_APP_ABIS,
  type AndroidAppEvidence,
} from './ci-push-checks-android-app-output-evidence.ts';
import { xmlTagsOf, } from './ci-push-checks-android-app-xml.ts';

//region Where the files sit

/**
 Android Lint's XML report of the debug variant, relative to the checkout.
 */
export const ANDROID_APP_LINT_REPORT = 'package/music-player/android-app/app/build/reports/lint-results-debug.xml';

/**
 The app's debug APK, relative to the checkout.
 */
export const ANDROID_APP_APK = 'package/music-player/android-app/app/build/outputs/apk/debug/app-debug.apk';

/**
 The APK that holds the tests a device runs, relative to the checkout.
 */
export const ANDROID_APP_DEVICE_TEST_APK = 'package/music-player/android-app/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk';

/**
 The native library the app cannot start without, which the APK holds once per ABI.
 */
const NATIVE_LIBRARY = 'libmusicplayer_native.so';

/**
 What the name of the SDK package that holds `aapt2` starts with.
 */
const BUILD_TOOLS_LEAD = 'build-tools/';

/**
 The severities Android Lint counts as errors.
 */
const ERROR_SEVERITIES: ReadonlySet<string> = new Set([
  'Error',
  'Fatal',
],);

//endregion Where the files sit

/**
 Whether the app's APK holds the native library of one ABI.
 */
type AbiLibrary = {
  /**
   The ABI.
   */
  readonly abi: string;
  /**
   Whether the APK holds it.
   */
  readonly present: boolean;
};

/**
 A program run whose output is read.
 */
export type CapturedRun = (request: {
  readonly file: string;
  readonly args: readonly string[];
},) => Promise<{
  readonly status: number;
  readonly stdout: string;
}>;

/**
 One field of a parsed JSON value.

 @param value - the value

 @param name - the field's name

 @returns the field, or undefined when the value is no object with that field

 @example
 ```ts
 fieldOf({ value: { a: 1 }, name: 'a' }); // 1
 ```
 */
function fieldOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): unknown {
  return ((typeof value) === 'object') && (value !== null)
    && Object.hasOwn(
      value,
      name,
    )
    ? Object.getOwnPropertyDescriptor(
      value,
      name,
    )
      ?.value
    : undefined;
}

/**
 The SDK's `aapt2`, in the newest build tools `chromapm.lock.json` names for this repository.

 @param lock - the parsed lock

 @param androidHome - the Android SDK's folder

 @returns the program's path

 @throws {@link Error} When the lock's `android-sdk` row names no build tools

 @example
 ```ts
 aapt2PathOf({ lock: { tools: { 'android-sdk': { options: { androidPackages: ['build-tools/37.0.0'] } } } }, androidHome: '/sdk' });
 // '/sdk/build-tools/37.0.0/aapt2'
 ```
 */
export function aapt2PathOf({
  lock,
  androidHome,
}: {
  readonly lock: unknown;
  readonly androidHome: string;
},): string {
  /**
   The packages the lock's SDK row names.
   */
  const packages = fieldOf({
    value: fieldOf({
      value: fieldOf({
        value: fieldOf({
          value: lock,
          name: 'tools',
        },),
        name: 'android-sdk',
      },),
      name: 'options',
    },),
    name: 'androidPackages',
  },);
  /**
   The build tools among them, oldest first.
   */
  const buildTools = (Array.isArray(packages,) ? packages : [])
    .filter(function isBuildTools(
      name: unknown,
    ): name is string {
      return ((typeof name) === 'string') && name.startsWith(BUILD_TOOLS_LEAD,);
    },)
    .toSorted(function byNumbers(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(
        right,
        'en',
        { numeric: true, },
      );
    },)
    .at(-1,);
  if (buildTools === undefined) {
    throw new Error(`chromapm.lock.json names no ${BUILD_TOOLS_LEAD}<version> package on its android-sdk row, so there is no aapt2 to read an APK with`,);
  }
  return join(
    androidHome,
    buildTools,
    'aapt2',
  );
}

/**
 Whether a file is there.

 @param path - the file

 @returns its size in bytes, or a negative number when there is no such file

 @example
 ```ts
 await sizeOf('/nowhere'); // -1
 ```
 */
async function sizeOf(path: string,): Promise<number> {
  try {
    return (await stat(path,)).size;
  }
  catch (error) {
    // A missing file is an answer here; anything else is not.
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')) return -1;
    throw error;
  }
}

/**
 The SHA-256 of a file, read a piece at a time.

 @param path - the file

 @returns the digest in hexadecimal

 @example
 ```ts
 await sha256Of('/repo/app-debug.apk');
 ```
 */
async function sha256Of(path: string,): Promise<string> {
  /**
   The digest the file's pieces go into.
   */
  const hash = createHash('sha256',);
  for await (const piece of createReadStream(path,)) {
    if (piece instanceof Uint8Array) hash.update(piece,);
  }
  return hash.digest('hex',);
}

//region Android Lint

/**
 Evidence that Android Lint looked at the app: its report, with how many errors and warnings, and each error's place.

 @param checkout - the repository

 @returns whether the report is there, with what it holds

 @example
 ```ts
 await lintReportEvidenceOf({ checkout: process.cwd() });
 ```
 */
export async function lintReportEvidenceOf({ checkout, }: { readonly checkout: string; },): Promise<AndroidAppEvidence> {
  /**
   The report's path.
   */
  const report = join(
    checkout,
    ANDROID_APP_LINT_REPORT,
  );
  if ((await sizeOf(report,)) < 0) {
    return {
      found: false,
      testsFailed: false,
      lines: [`Android Lint wrote no report at ${ANDROID_APP_LINT_REPORT}`,],
    };
  }
  /**
   The issue the walk stands in.
   */
  const issue = {
    severity: '',
    id: '',
    message: '',
  };
  /**
   How many errors and other issues the report holds.
   */
  const count = {
    errors: 0,
    others: 0,
  };
  /**
   Each error's place and words.
   */
  const errors: string[] = [];
  for (const tag of xmlTagsOf(await readFile(
    report,
    'utf8',
  ),)) {
    if ((tag.name === 'issue') && (tag.kind !== 'closing')) {
      issue.severity = tag.attributes
        .get('severity',)
        ?? '';
      issue.id = tag.attributes
        .get('id',)
        ?? '';
      issue.message = (tag.attributes
        .get('message',)
        ?? '').split(
        '\n',
        1,
        )[0] ?? '';
      if (ERROR_SEVERITIES.has(issue.severity,)) count.errors += 1;
      else count.others += 1;
      continue;
    }
    if ((tag.name !== 'location') || (tag.kind === 'closing')
      || (!ERROR_SEVERITIES.has(issue.severity,))) continue;
    /**
     The file the error is in, as the repository names it.
     */
    const file = (tag.attributes
      .get('file',)
      ?? '').replace(
      `${checkout}/`,
      '',
      );
    errors.push(`${file}:${tag.attributes
      .get('line',)
      ?? ''}: [${issue.id}] ${issue.message}`,);
    // One place per error is enough to find it, and an issue may name several.
    issue.severity = '';
  }
  return {
    found: true,
    testsFailed: false,
    lines: [
      ...errors,
      `Android Lint: ${String(count.errors,)} errors, ${String(count.others,)} warnings and hints`,
    ],
  };
}

//endregion Android Lint

//region The APKs

/**
 What identifies one built APK.

 @param checkout - the repository

 @param path - the APK, relative to it

 @param aapt2 - the SDK's `aapt2`

 @param run - how a program is run and read

 @returns whether it is there and readable, with its size, digest and package line

 @example
 ```ts
 await apkIdentityOf({ checkout, path: ANDROID_APP_APK, aapt2, run });
 ```
 */
async function apkIdentityOf({
  checkout,
  path,
  aapt2,
  run,
}: {
  readonly checkout: string;
  readonly path: string;
  readonly aapt2: string;
  readonly run: CapturedRun;
},): Promise<{
  readonly found: boolean;
  readonly line: string;
}> {
  /**
   The APK's place on disk.
   */
  const file = join(
    checkout,
    path,
  );
  /**
   Its size, which also says whether it is there.
   */
  const size = await sizeOf(file,);
  if (size < 0) {
    return {
      found: false,
      line: `not built: ${path}`,
    };
  }
  /**
   What `aapt2` reads out of its manifest.
   */
  const badging = await run({
    file: aapt2,
    args: [
      'dump',
      'badging',
      file,
    ],
  },);
  /**
   The line that names the package and its version.
   */
  const packageLine = badging.stdout
    .split('\n',)
    .find(function isPackage(line: string,): boolean {
      return line.startsWith('package:',);
    },);
  return {
    found: (badging.status === 0) && (packageLine !== undefined),
    line: `built, not run on a device: ${path}, ${String(size,)} bytes, SHA-256 ${await sha256Of(file,)}, ${packageLine ?? 'its manifest could not be read'}`,
  };
}

/**
 Evidence that the instrumented build made both APKs, and that the app's holds its native library for each ABI.

 @param checkout - the repository

 @param aapt2 - the SDK's `aapt2`

 @param run - how a program is run and read

 @returns whether both APKs and both libraries are there, with each APK's identity

 @example
 ```ts
 await apkEvidenceOf({ checkout, aapt2, run });
 ```
 */
export async function apkEvidenceOf({
  checkout,
  aapt2,
  run,
}: {
  readonly checkout: string;
  readonly aapt2: string;
  readonly run: CapturedRun;
},): Promise<AndroidAppEvidence> {
  /**
   What identifies each APK.
   */
  const identities = await Promise.all([
    ANDROID_APP_APK,
    ANDROID_APP_DEVICE_TEST_APK,
  ].map(async function identify(path: string,) {
    return await apkIdentityOf({
      checkout,
      path,
      aapt2,
      run,
    },);
  },),);
  /**
   The app APK's entries, or nothing when it cannot be listed.
   */
  const listing = (await sizeOf(join(
    checkout,
    ANDROID_APP_APK,
  ),)) < 0
    ? {
      status: 1,
      stdout: '',
    }
    : await run({
      file: 'unzip',
      args: [
        '-Z1',
        join(
          checkout,
          ANDROID_APP_APK,
        ),
      ],
    },);
  /**
   Every entry of the app's APK.
   */
  const entries = new Set(listing.stdout
    .split('\n',),);
  /**
   Whether the native library of each ABI is among them.
   */
  const libraries = ANDROID_APP_ABIS.map(function libraryOf(abi: string,): AbiLibrary {
    return {
      abi,
      present: entries.has(`lib/${abi}/${NATIVE_LIBRARY}`,),
    };
  },);
  return {
    found: identities.every(function isFound({ found, },): boolean {
      return found;
    },) && libraries.every(function isPresent(library: AbiLibrary,): boolean {
      return library.present;
    },),
    testsFailed: false,
    lines: [
      ...identities.map(function lineOf({ line, },): string {
        return line;
      },),
      ...libraries.map(function lineOf(library: AbiLibrary,): string {
        return `${NATIVE_LIBRARY} for ${library.abi}: ${library.present ? 'in the app APK' : 'not in the app APK'}`;
      },),
    ],
  };
}

//endregion The APKs
