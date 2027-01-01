/**
 The shapes of the platform records `music-player-release-platforms.ts` holds: what a platform decides, per family of
 job that builds it.

 @module
 */

/**
 The family a platform belongs to: the glibc desktop matrix, the Alpine (musl) desktop matrix, the Flatpak job or the
 Android job.
 */
export type PlatformFamily = 'android' | 'desktop' | 'flatpak' | 'musl';

/**
 What every platform record carries, whatever its family.
 */
type PlatformCommon = {
  /**
   Name a dispatch names this platform by, and the name this program prints.
   */
  readonly id: string;
  /**
   Which job's matrix carries this platform.
   */
  readonly family: PlatformFamily;
  /**
   Name of the artifact folder the platform's job uploads, which is the folder `checksums` unpacks the assets of.
   */
  readonly artifact: string;
  /**
   Release file names this platform contributes, without the `music-player-<version>-` prefix.
   */
  readonly releaseFiles: readonly string[];
};

/**
 One leg of the `build-desktop` matrix: what its build and its job name read.
 */
export type DesktopLeg = {
  /**
   Operating system word the job's steps compare (`matrix.os`): `linux`, `macos` or `windows`.
   */
  readonly os: string;
  /**
   Architecture word the job's steps use (`matrix.arch`): `x64`, `arm64` or `x64-gnu`.
   */
  readonly arch: string;
  /**
   Rust target the job builds.
   */
  readonly target: string;
  /**
   Runner label the job claims.
   */
  readonly runner: string;
};

/**
 One leg of the Alpine build, which builds inside an Alpine image.
 */
export type MuslLeg = {
  /**
   Architecture word of the archive name: `x64` or `arm64`.
   */
  readonly arch: string;
  /**
   Alpine host triple the container build targets.
   */
  readonly alpine_host: string;
  /**
   Runner label the job claims.
   */
  readonly runner: string;
};

/**
 One leg of the Alpine tests, whose container runs the musl program.
 */
export type AlpineTestLeg = {
  /**
   Architecture word the job's container is built for: `x86_64` or `aarch64`.
   */
  readonly arch: string;
  /**
   Runner label the job claims.
   */
  readonly runner: string;
};

/**
 One leg of the Windows tests, which builds, tests and smoke-runs the program on a real Windows runner.

 The keys are the matrix keys the workflow's Windows steps read, dash included, so this leg is the YAML entry it
 replaced.
 */
export type WindowsTestLeg = {
  /**
   Job name suffix: `msvc-x64`, `msvc-arm64` or `gnu-x64-ucrt64`.
   */
  readonly name: string;
  /**
   Runner label the job claims.
   */
  readonly runner: string;
  /**
   Rust target the job builds.
   */
  readonly target: string;
  /**
   Which linker and toolchain the job proves: `msvc` for Visual Studio's `link.exe`, `gnu` for MinGW-w64 GNU ld.
   */
  readonly flavor: string;
  /**
   MSYS2 environment of the GNU job; the MSVC legs have none.
   */
  readonly msystem?: string;
  /**
   Folder of the MSYS2 environment inside the runner; the MSVC legs have none.
   */
  readonly 'msys-dir'?: string;
};

/**
 A platform of the glibc desktop matrix.
 */
export type DesktopPlatform = PlatformCommon & {
  readonly family: 'desktop';
  /**
   The platform's own leg of `build-desktop`.
   */
  readonly leg: DesktopLeg;
  /**
   Runner label the build job takes while the repository variable `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`, for a
   platform whose usual runner is a Namespace machine; absent when its runner is GitHub's either way.
   */
  readonly githubRunner?: string;
  /**
   The platform's leg of the Windows checks, for the three Windows platforms; a Linux or macOS platform has none.
   */
  readonly windowsTest?: WindowsTestLeg;
};

/**
 A platform of the Alpine (musl) desktop matrix.
 */
export type MuslPlatform = PlatformCommon & {
  readonly family: 'musl';
  /**
   The platform's own leg of the Alpine build.
   */
  readonly leg: MuslLeg;
  /**
   The platform's leg of the Alpine checks.
   */
  readonly alpineTest: AlpineTestLeg;
};

/**
 The Android platform, which one job rather than a matrix builds.
 */
export type AndroidPlatform = PlatformCommon & {
  readonly family: 'android';
};

/**
 The Flatpak platform, which one job rather than a matrix builds.
 */
export type FlatpakPlatform = PlatformCommon & {
  readonly family: 'flatpak';
  /**
   Release file names that are whole as they stand: the Flatpak's single file carries no version in its name.
   */
  readonly wholeReleaseFiles: readonly string[];
};

/**
 Any platform this workflow builds.
 */
export type Platform = DesktopPlatform | MuslPlatform | FlatpakPlatform | AndroidPlatform;
