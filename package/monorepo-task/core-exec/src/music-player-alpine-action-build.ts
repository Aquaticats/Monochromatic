/**
 The build, staging and cache-trimming steps of `.github/actions/music-player-alpine/action.yml`.

 @module
 */

import {
  requiredEnvironment,
  runProgramOrEnd,
} from './github-actions-step-support.ts';
import {
  boundsOf,
  DESKTOP_APP_IN_CONTAINER,
  NESTED_COMPOSITOR_IN_CONTAINER,
  packageFolderVolume,
  podmanOrEnd,
} from './music-player-alpine-action-podman.ts';

/**
 Runs the desktop crate's tests in the Alpine build image, the "Unit tests (cargo nextest)" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await runAlpineUnitTests();
 ```
 */
export async function runAlpineUnitTests(): Promise<void> {
  /**
   The build bounds and extra option words.
   */
  const bounds = boundsOf();
  /**
   The checked-out workspace root.
   */
  const workspace = requiredEnvironment('GITHUB_WORKSPACE',);
  /**
   The directory the workflow restores the caches into.
   */
  const cache = requiredEnvironment('CI_CACHE',);
  await podmanOrEnd([
    'run',
    '--rm',
    `--memory=${bounds.memory}`,
    `--cpus=${bounds.cpus}`,
    ...bounds.extra,
    '--security-opt',
    'label=disable',
    '--tmpfs',
    '/run/user/0:mode=0700',
    '--env',
    'XDG_RUNTIME_DIR=/run/user/0',
    ...packageFolderVolume(workspace,),
    '--volume',
    `${cache}/scratch:${DESKTOP_APP_IN_CONTAINER}/target`,
    '--volume',
    `${cache}/cargo:/cargo`,
    '--volume',
    `${cache}/target-app:/target`,
    '--env',
    'CARGO_HOME=/cargo',
    '--env',
    'CARGO_TARGET_DIR=/target',
    '--env',
    'CARGO_INCREMENTAL=0',
    '--env',
    'CARGO_PROFILE_DEV_DEBUG=0',
    '--env',
    'SLINT_EMIT_DEBUG_INFO=1',
    '--env',
    'SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types',
    '--workdir',
    DESKTOP_APP_IN_CONTAINER,
    'music-player-alpine-build',
    'cargo',
    'nextest',
    'run',
    '--locked',
    '--features',
    'alsa-fallback',
    '--no-fail-fast',
  ],);
}

/**
 Builds the debug desktop binary in the Alpine build image, the "Build the app" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await buildAlpineApp();
 ```
 */
export async function buildAlpineApp(): Promise<void> {
  /**
   The build bounds and extra option words.
   */
  const bounds = boundsOf();
  /**
   The checked-out workspace root.
   */
  const workspace = requiredEnvironment('GITHUB_WORKSPACE',);
  /**
   The directory the workflow restores the caches into.
   */
  const cache = requiredEnvironment('CI_CACHE',);
  await podmanOrEnd([
    'run',
    '--rm',
    `--memory=${bounds.memory}`,
    `--cpus=${bounds.cpus}`,
    ...bounds.extra,
    '--security-opt',
    'label=disable',
    ...packageFolderVolume(workspace,),
    '--volume',
    `${cache}/cargo:/cargo`,
    '--volume',
    `${cache}/target-app:/target`,
    '--env',
    'CARGO_HOME=/cargo',
    '--env',
    'CARGO_TARGET_DIR=/target',
    '--env',
    'CARGO_INCREMENTAL=0',
    '--env',
    'CARGO_PROFILE_DEV_DEBUG=0',
    '--env',
    'SLINT_EMIT_DEBUG_INFO=1',
    '--env',
    'SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types',
    '--workdir',
    DESKTOP_APP_IN_CONTAINER,
    'music-player-alpine-build',
    'cargo',
    'build',
    '--locked',
    '--features',
    'alsa-fallback',
  ],);
}

/**
 Builds the nested compositor from this repository in the Alpine build image, the "Build the nested compositor from this
 repository" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await buildAlpineNestedCompositor();
 ```
 */
export async function buildAlpineNestedCompositor(): Promise<void> {
  /**
   The build bounds and extra option words.
   */
  const bounds = boundsOf();
  /**
   The checked-out workspace root.
   */
  const workspace = requiredEnvironment('GITHUB_WORKSPACE',);
  /**
   The directory the workflow restores the caches into.
   */
  const cache = requiredEnvironment('CI_CACHE',);
  await podmanOrEnd([
    'run',
    '--rm',
    `--memory=${bounds.memory}`,
    `--cpus=${bounds.cpus}`,
    ...bounds.extra,
    '--security-opt',
    'label=disable',
    ...packageFolderVolume(workspace,),
    '--volume',
    `${cache}/cargo:/cargo`,
    '--volume',
    `${cache}/target-nws:/target`,
    '--env',
    'CARGO_HOME=/cargo',
    '--env',
    'CARGO_TARGET_DIR=/target',
    '--env',
    'CARGO_INCREMENTAL=0',
    '--env',
    'CARGO_PROFILE_RELEASE_LTO=false',
    '--env',
    'CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16',
    '--workdir',
    NESTED_COMPOSITOR_IN_CONTAINER,
    'music-player-alpine-build',
    'cargo',
    'build',
    '--release',
    '--locked',
  ],);
}

/**
 Copies the debug app and the compositor outside the cache directories for the smoke test, the "Stage the binaries for
 the smoke test" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await stageAlpineSmokeBinaries();
 ```
 */
export async function stageAlpineSmokeBinaries(): Promise<void> {
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The directory the workflow restores the caches into.
   */
  const cache = requiredEnvironment('CI_CACHE',);
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '--parents',
      `${runnerTemp}/bin`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'cp',
    args: [
      `${cache}/target-app/debug/music-player`,
      `${runnerTemp}/bin/music-player`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'cp',
    args: [
      `${cache}/target-nws/release/monochromatic-nested-wayland-session`,
      `${runnerTemp}/bin/nws`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '-l',
      `${runnerTemp}/bin`,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Removes this repository's own build artifacts and unpacked registry sources from the cache directories, the "Trim the
 caches to the dependencies" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await trimAlpineCaches();
 ```
 */
export async function trimAlpineCaches(): Promise<void> {
  /**
   The directory the workflow restores the caches into.
   */
  const cache = requiredEnvironment('CI_CACHE',);
  await runProgramOrEnd({
    file: 'rm',
    args: [
      '--recursive',
      '--force',
      `${cache}/cargo/registry/src`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'find',
    args: [
      `${cache}/target-app/debug`,
      `${cache}/target-nws/release`,
      '-maxdepth',
      '2',
      '-type',
      'f',
      '(',
      '-name',
      'music_player-*',
      '-o',
      '-name',
      'libmusic_player-*',
      '-o',
      '-name',
      'paired_text-*',
      '-o',
      '-name',
      'libpaired_text-*',
      '-o',
      '-name',
      'monochromatic_audio_decode-*',
      '-o',
      '-name',
      'libmonochromatic_audio_decode-*',
      '-o',
      '-name',
      'search_core-*',
      '-o',
      '-name',
      'libsearch_core-*',
      '-o',
      '-name',
      'row_templates-*',
      '-o',
      '-name',
      'librow_templates-*',
      '-o',
      '-name',
      'row-templates-*',
      '-o',
      '-name',
      'folder_rail-*',
      '-o',
      '-name',
      'libfolder_rail-*',
      '-o',
      '-name',
      'folder-rail-*',
      'play-queue-*',
      '-o',
      '-name',
      'theme_roles-*',
      '-o',
      '-name',
      'libtheme_roles-*',
      '-o',
      '-name',
      'truepeak_core-*',
      '-o',
      '-name',
      'libtruepeak_core-*',
      '-o',
      '-name',
      'monochromatic_file_read_ahead-*',
      '-o',
      '-name',
      'libmonochromatic_file_read_ahead-*',
      '-o',
      '-name',
      'monochromatic_sound_engine-*',
      '-o',
      '-name',
      'libmonochromatic_sound_engine-*',
      '-o',
      '-name',
      'monochromatic_debounced_folder_watch-*',
      '-o',
      '-name',
      'libmonochromatic_debounced_folder_watch-*',
      '-o',
      '-name',
      'monochromatic_drive_answer-*',
      '-o',
      '-name',
      'libmonochromatic_drive_answer-*',
      '-o',
      '-name',
      'monochromatic_desktop_notification-*',
      '-o',
      '-name',
      'libmonochromatic_desktop_notification-*',
      '-o',
      '-name',
      'nested_wayland_session-*',
      '-o',
      '-name',
      'libnested_wayland_session-*',
      '-o',
      '-name',
      'monochromatic_nested_wayland_session-*',
      ')',
      '-delete',
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'rm',
    args: [
      '--force',
      `${cache}/target-app/debug/music-player`,
      `${cache}/target-nws/release/monochromatic-nested-wayland-session`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'du',
    args: [
      '--summarize',
      '--human-readable',
      `${cache}/cargo`,
      `${cache}/target-app`,
      `${cache}/target-nws`,
    ],
    cwd: process.cwd(),
  },);
}
