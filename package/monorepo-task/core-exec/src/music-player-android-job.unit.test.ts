/**
 Exercises the steps of the Music Player release's Android job: `music-player-android-job.ts` is run as the workflow runs
 it, and the rules it applies to an APK are read from the built entry point.

 The Android tools are stand-ins: an "APK" here is a JSON file that says what `aapt2`, `unzip` and `apksigner` print
 about it. The lines the stand-ins print are the forms those tools printed for the arm64 APK of release
 `music-player-v0.1.21` with build-tools 37.0.0, except where a comment says a line is made up. `keytool` is a stand-in
 that records its arguments; `base64`, `cmp`, `du` and `cp` are the machine's own.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readFile,
  readdir,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  ANDROID_ABIS,
  androidComponentsDigest,
  badgingProblems,
  buildToolsVersionOf,
  certificateDigest,
  certificateProblems,
  listingProblems,
  missingNoticeNames,
  REQUIRED_NOTICE_NAMES,
} from '../dist/final/node/testing-music-player-release.mjs';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { writeScript, } from './github-actions-step-fixture-process.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region The program and the values of one run

/**
 The step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-android-job.ts',);

/**
 The pinned toolchain the fixture's lock records.
 */
const TOOLCHAIN = 'nightly-2026-12-17';

/**
 The build-tools version the fixture's lock records.
 */
const BUILD_TOOLS = '37.0.0';

/**
 The SDK packages the fixture's lock records.
 */
const PACKAGES = [
  'platforms/android-37.2',
  `build-tools/${BUILD_TOOLS}`,
  'platform-tools',
];

/**
 A made-up NDK version.
 */
const NDK = '30.0.1';

/**
 The product version of the run.
 */
const VERSION = '0.1.21';

/**
 The version code of that version.
 */
const VERSION_CODE = '121';

/**
 The application id.
 */
const PACKAGE = 'dev.monochromatic.musicplayer';

/**
 The digest of the project release certificate, made up.
 */
const PROJECT_DIGEST = 'project-release-certificate-digest';

/**
 The digest of a key made for one run, made up.
 */
const THROWAWAY_DIGEST = 'throwaway-certificate-digest';

/**
 The characters a throwaway password is made of.
 */
const ALPHANUMERIC = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';

/**
 Where Gradle writes the release APKs.
 */
const BUILT = 'package/music-player/android-app/app/build/outputs/apk/release';

/**
 Where the notices task writes.
 */
const NOTICES = 'package/music-player/android-app/app/build/third-party-licenses/THIRD-PARTY-LICENSES.txt';

/**
 Notices that name everything a release must name, made up around the required names.
 */
const NOTICES_TEXT = `${REQUIRED_NOTICE_NAMES.join('1.0\n',)}1.0\n`;

/**
 The line `aapt2 dump badging` starts with for an APK of this run.
 */
const IDENTITY = `package: name='${PACKAGE}' versionCode='${VERSION_CODE}' versionName='${VERSION}' platformBuildVersionName='17' platformBuildVersionCode='37' compileSdkVersion='37' compileSdkVersionCodename='17'`;

/**
 What a stand-in APK tells the stand-in tools.
 */
type StandInApk = {
  /**
   What `aapt2 dump badging` prints.
   */
  readonly badging: string;
  /**
   What `unzip -Z1` lists.
   */
  readonly listing: readonly string[];
  /**
   The bytes of the packaged notices.
   */
  readonly notices: string;
  /**
   What `apksigner verify --print-certs` prints.
   */
  readonly certificates: string;
};

/**
 The parts of a stand-in APK a test changes.
 */
type StandInApkChange = {
  /**
   What `aapt2 dump badging` prints.
   */
  readonly badging?: string;
  /**
   What `unzip -Z1` lists.
   */
  readonly listing?: readonly string[];
  /**
   The bytes of the packaged notices.
   */
  readonly notices?: string;
  /**
   What `apksigner verify --print-certs` prints.
   */
  readonly certificates?: string;
};

/**
 A stand-in APK that is everything a release promises.

 @param abi - ABI the APK is for

 @returns The stand-in

 @example
 ```ts
 const apk = goodApk('x86_64',);
 ```
 */
function goodApk(abi: string,): StandInApk {
  return {
    badging: `${IDENTITY}\nminSdkVersion:'26'\ntargetSdkVersion:'37'\napplication-label:'Music Player'\n`,
    listing: [
      `lib/${abi}/libandroidx.graphics.path.so`,
      `lib/${abi}/libmusicplayer_native.so`,
      'assets/THIRD-PARTY-LICENSES.txt',
    ],
    notices: NOTICES_TEXT,
    certificates: `Verifies\nNumber of signers: 1\nV2 Signer: certificate SHA-256 digest: ${PROJECT_DIGEST}\n`,
  };
}

/**
 Source of the stand-in `aapt2`.
 */
const AAPT2_SOURCE = `
const apk = JSON.parse(require('node:fs').readFileSync(process.argv.at(-1), 'utf8'));
process.stdout.write(apk.badging);
`;

/**
 Source of the stand-in `apksigner`.
 */
const APKSIGNER_SOURCE = `
const apk = JSON.parse(require('node:fs').readFileSync(process.argv.at(-1), 'utf8'));
process.stdout.write(apk.certificates);
`;

/**
 Source of the stand-in `unzip`, which answers `-p <apk> <entry>` and `-Z1 <apk>`.
 */
const UNZIP_SOURCE = `
const [mode, path] = process.argv.slice(2);
const apk = JSON.parse(require('node:fs').readFileSync(path, 'utf8'));
if (mode === '-p') process.stdout.write(apk.notices);
else if (mode === '-Z1') process.stdout.write(apk.listing.map((name) => name + '\\n').join(''));
else process.exit(10);
`;

/**
 Writes a file of the fixture's checkout, making its folder.

 @param fixture - The disposable runner
 @param path - Path under the checkout
 @param text - Contents

 @example
 ```ts
 await put({ fixture, path: 'a/b', text: 'c', },);
 ```
 */
async function put(
  {
    fixture,
    path,
    text,
  }: {
    readonly fixture: StepFixture;
    readonly path: string;
    readonly text: string;
  },
): Promise<void> {
  /**
   The whole path.
   */
  const full = join(fixture.checkout, path,);
  await mkdir(dirname(full,), { recursive: true, },);
  await writeFile(full, text,);
}

/**
 The environment of the "Verify and package the APK" step.

 @param fixture - The disposable runner
 @param useReleaseKey - Whether the run signs with the project key

 @returns The variables

 @example
 ```ts
 const env = verifyEnvironment({ fixture, useReleaseKey: true, },);
 ```
 */
function verifyEnvironment(
  {
    fixture,
    useReleaseKey,
  }: {
    readonly fixture: StepFixture;
    readonly useReleaseKey: boolean;
  },
): Readonly<Record<string, string>> {
  return {
    ANDROID_HOME: join(fixture.root, 'sdk',),
    VERSION,
    VERSION_CODE,
    EXPECTED_PACKAGE: PACKAGE,
    USE_RELEASE_KEY: String(useReleaseKey,),
    EXPECTED_ANDROID_CERT_SHA256: PROJECT_DIGEST,
  };
}

/**
 Runs the verify step over stand-in APKs, which a test may change.

 @param change - Changes to the arm64 APK
 @param changeAll - Changes to every APK
 @param notices - The notices the notices task wrote
 @param useReleaseKey - Whether the run signs with the project key

 @returns What the step left, and the runner's folders read before it is removed

 @example
 ```ts
 const { run, } = await verify({ change: { notices: 'other', }, },);
 ```
 */
async function verify(
  {
    change = {},
    changeAll = {},
    notices = NOTICES_TEXT,
    useReleaseKey = true,
  }: {
    readonly change?: StandInApkChange;
    readonly changeAll?: StandInApkChange;
    readonly notices?: string;
    readonly useReleaseKey?: boolean;
  },
): Promise<{
  readonly run: StepRun;
  readonly staged: readonly string[];
}> {
  await using fixture = await createStepFixture();
  await fixture.writeLock({ tools: { 'android-sdk': { options: { androidPackages: PACKAGES, }, }, }, },);
  /**
   The stand-in build-tools.
   */
  const buildTools = join(fixture.root, 'sdk/build-tools', BUILD_TOOLS,);
  await mkdir(buildTools, { recursive: true, },);
  await writeScript({ path: join(buildTools, 'aapt2',), source: AAPT2_SOURCE, },);
  await writeScript({ path: join(buildTools, 'apksigner',), source: APKSIGNER_SOURCE, },);
  await fixture.writeProgram({ name: 'unzip', source: UNZIP_SOURCE, },);
  await put({ fixture, path: NOTICES, text: notices, },);
  await Promise.all(ANDROID_ABIS.map(async function writeApk(abi: string,) {
    await put({
      fixture,
      path: `${BUILT}/app-${abi}-release.apk`,
      text: JSON.stringify({
        ...goodApk(abi,),
        ...changeAll,
        ...(abi === 'arm64-v8a' ? change : {}),
      },),
    },);
  },),);
  /**
   What the step left.
   */
  const run = await fixture.run({
    command: [process.execPath, PROGRAM, 'verify-and-package',],
    env: verifyEnvironment({ fixture, useReleaseKey, },),
  },);
  return {
    run,
    staged: run.status === 0 ? (await readdir(join(fixture.checkout, 'dist',),)).toSorted() : [],
  };
}

/**
 The release files the Android job stages.
 */
const STAGED = [
  `music-player-${VERSION}-android-arm64-v8a.apk`,
  `music-player-${VERSION}-android-third-party-licenses.txt`,
  `music-player-${VERSION}-android-x86_64.apk`,
];

//endregion The program and the values of one run

await describe({
  name: 'music player release Android job',
  children: [
    //region The rules an APK is held to

    describe({
      name: 'APK checks',
      children: [
        it({
          name: 'names every required notice entry that is missing, and none for complete notices',
          fn: async function notices() {
            expect(missingNoticeNames(NOTICES_TEXT,),).toEqual([],);
            expect(missingNoticeNames('',),).toEqual([...REQUIRED_NOTICE_NAMES,],);
          },
        },),
        it({
          name: 'requires the Rust decoder and the attributions kept outside the registry entries',
          fn: async function checkAudioNotices() {
            for (const entry of [
              'opus1 ',
              'oxideav-opus ',
              'rusty_vorbis ',
              'Opus decoder and original authors',
              'Mata Network AAC, MP3 and Vorbis decoders',
              'src/tag_dictionary.rs',
            ]) {
              // An old binary can carry both of these names without the new code.
              const stale = `${NOTICES_TEXT.replace(entry, '',)}symphonia 0.6.1\nopusic-sys 0.7.3\n`;
              expect(missingNoticeNames(stale,),).toEqual([entry,],);
            }
          },
        },),
        it({
          name: 'accepts the identity of the run and refuses another version or a debuggable APK',
          fn: async function identity() {
            const request = { asset: 'a.apk', expectedPackage: PACKAGE, versionCode: VERSION_CODE, version: VERSION, };
            expect(badgingProblems({ ...request, badging: `${IDENTITY}\n`, },),).toEqual([],);
            expect(badgingProblems({ ...request, versionCode: `${VERSION_CODE}0`, badging: IDENTITY, },),)
              .toEqual([`a.apk identity differs from: package: name='${PACKAGE}' versionCode='${VERSION_CODE}0' versionName='${VERSION}'`,],);
            // Made up: the release APKs print no such line, which is why the check exists.
            expect(badgingProblems({ ...request, badging: `${IDENTITY}\napplication-debuggable\n`, },),)
              .toEqual(['a.apk is debuggable.',],);
          },
        },),
        it({
          name: 'wants the library of its own ABI, no other ABI folder and no unused Turso object',
          fn: async function libraries() {
            const abi = 'x86_64';
            const good = goodApk(abi,).listing.join('\n',);
            expect(listingProblems({ listing: good, abi, asset: 'a.apk', },),).toEqual([],);
            expect(listingProblems({ listing: 'assets/x', abi, asset: 'a.apk', },),)
              .toEqual([`lib/${abi}/libmusicplayer_native.so is missing from a.apk.`,],);
            for (const foreign of ['arm64-v8a', 'armeabi-v7a', 'x86',]) {
              expect(listingProblems({ listing: `${good}\nlib/${foreign}/libother.so`, abi, asset: 'a.apk', },),)
                .toEqual(['a.apk carries a native library for another ABI.',],);
            }
            expect(listingProblems({ listing: `${good}\nlib/${abi}/libturso_sqlite3.so`, abi, asset: 'a.apk', },),)
              .toEqual(['a.apk packages a Turso shared object that nothing loads.',],);
          },
        },),
        it({
          name: 'reads the digest of the first certificate line and holds it to the key the run signs with',
          fn: async function certificates() {
            const printed = `V2 Signer: certificate DN: CN=Music Player release, O=Monochromatic\nV2 Signer: certificate SHA-256 digest: ${PROJECT_DIGEST}\nV2 Signer: public key SHA-256 digest: other\n`;
            expect(certificateDigest(printed,),).toBe(PROJECT_DIGEST,);
            expect(certificateDigest('Verifies\n',),).toBe('',);
            const request = { asset: 'a.apk', projectDigest: PROJECT_DIGEST, };
            expect(certificateProblems({ ...request, digest: PROJECT_DIGEST, useReleaseKey: true, },),).toEqual([],);
            expect(certificateProblems({ ...request, digest: THROWAWAY_DIGEST, useReleaseKey: false, },),).toEqual([],);
            expect(certificateProblems({ ...request, digest: THROWAWAY_DIGEST, useReleaseKey: true, },),)
              .toEqual([`a.apk certificate ${THROWAWAY_DIGEST} is not the project release certificate.`,],);
            expect(certificateProblems({ ...request, digest: PROJECT_DIGEST, useReleaseKey: false, },),)
              .toEqual(['A throwaway build carries the release certificate.',],);
          },
        },),
        it({
          name: 'reads the newest build-tools version of the lock',
          fn: async function buildToolsVersion() {
            expect(buildToolsVersionOf({ tools: { 'android-sdk': { options: { androidPackages: PACKAGES, }, }, }, },),)
              .toBe(BUILD_TOOLS,);
            expect(buildToolsVersionOf({
              tools: {
                'android-sdk': { options: { androidPackages: ['platform-tools', 'build-tools/36.0.0', `build-tools/${BUILD_TOOLS}`,], }, },
              },
            },),).toBe(BUILD_TOOLS,);
          },
        },),
      ],
    },),

    //endregion The rules an APK is held to

    //region Reading the lock

    describe({
      name: 'cache-key-parts',
      children: [
        it({
          name: 'writes the pinned toolchain and a digest that follows the component list',
          fn: async function parts() {
            await using fixture = await createStepFixture();
            await fixture.writeLock({ tools: { rust: { version: TOOLCHAIN, }, 'android-sdk': { options: { androidPackages: PACKAGES, }, }, }, },);
            const run = await fixture.run({ command: [process.execPath, PROGRAM, 'cache-key-parts',], env: {}, },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe(`toolchain=${TOOLCHAIN}\ncomponents=${androidComponentsDigest(PACKAGES,)}\n`,);
            // The NDK stands in no lock row, so the key takes it from the machine: what one NDK linked is not another's.
            const machine = `${fixture.runnerTemp}/machine-sdk`;
            await mkdir(`${machine}/ndk/${NDK}/meta`, { recursive: true, },);
            await writeFile(`${machine}/ndk/${NDK}/meta/abis.json`, '{}',);
            const withNdk = await fixture.run({ command: [process.execPath, PROGRAM, 'cache-key-parts',], env: { ANDROID_HOME: machine, }, },);
            expect(withNdk.githubOutput,).toContain(`components=${androidComponentsDigest([...PACKAGES, `ndk/${NDK}`,],)}\n`,);
            expect(androidComponentsDigest([...PACKAGES, `ndk/${NDK}`,],),).not.toBe(androidComponentsDigest(PACKAGES,),);
          },
        },),
        ...([
          ['no Rust version', {}, '::error::Could not read the Rust version from chromapm.lock.json.\n',],
          ['a floating channel', { rust: { version: 'nightly', }, }, "::error::Unexpected Rust version in chromapm.lock.json: 'nightly'\n",],
          ['no Android packages', { rust: { version: TOOLCHAIN, }, }, '::error::Could not read the Android components from chromapm.lock.json.\n',],
        ] as const).map(function refusal([label, tools, message,]) {
          return it({
            name: `refuses a lock with ${label} and writes no output`,
            fn: async function refuses() {
              await using fixture = await createStepFixture();
              await fixture.writeLock({ tools, },);
              const run = await fixture.run({ command: [process.execPath, PROGRAM, 'cache-key-parts',], env: {}, },);
              expect(run.status,).toBe(1,);
              expect(run.stdout,).toBe(message,);
              expect(run.githubOutput,).toBe('',);
            },
          },);
        },),
      ],
    },),
    describe({
      name: 'export-android-sdk',
      children: [
        it({
          name: 'hands both SDK names of the toolchain declaration to the job, and links the machine\'s NDK into that SDK',
          fn: async function exportsNames() {
            await using fixture = await createStepFixture();
            const machine = `${fixture.runnerTemp}/machine-sdk`;
            const sdk = `${fixture.runnerTemp}/installed-sdk`;
            await mkdir(`${machine}/ndk/${NDK}/meta`, { recursive: true, },);
            await writeFile(`${machine}/ndk/${NDK}/meta/abis.json`, '{}',);
            await put({ fixture, path: '.cache/chromapm.env.json', text: JSON.stringify({ ANDROID_HOME: sdk, ANDROID_SDK_ROOT: '/opt/root', PATH: '/x', },), },);
            const run = await fixture.run({
              command: [process.execPath, PROGRAM, 'export-android-sdk',],
              env: { ANDROID_HOME: machine, GITHUB_ACTIONS: 'true', },
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubEnv,).toBe(`ANDROID_HOME=${sdk}\nANDROID_SDK_ROOT=/opt/root\n`,);
            expect(run.stdout,).toContain(`Android NDK ${NDK}`,);
            expect(await readFile(`${sdk}/ndk/${NDK}/meta/abis.json`, 'utf8',),).toBe('{}',);
          },
        },),
        it({
          name: 'refuses a declaration that leaves one of the two out',
          fn: async function refusesMissing() {
            await using fixture = await createStepFixture();
            await put({ fixture, path: '.cache/chromapm.env.json', text: JSON.stringify({ ANDROID_HOME: '/opt/sdk', },), },);
            const run = await fixture.run({ command: [process.execPath, PROGRAM, 'export-android-sdk',], env: {}, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::.cache/chromapm.env.json names no ANDROID_SDK_ROOT.',);
            expect(run.githubEnv,).toBe('',);
          },
        },),
      ],
    },),

    //endregion Reading the lock

    //region The signing keys

    describe({
      name: 'restore-release-key',
      children: [
        it({
          name: 'decodes the keystore into a private file and hands the signing values to the job, printing none',
          fn: async function restores() {
            await using fixture = await createStepFixture();
            const keystore = Buffer.from([0, 1, 2, 255, 254, 10, 13, 0,],);
            const run = await fixture.run({
              command: [process.execPath, PROGRAM, 'restore-release-key',],
              env: { KEYSTORE_BASE64: keystore.toString('base64',), KEYSTORE_PASSWORD: 'store secret', KEY_ALIAS: 'the-alias', KEY_PASSWORD: 'key secret', },
            },);
            expect(run.status,).toBe(0,);
            const path = `${fixture.runnerTemp}/music-player-release.p12`;
            expect(await readFile(path,),).toEqual(keystore,);
            // The permission bits are the low nine of the mode.
            expect((await stat(path,)).mode % 0o1000,).toBe(0o600,);
            expect(run.githubEnv,).toBe(`MUSIC_PLAYER_KEYSTORE_FILE=${path}\nMUSIC_PLAYER_KEYSTORE_PASSWORD=store secret\nMUSIC_PLAYER_KEY_ALIAS=the-alias\nMUSIC_PLAYER_KEY_PASSWORD=key secret\n`,);
            expect(`${run.stdout}${run.stderr}`,).toBe('',);
          },
        },),
        it({
          name: 'stops on a secret that is not base64 and hands the job nothing',
          fn: async function damaged() {
            await using fixture = await createStepFixture();
            const run = await fixture.run({
              command: [process.execPath, PROGRAM, 'restore-release-key',],
              env: { KEYSTORE_BASE64: 'not*base64', KEYSTORE_PASSWORD: 'p', KEY_ALIAS: 'a', KEY_PASSWORD: 'p', },
            },);
            expect(run.status,).toBe(1,);
            expect(run.githubEnv,).toBe('',);
          },
        },),
        it({
          name: 'stops, naming the variable, when a secret is not handed to the step',
          fn: async function unset() {
            await using fixture = await createStepFixture();
            const run = await fixture.run({ command: [process.execPath, PROGRAM, 'restore-release-key',], env: {}, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('The environment variable KEYSTORE_BASE64 is not set',);
          },
        },),
      ],
    },),
    describe({
      name: 'create-throwaway-key',
      children: [
        it({
          name: 'masks the password before keytool runs and gives the store and the key that one password',
          fn: async function creates() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'keytool',
              source: `
const fs = require('node:fs');
const path = require('node:path');
const argv = process.argv.slice(2);
fs.writeFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'keytool.json'), JSON.stringify(argv));
fs.writeFileSync(argv[argv.indexOf('-keystore') + 1], 'store');
console.log('keytool ran');
`,
            },);
            const run = await fixture.run({ command: [process.execPath, PROGRAM, 'create-throwaway-key',], env: {}, },);
            expect(run.status,).toBe(0,);
            const argv = JSON.parse(await readFile(join(fixture.records, 'keytool.json',), 'utf8',),) as readonly string[];
            const password = argv[argv.indexOf('-storepass',) + 1] ?? '';
            // Nothing Gradle, keytool or a runner file would need quoted.
            expect(password,).not.toBe('',);
            for (const character of password)
              expect(ALPHANUMERIC,).toContain(character,);
            expect(argv[argv.indexOf('-keypass',) + 1],).toBe(password,);
            expect(run.stdout,).toBe(`::add-mask::${password}\nkeytool ran\n`,);
            const path = `${fixture.runnerTemp}/throwaway.p12`;
            expect((await stat(path,)).mode % 0o1000,).toBe(0o600,);
            expect(run.githubEnv,).toBe(`MUSIC_PLAYER_KEYSTORE_FILE=${path}\nMUSIC_PLAYER_KEYSTORE_PASSWORD=${password}\nMUSIC_PLAYER_KEY_ALIAS=throwaway\nMUSIC_PLAYER_KEY_PASSWORD=${password}\n`,);
          },
        },),
        it({
          name: 'ends with keytool\'s status and hands the job no key when keytool fails',
          fn: async function fails() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({ name: 'keytool', source: 'process.exit(3);', },);
            const run = await fixture.run({ command: [process.execPath, PROGRAM, 'create-throwaway-key',], env: {}, },);
            expect(run.status,).toBe(3,);
            expect(run.githubEnv,).toBe('',);
          },
        },),
      ],
    },),

    //endregion The signing keys

    //region The APKs

    describe({
      name: 'verify-and-package',
      children: [
        it({
          name: 'stages the notices and one APK per ABI under their release names and publishes them',
          fn: async function packages() {
            const { run, staged, } = await verify({},);
            expect(run.stderr,).toBe('',);
            expect(run.status,).toBe(0,);
            expect(staged,).toEqual(STAGED,);
            expect(run.githubOutput,).toBe([
              `notices=dist/music-player-${VERSION}-android-third-party-licenses.txt`,
              'assets<<ANDROID_ASSETS_EOF',
              `dist/music-player-${VERSION}-android-arm64-v8a.apk`,
              `dist/music-player-${VERSION}-android-x86_64.apk`,
              'ANDROID_ASSETS_EOF',
              '',
            ].join('\n',),);
            expect(run.stdout,).toContain(`${IDENTITY}\nminSdkVersion:'26'\ntargetSdkVersion:'37'\nVerifies\n`,);
          },
        },),
        it({
          name: 'accepts throwaway certificates on a run without the release key, and refuses the project one there',
          fn: async function throwaway() {
            const signed = await verify({
              changeAll: { certificates: `V2 Signer: certificate SHA-256 digest: ${THROWAWAY_DIGEST}\n`, },
              useReleaseKey: false,
            },);
            expect(signed.run.status,).toBe(0,);
            expect(signed.staged,).toEqual(STAGED,);
            const leaked = await verify({ useReleaseKey: false, },);
            expect(leaked.run.status,).toBe(1,);
            expect(leaked.run.stdout,).toContain('::error::A throwaway build carries the release certificate.',);
          },
        },),
        ...([
          ['notices that name too little', { notices: 'nothing', }, "::error::The APK's license notices do not name androidx.media3:media3-session:",],
          ['an APK of another version', { change: { badging: "package: name='other'\n", }, }, 'identity differs from:',],
          ['packaged notices that differ', { change: { notices: 'other', }, }, 'differs from the notices the notices task wrote.',],
          ['an APK without its library', { change: { listing: ['assets/THIRD-PARTY-LICENSES.txt',], }, }, 'libmusicplayer_native.so is missing from',],
          ['a certificate that is not the project one', { change: { certificates: `V2 Signer: certificate SHA-256 digest: ${THROWAWAY_DIGEST}\n`, }, }, 'is not the project release certificate.',],
        ] as const).map(function refusal([label, request, message,]) {
          return it({
            name: `refuses ${label} and publishes no APK`,
            fn: async function refuses() {
              const { run, } = await verify(request,);
              expect(run.status,).toBe(1,);
              expect(run.stdout,).toContain(message,);
              expect(run.githubOutput,).not.toContain('ANDROID_ASSETS_EOF',);
            },
          },);
        },),
      ],
    },),

    //endregion The APKs

    //region Trimming

    describe({
      name: 'trim-native-target',
      children: [
        it({
          name: 'removes this repository\'s own artifacts and keeps the dependencies\'',
          fn: async function trims() {
            await using fixture = await createStepFixture();
            const root = 'package/music-player/android-app/rust/target';
            const removed = [
              'release/libmusicplayer_native.so',
              'release/own.d',
              'release/incremental/unit/file',
              'aarch64-linux-android/release/deps/libsearch_core-1.rlib',
              'aarch64-linux-android/release/deps/libmonochromatic_audio_decode-4.rlib',
              'aarch64-linux-android/release/build/sound-output-recovery-2/out',
              'x86_64-linux-android/release/.fingerprint/paired_text-3/lib',
            ];
            const kept = [
              'release/.hidden.so',
              'release/keep.rlib',
              'release/deps/libserde-1.rlib',
              'release/deps/monochromatic_trash_and_put_backx',
              'aarch64-linux-android/release/build/libc-4/out',
              'debug/deps/libsearch_core-1.rlib',
            ];
            await Promise.all([...removed, ...kept,].map(async function write(path: string,) {
              await put({ fixture, path: `${root}/${path}`, text: path, },);
            },),);
            await symlink('libserde-1.rlib', join(fixture.checkout, root, 'release/deps/musicplayer-native-link',),);
            const run = await fixture.run({ command: [process.execPath, PROGRAM, 'trim-native-target',], env: {}, },);
            expect(run.status,).toBe(0,);
            const left = (await readdir(join(fixture.checkout, root,), { recursive: true, withFileTypes: true, },))
              .filter(function isNotFolder(entry,) {
                return !entry.isDirectory();
              },)
              .map(function relativePath(entry,) {
                return join(entry.parentPath, entry.name,).slice(join(fixture.checkout, root,).length + 1,);
              },)
              .toSorted();
            expect(left,).toEqual(kept.toSorted(),);
          },
        },),
        it({
          name: 'succeeds with no target folder to trim',
          fn: async function noTarget() {
            await using fixture = await createStepFixture();
            const run = await fixture.run({ command: [process.execPath, PROGRAM, 'trim-native-target',], env: {}, },);
            expect(run.status,).toBe(0,);
          },
        },),
      ],
    },),

    //endregion Trimming

    it({
      name: 'refuses a step it does not know, naming the ones it does',
      fn: async function unknownStep() {
        await using fixture = await createStepFixture();
        const run = await fixture.run({ command: [process.execPath, PROGRAM, 'verify',], env: {}, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('Unknown step "verify"',);
        expect(run.stderr,).toContain('verify-and-package',);
      },
    },),
  ],
},);
