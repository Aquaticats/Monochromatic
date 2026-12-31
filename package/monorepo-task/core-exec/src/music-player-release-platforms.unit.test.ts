/**
 Checks the platform table of `.github/workflows/music-player-release.yml`: that every platform the release publishes has
 one record, that each record's matrix leg and artifact name are the ones its job reads, and that the release files of the
 whole table are exactly the files the runbook promises.

 The table is read from the built entry point (`../dist/final/node/testing.mjs`), which is the artifact the workflow's
 step programs import; the release's file list is the one `doc/runbook/release-the-music-player.md` publishes under
 "What a release is".

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  alpineTestLegs,
  CHECKSUMS_RELEASE_FILE,
  DESKTOP_NOTICES_RELEASE_FILE,
  desktopHosts,
  desktopLegs,
  MACOS_PLATFORM_ID,
  muslLegs,
  PLATFORMS,
  type Platform,
  platformsOf,
  releaseFilesOf,
  windowsTestLegs,
} from '../dist/final/node/testing-music-player-release.mjs';

//region The release's own contract

/**
 The version every release file name of these tests carries.
 */
const VERSION = '0.1.15';

/**
 Every release file a release of all platforms publishes, as `doc/runbook/release-the-music-player.md` lists them under
 "What a release is", with the checksums file the release job adds beside them.
 */
const RELEASE_FILES = [
  'dev.monochromatic.musicplayer.flatpak',
  'music-player-0.1.15-android-arm64-v8a.apk',
  'music-player-0.1.15-android-third-party-licenses.txt',
  'music-player-0.1.15-android-x86_64.apk',
  'music-player-0.1.15-desktop-third-party-licenses.txt',
  'music-player-0.1.15-linux-arm64.tar.gz',
  'music-player-0.1.15-linux-musl-arm64.tar.gz',
  'music-player-0.1.15-linux-musl-x64.tar.gz',
  'music-player-0.1.15-linux-x64.tar.gz',
  'music-player-0.1.15-macos-arm64.dmg',
  'music-player-0.1.15-windows-arm64-setup.exe',
  'music-player-0.1.15-windows-arm64.exe',
  'music-player-0.1.15-windows-x64-gnu-setup.exe',
  'music-player-0.1.15-windows-x64-gnu.exe',
  'music-player-0.1.15-windows-x64-setup.exe',
  'music-player-0.1.15-windows-x64.exe',
];

/**
 Every identifier the table holds.
 */
const IDS = PLATFORMS.map(function idOf(platform: Platform,): string {
  return platform.id;
},);

//endregion The release's own contract

await describe({
  name: 'music-player release platforms',
  children: [
    //region The records

    describe({
      name: 'the table',
      children: [
        it({
          name: 'holds one record per platform the release publishes, each with a name of its own',
          fn: async function oneRecordPerPlatform() {
            expect(IDS.length,).toBe(10,);
            expect(new Set(IDS,).size,).toBe(IDS.length,);
          },
        },),
        it({
          name: 'puts every desktop platform in one of the two desktop families, and the Flatpak and Android in their own',
          fn: async function families() {
            expect(PLATFORMS.filter(function isDesktop(platform: Platform,): boolean {
              return platform.family === 'desktop';
            },).length,).toBe(6,);
            expect(PLATFORMS.filter(function isAlpine(platform: Platform,): boolean {
              return platform.family === 'musl';
            },).length,).toBe(2,);
            expect(PLATFORMS.filter(function isFlatpak(platform: Platform,): boolean {
              return platform.family === 'flatpak';
            },).map(function idOf(platform: Platform,): string {
              return platform.id;
            },),).toEqual(['linux-flatpak-x64',],);
            expect(PLATFORMS.filter(function isAndroid(platform: Platform,): boolean {
              return platform.family === 'android';
            },).map(function idOf(platform: Platform,): string {
              return platform.id;
            },),).toEqual(['android',],);
          },
        },),
        it({
          name: 'names every artifact folder the way its job uploads it, from the leg its job builds',
          fn: async function artifactNames() {
            expect(desktopLegs({ platforms: PLATFORMS, },)
              .map(function desktopArtifact(leg,) {
                return `asset-${leg.os}-${leg.arch}`;
              },)
              .toSorted(),).toEqual(PLATFORMS.filter(function isDesktop(platform: Platform,): boolean {
                return platform.family === 'desktop';
              },)
                .map(function artifactOf(platform: Platform,): string {
                  return platform.artifact;
                },)
                .toSorted(),);
            expect(PLATFORMS.filter(function isAlpine(platform: Platform,): boolean {
              return platform.family === 'musl';
            },)
              .map(function alpineArtifact(platform: Platform,): string {
                return platform.artifact;
              },)
              .toSorted(),).toEqual(['asset-linux-musl-arm64', 'asset-linux-musl-x64',],);
          },
        },),
        it({
          name: 'carries the macOS disk image on the platform the doc/decision record names',
          fn: async function macosPlatform() {
            expect(IDS,).toContain(MACOS_PLATFORM_ID,);
            expect(PLATFORMS.find(function isMacos(platform: Platform,): boolean {
              return platform.id === MACOS_PLATFORM_ID;
            },)?.releaseFiles,).toEqual(['macos-arm64.dmg',],);
          },
        },),
        it({
          name: 'names GitHub\'s arm64 macos-15 for the Mac while PUSH_CHECKS_ON_GITHUB_MACHINES is true, and Namespace\'s Mac otherwise',
          fn: async function macRunnersAskTheVariable() {
            const macos = platformsOf([MACOS_PLATFORM_ID,],);
            expect(desktopLegs({ platforms: macos, },).map(function runnerOf(leg,) {
              return leg.runner;
            },),).toEqual(['nscloud-macos-sequoia-arm64-6x14',],);
            expect(desktopLegs({ platforms: macos, onGitHubMachines: true, },)
              .map(function runnerOf(leg,) {
                return leg.runner;
              },),).toEqual(['macos-15',],);
            expect(JSON.stringify(desktopHosts({ platforms: macos, onGitHubMachines: true, },),),).not
              .toContain('nscloud-',);
          },
        },),
      ],
    },),

    //endregion The records

    //region The matrices

    describe({
      name: 'the job matrices',
      children: [
        it({
          name: 'gives the desktop job six legs, each with the runner, architecture and target its build reads',
          fn: async function desktopMatrix() {
            const legs = desktopLegs({ platforms: PLATFORMS, },);
            expect(legs.length,).toBe(6,);
            expect(legs.map(function targetOf(leg,) {
              return leg.target;
            },)
              .toSorted(),).toEqual([
                'aarch64-apple-darwin',
                'aarch64-pc-windows-msvc',
                'aarch64-unknown-linux-gnu',
                'x86_64-pc-windows-gnu',
                'x86_64-pc-windows-msvc',
                'x86_64-unknown-linux-gnu',
              ],);
            for (const leg of legs) {
              expect(typeof leg.os,).toBe('string',);
              expect(leg.runner.length,).toBeGreaterThan(0,);
            }
          },
        },),
        it({
          name: 'gives the Alpine build and its container test one leg per Alpine platform, on the same architecture',
          fn: async function alpineMatrices() {
            const builds = muslLegs(PLATFORMS,);
            const tests = alpineTestLegs(PLATFORMS,);
            expect(builds.length,).toBe(2,);
            expect(tests.length,).toBe(2,);
            expect(builds.map(function hostOf(leg,) {
              return leg.alpine_host;
            },),).toEqual(['x86_64-alpine-linux-musl', 'aarch64-alpine-linux-musl',],);
            expect(tests.map(function archOf(leg,) {
              return leg.arch;
            },),).toEqual(['x86_64', 'aarch64',],);
          },
        },),
        it({
          name: 'gives the Windows test job one leg per Windows platform, each naming its linker',
          fn: async function windowsMatrix() {
            const legs = windowsTestLegs(PLATFORMS,);
            expect(legs.map(function nameOf(leg,) {
              return leg.name;
            },),).toEqual(['msvc-x64', 'gnu-x64-ucrt64', 'msvc-arm64',],);
            expect(legs.map(function flavorOf(leg,) {
              return leg.flavor;
            },),).toEqual(['msvc', 'gnu', 'msvc',],);
          },
        },),
        it({
          name: 'keeps the MSYS2 keys on the GNU leg alone, because only that leg installs MSYS2',
          fn: async function msysKeys() {
            const gnu = windowsTestLegs(PLATFORMS,)
              .filter(function isGnu(leg,) {
                return leg.flavor === 'gnu';
              },);
            expect(gnu,).toHaveLength(1,);
            expect(gnu[0]?.msystem,).toBe('UCRT64',);
            expect(gnu[0]?.['msys-dir'],).toBe('ucrt64',);
          },
        },),
      ],
    },),

    //endregion The matrices

    //region The release files

    describe({
      name: 'the release files',
      children: [
        it({
          name: 'are exactly the files the runbook promises for a release of every platform',
          fn: async function everyReleaseFile() {
            expect(releaseFilesOf({ platforms: PLATFORMS, version: VERSION, },),).toEqual(RELEASE_FILES,);
          },
        },),
        it({
          name: 'leave out the desktop notices when the run builds no desktop platform, and keep them for one Alpine platform',
          fn: async function noticesOfSelection() {
            const androidOnly = releaseFilesOf({
              platforms: platformsOf(['android',],),
              version: VERSION,
            },);
            expect(androidOnly,).toEqual([
              'music-player-0.1.15-android-arm64-v8a.apk',
              'music-player-0.1.15-android-third-party-licenses.txt',
              'music-player-0.1.15-android-x86_64.apk',
            ],);
            expect(releaseFilesOf({
              platforms: platformsOf(['linux-musl-x64',],),
              version: VERSION,
            },),).toContain(`music-player-${VERSION}-${DESKTOP_NOTICES_RELEASE_FILE}`,);
          },
        },),
        it({
          name: 'give the Flatpak its single file under the application ID, with the desktop notices it embeds',
          fn: async function flatpakFiles() {
            expect(releaseFilesOf({
              platforms: platformsOf(['linux-flatpak-x64',],),
              version: VERSION,
            },),).toEqual([
              'dev.monochromatic.musicplayer.flatpak',
              'music-player-0.1.15-desktop-third-party-licenses.txt',
            ],);
          },
        },),
        it({
          name: 'leave the Flatpak out of the desktop job, which has no leg for it',
          fn: async function flatpakHasNoLeg() {
            const chosen = platformsOf(['linux-flatpak-x64',],);
            expect(desktopHosts({ platforms: chosen, },),).toEqual([],);
          },
        },),
        it({
          name: 'carry the version the detect job read, and name the checksums file of their own',
          fn: async function versioned() {
            expect(releaseFilesOf({
              platforms: platformsOf(['android',],),
              version: '9.8.7',
            },)[0],).toContain('9.8.7',);
            expect(RELEASE_FILES,).not.toContain(CHECKSUMS_RELEASE_FILE,);
            expect(CHECKSUMS_RELEASE_FILE,).toBe('SHA256SUMS',);
          },
        },),
        it({
          name: 'come in the release table order whatever order the identifiers were named in',
          fn: async function tableOrder() {
            expect(platformsOf(['android', 'linux-x64',],),)
              .toEqual(platformsOf(['linux-x64', 'android',],),);
            expect(platformsOf(['android', 'linux-x64',],)
              .map(function idOf(platform: Platform,): string {
                return platform.id;
              },),).toEqual(['linux-x64', 'android',],);
          },
        },),
      ],
    },),

    //endregion The release files
  ],
},);
