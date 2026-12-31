/**
 The platforms `.github/workflows/music-player-release.yml` builds, the matrix leg of each job's own matrix, and the
 release files each platform produces.

 One record per platform keeps the four things a platform decides together: the runner and target its build uses, the
 runner and architecture its test job uses, the name of the artifact folder its job uploads, and the release files it
 contributes. A platform is therefore added, renamed or dropped in one place, and the job matrices are built from these
 records rather than from a list beside them, so a platform that is not selected starts no runner.

 The workflow reads the matrices as job outputs of its `detect` job (the shape cargo-dist's `plan` job publishes) and
 the release file names from this module through `music-player-release-checksums.ts`. Selection rules live in
 `music-player-release-selection.ts`; how a run is asked for platforms is
 `doc/runbook/release-the-music-player.md`.

 Every runner label here is the label the workflow used before this module existed; the reason each leg is on that runner
 is in the workflow's own comments and in `doc/decision/music-player-releases.md`.

 @module
 */

import type {
  AlpineTestLeg,
  DesktopLeg,
  DesktopPlatform,
  MuslLeg,
  Platform,
  WindowsTestLeg,
} from './music-player-release-platform-types.ts';

export type {
  AlpineTestLeg,
  AndroidPlatform,
  DesktopLeg,
  DesktopPlatform,
  FlatpakPlatform,
  MuslLeg,
  MuslPlatform,
  Platform,
  PlatformFamily,
  WindowsTestLeg,
} from './music-player-release-platform-types.ts';

//region The platforms

/**
 Identifier of the Linux x64 glibc platform, which has a build job of its own so the desktop end-to-end checks can
 start on it without waiting for the whole desktop matrix.
 */
export const LINUX_X64_PLATFORM_ID = 'linux-x64';

/**
 Identifier of the leg of `build-desktop` that builds the macOS disk image.
 */
export const MACOS_PLATFORM_ID = 'macos-arm64';

/**
 Identifier of the Android leg, which is one job rather than a matrix.
 */
export const ANDROID_PLATFORM_ID = 'android';

/**
 Identifier of the Flatpak leg, which is one job rather than a matrix.
 */
export const FLATPAK_PLATFORM_ID = 'linux-flatpak-x64';

/**
 The application ID the desktop app's Flatpak is installed and run by, which is also the `id` of
 `package/music-player/desktop-app/flatpak/dev.monochromatic.musicplayer.yml`.
 */
export const FLATPAK_APPLICATION_ID = 'dev.monochromatic.musicplayer';

/**
 The release file of the Flatpak: its single file, named after the application ID.

 It is the one release file without the `music-player-<version>-` start: the name is the whole name, as
 `bin/build-flatpak-from-the-commit.ts` of the desktop app writes it.
 */
export const FLATPAK_RELEASE_FILE: string = `${FLATPAK_APPLICATION_ID}.flatpak`;

/**
 The ABIs the Android app is released for, one APK each: `arm64-v8a` for devices and `x86_64` for emulators. The job
 that verifies and packages the APKs reads the same list, so an ABI is added or dropped here.
 */
export const ANDROID_ABIS = [
  'arm64-v8a',
  'x86_64',
] as const;

/**
 One ABI of {@link ANDROID_ABIS}.
 */
export type AndroidAbi = typeof ANDROID_ABIS[number];

/**
 The release file of one ABI's APK, without the `music-player-<version>-` prefix.

 @param abi - ABI whose APK is named

 @returns The file name

 @example
 ```ts
 androidApkReleaseFile('x86_64',); // 'android-x86_64.apk'
 ```
 */
export function androidApkReleaseFile(abi: AndroidAbi,): string {
  return `android-${abi}.apk`;
}

/**
 The release file of the APKs' license notices, without the `music-player-<version>-` prefix.
 */
export const ANDROID_NOTICES_RELEASE_FILE = 'android-third-party-licenses.txt';

/**
 Every platform, in the order this module and the runbook list them.

 The order is the release's own order: the desktop programs, then the Alpine ones, then the Flatpak, then the Android
 app.
 */
export const PLATFORMS: readonly Platform[] = [
  {
    id: LINUX_X64_PLATFORM_ID,
    family: 'desktop',
    artifact: 'asset-linux-x64',
    releaseFiles: ['linux-x64.tar.gz',],
    leg: {
      os: 'linux',
      arch: 'x64',
      target: 'x86_64-unknown-linux-gnu',
      runner: 'ubuntu-24.04',
    },
  },
  {
    id: 'linux-arm64',
    family: 'desktop',
    artifact: 'asset-linux-arm64',
    releaseFiles: ['linux-arm64.tar.gz',],
    leg: {
      os: 'linux',
      arch: 'arm64',
      target: 'aarch64-unknown-linux-gnu',
      runner: 'ubuntu-24.04-arm',
    },
  },
  {
    // The Mac file of a release is built on a Namespace machine, the same macOS 15 Sequoia the GitHub runner had:
    // D186 of package/music-player/design/decisions.md. While PUSH_CHECKS_ON_GITHUB_MACHINES is true it takes GitHub's
    // arm64 macos-15 instead, free for this public repository, so a release starts no Namespace machine; the two runner
    // labels differ, so their caches stay apart (GitHub's GitHub-hosted runners reference, read 2026-12-31).
    id: MACOS_PLATFORM_ID,
    family: 'desktop',
    artifact: 'asset-macos-arm64',
    releaseFiles: ['macos-arm64.dmg',],
    githubRunner: 'macos-15',
    leg: {
      os: 'macos',
      arch: 'arm64',
      target: 'aarch64-apple-darwin',
      runner: 'nscloud-macos-sequoia-arm64-6x14',
    },
  },
  {
    id: 'windows-x64',
    family: 'desktop',
    artifact: 'asset-windows-x64',
    releaseFiles: [
      'windows-x64.exe',
      'windows-x64-setup.exe',
    ],
    leg: {
      os: 'windows',
      arch: 'x64',
      target: 'x86_64-pc-windows-msvc',
      runner: 'windows-2025',
    },
    windowsTest: {
      name: 'msvc-x64',
      runner: 'windows-2025',
      target: 'x86_64-pc-windows-msvc',
      flavor: 'msvc',
    },
  },
  {
    // Windows without Microsoft's toolchain: the GNU host toolchain with an MSYS2 MinGW-w64 gcc and GNU ld.
    // doc/decision/music-player-windows-linkers.md
    id: 'windows-x64-gnu',
    family: 'desktop',
    artifact: 'asset-windows-x64-gnu',
    releaseFiles: [
      'windows-x64-gnu.exe',
      'windows-x64-gnu-setup.exe',
    ],
    leg: {
      os: 'windows',
      arch: 'x64-gnu',
      target: 'x86_64-pc-windows-gnu',
      runner: 'windows-2025',
    },
    windowsTest: {
      // UCRT64 is the MSYS2 environment its documentation recommends (MINGW64 is deprecated since 2026-03-15). A
      // MINGW64 job ran beside it for four runs and passed the same tests with an msvcrt.dll-only import table; the
      // measured imports of both are in doc/decision/music-player-windows-linkers.md.
      name: 'gnu-x64-ucrt64',
      runner: 'windows-2025',
      target: 'x86_64-pc-windows-gnu',
      flavor: 'gnu',
      msystem: 'UCRT64',
      'msys-dir': 'ucrt64',
    },
  },
  {
    // Native Windows arm64 runner, free for public repositories (GA 2025-08-07):
    // doc/decision/forbidden-strings-windows-arm64-release-target.md
    id: 'windows-arm64',
    family: 'desktop',
    artifact: 'asset-windows-arm64',
    releaseFiles: [
      'windows-arm64.exe',
      'windows-arm64-setup.exe',
    ],
    leg: {
      os: 'windows',
      arch: 'arm64',
      target: 'aarch64-pc-windows-msvc',
      runner: 'windows-11-arm',
    },
    windowsTest: {
      name: 'msvc-arm64',
      runner: 'windows-11-arm',
      target: 'aarch64-pc-windows-msvc',
      flavor: 'msvc',
    },
  },
  {
    id: 'linux-musl-x64',
    family: 'musl',
    artifact: 'asset-linux-musl-x64',
    releaseFiles: ['linux-musl-x64.tar.gz',],
    leg: {
      arch: 'x64',
      alpine_host: 'x86_64-alpine-linux-musl',
      runner: 'ubuntu-24.04',
    },
    alpineTest: {
      arch: 'x86_64',
      runner: 'ubuntu-24.04',
    },
  },
  {
    id: 'linux-musl-arm64',
    family: 'musl',
    artifact: 'asset-linux-musl-arm64',
    releaseFiles: ['linux-musl-arm64.tar.gz',],
    leg: {
      arch: 'arm64',
      alpine_host: 'aarch64-alpine-linux-musl',
      runner: 'ubuntu-24.04-arm',
    },
    alpineTest: {
      arch: 'aarch64',
      runner: 'ubuntu-24.04-arm',
    },
  },
  {
    // The desktop app built inside the freedesktop SDK, x86_64 alone: a second processor would need a second file name.
    id: FLATPAK_PLATFORM_ID,
    family: 'flatpak',
    artifact: 'asset-linux-flatpak-x64',
    releaseFiles: [],
    wholeReleaseFiles: [FLATPAK_RELEASE_FILE,],
  },
  {
    id: ANDROID_PLATFORM_ID,
    family: 'android',
    artifact: 'asset-android',
    releaseFiles: [
      ...ANDROID_ABIS.map(androidApkReleaseFile,),
      ANDROID_NOTICES_RELEASE_FILE,
    ],
  },
];

/**
 The license notices of the desktop programs, which one job writes once for every desktop platform.

 They are a release file and an input of every desktop build, so they belong to a run that builds any glibc or Alpine
 platform rather than to one platform.
 */
export const DESKTOP_NOTICES_RELEASE_FILE = 'desktop-third-party-licenses.txt';

/**
 The checksums file of the release, which `checksums` writes over the assets of every platform.

 It is a release file of its own rather than a platform's, so it is beside {@link releaseFilesOf} and not inside it: the
 run that checks the assets and the run that attaches them each add it themselves.
 */
export const CHECKSUMS_RELEASE_FILE = 'SHA256SUMS';

//endregion The platforms

//region Reading a selection

/**
 Whether a platform's build embeds the desktop notices: the glibc and Alpine desktop programs and the Flatpak.

 @param platform - A platform record

 @returns true for a platform that ships the desktop program

 @example
 ```ts
 const writesNotices = embedsDesktopNotices(platform,);
 ```
 */
export function embedsDesktopNotices(platform: Platform,): boolean {
  return platform.family !== 'android';
}

/**
 The platform records of the given identifiers, in {@link PLATFORMS} order.

 @param ids - Identifiers of a selection; an identifier this module does not know is dropped, so a caller validates
   first

 @returns the platforms the identifiers name

 @example
 ```ts
 const chosen = platformsOf(['windows-x64',],);
 ```
 */
export function platformsOf(ids: readonly string[],): readonly Platform[] {
  return PLATFORMS.filter(function isChosen(platform: Platform,): boolean {
    return ids.includes(platform.id,);
  },);
}

/**
 One job per native runner label.
 The action inputs are JSON strings, omitted when the corresponding target was not selected.
 */
export type DesktopHost = {
  /**
   Native OS and CPU.
   */
  readonly runner: string;
  /**
   Native glibc, Apple or MSVC target.
   */
  readonly primary?: string;
  /**
   MinGW runs after MSVC so its PATH cannot influence the MSVC checks.
   */
  readonly gnu?: string;
  /**
   Alpine runs in containers on the matching Linux CPU.
   */
  readonly alpine?: string;
};

/**
 One desktop platform's leg, with the runner its job claims on this run.

 @param platform - the desktop platform

 @param onGitHubMachines - whether PUSH_CHECKS_ON_GITHUB_MACHINES sends it to GitHub's runner

 @returns the leg with the chosen runner
 */
function desktopLegOf(platform: DesktopPlatform, onGitHubMachines: boolean,): DesktopLeg {
  if (onGitHubMachines && (platform.githubRunner !== undefined)) {
    return {
      ...platform.leg,
      runner: platform.githubRunner,
    };
  }
  return platform.leg;
}

/**
 Group only the requested targets by native runner.

 @param options - selected records and whether PUSH_CHECKS_ON_GITHUB_MACHINES is true

 @returns One entry per runner with the target and its checks together

 @throws {@link Error} If two targets would occupy the same slot

 @example
 ```ts
 const hosts = desktopHosts({ platforms: PLATFORMS, },);
 ```
 */
export function desktopHosts(
  {
    platforms,
    onGitHubMachines = false,
  }: {
    readonly platforms: readonly Platform[];
    readonly onGitHubMachines?: boolean;
  },
): readonly DesktopHost[] {
  /**
   Partial selections sharing the same host, in platform table order.
   */
  const hosts = new Map<string, DesktopHost>();
  for (const platform of platforms) {
    // Android, the Flatpak and the Linux x64 glibc build have jobs of their own.
    if ((platform.family === 'android') || (platform.family === 'flatpak')
      || (platform.id === LINUX_X64_PLATFORM_ID))
      continue;
    /**
     The leg with the runner this run's job claims.
     */
    const leg = platform.family === 'desktop' ? desktopLegOf(platform, onGitHubMachines,) : platform.leg;
    /**
     The runner label identifies one OS and CPU in the platform table.
     */
    const { runner, } = leg;
    /**
     Preserve any other toolchain already selected on this runner.
     */
    const host: DesktopHost = hosts.get(runner,) ?? { runner, };
    /**
     The Windows checks also identify which host compiler this build requires.
     */
    const windows = platform.family === 'desktop' ? platform.windowsTest : undefined;
    /**
     The workflow runs the primary toolchain before GNU can change the Windows search path.
     */
    const slot = platform.family === 'musl' ? 'alpine' : windows?.flavor === 'gnu' ? 'gnu' : 'primary';
    if (host[slot] !== undefined)
      throw new Error(`Two Music Player targets require ${slot} on ${runner}.`,);
    /**
     Carry only the checks that belong to this target into its composite action.
     */
    const target = platform.family === 'musl'
      ? {
        ...leg,
        smoke_arch: platform.alpineTest
          .arch,
      }
      : {
        ...windows,
        ...leg,
      };
    hosts.set(
      runner,
      {
        ...host,
        [slot]: JSON.stringify(target,),
      },
    );
  }
  return [...hosts.values(),];
}

/**
 The non-Alpine targets sharing the native packaging action.

 A leg carries no identifier, so each leg is exactly the YAML entry it replaced.

 @param options - the run's selection and whether PUSH_CHECKS_ON_GITHUB_MACHINES is true

 @returns the matrix legs, in {@link PLATFORMS} order

 @example
 ```ts
 const legs = desktopLegs({ platforms: PLATFORMS, },);
 ```
 */
export function desktopLegs(
  {
    platforms,
    onGitHubMachines = false,
  }: {
    readonly platforms: readonly Platform[];
    readonly onGitHubMachines?: boolean;
  },
): readonly DesktopLeg[] {
  return platforms.flatMap(function legOf(platform: Platform,) {
    return (platform.family === 'desktop') ? [desktopLegOf(platform, onGitHubMachines,),] : [];
  },);
}

/**
 The legs of the Alpine build: one per chosen Alpine platform.

 @param platforms - The run's selection

 @returns the matrix legs, in {@link PLATFORMS} order

 @example
 ```ts
 const legs = muslLegs(PLATFORMS,);
 ```
 */
export function muslLegs(platforms: readonly Platform[],): readonly MuslLeg[] {
  return platforms.flatMap(function legOf(platform: Platform,) {
    return (platform.family === 'musl') ? [platform.leg,] : [];
  },);
}

/**
 The legs of the Alpine tests: one per chosen Alpine platform, whose container runs that archive's program.

 @param platforms - The run's selection

 @returns the matrix legs, in {@link PLATFORMS} order

 @example
 ```ts
 const legs = alpineTestLegs(PLATFORMS,);
 ```
 */
export function alpineTestLegs(platforms: readonly Platform[],): readonly AlpineTestLeg[] {
  return platforms.flatMap(function legOf(platform: Platform,) {
    return (platform.family === 'musl') ? [platform.alpineTest,] : [];
  },);
}

/**
 The legs of the Windows tests: one per chosen Windows platform.

 @param platforms - The run's selection

 @returns the matrix legs, in {@link PLATFORMS} order

 @example
 ```ts
 const legs = windowsTestLegs(PLATFORMS,);
 ```
 */
export function windowsTestLegs(platforms: readonly Platform[],): readonly WindowsTestLeg[] {
  return platforms.flatMap(function legOf(platform: Platform,) {
    return ((platform.family === 'desktop') && (platform.windowsTest !== undefined))
      ? [platform.windowsTest,]
      : [];
  },);
}

//endregion Reading a selection

//region The release files a selection produces

/**
 The release file names a selection produces, with the version filled in.

 The desktop notices are included when the selection builds any platform that ships the desktop program, because the
 detect job writes them once. A file of `wholeReleaseFiles` keeps its own name.

 @param platforms - The platforms this run builds
 
 @param version - The product version, which every file name carries

 @returns the file names the release of that selection holds, in the order `checksums` sorts them

 @example
 ```ts
 const names = releaseFilesOf({ platforms: PLATFORMS, version: '0.1.15', },);
 ```
 */
export function releaseFilesOf(
  {
    platforms,
    version,
  }: {
    readonly platforms: readonly Platform[];
    readonly version: string;
  },
): readonly string[] {
  /**
   The files of one platform, each prefixed with `music-player-<version>-`.
   */
  const perPlatform = platforms.flatMap(function filesOf(platform: Platform,) {
    return platform.releaseFiles
      .map(function withVersion(file: string,): string {
        return `music-player-${version}-${file}`;
      },);
  },);
  /**
   The files that carry no version in their name.
   */
  const whole = platforms.flatMap(function wholeNamesOf(platform: Platform,) {
    return (platform.family === 'flatpak') ? platform.wholeReleaseFiles : [];
  },);
  /**
   The notices file, which a selection of no desktop program does not produce.
   */
  const notices = platforms.some(embedsDesktopNotices,)
    ? [`music-player-${version}-${DESKTOP_NOTICES_RELEASE_FILE}`,]
    : [];
  return [
    ...perPlatform,
    ...whole,
    ...notices,
  ].toSorted();
}

//endregion The release files a selection produces
