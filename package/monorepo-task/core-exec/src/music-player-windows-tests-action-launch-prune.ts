/**
 The launch-stays-up and cache-pruning steps of `.github/actions/music-player-windows-tests/action.yml`.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  open,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { ownArtifactPatternsOf, } from './music-player-app-packages-tests-artifacts.ts';
import { readAppCargoMetadata, } from './music-player-app-packages-tests-metadata.ts';
import { copyOfTheTestSongs, } from './music-player-windows-tests-action-copied-songs.ts';

/**
 The desktop crate folder the window steps ran in.
 */
const APP_FOLDER = join(
  process.cwd(),
  'package/music-player/desktop-app',
);

/**
 The names Cargo gives what it builds from the crates of this repository that the player uses.
 */
const OWN_ARTIFACT_PATTERNS: readonly string[] = [
  'music_player-*',
  'libmusic_player-*',
  'music-player-*',
  'music-player.*',
  'monochromatic_trash_and_put_back-*',
  'libmonochromatic_trash_and_put_back-*',
  'monochromatic-trash-and-put-back-*',
  'monochromatic-show-in-file-manager-*',
  'paired_text-*',
  'paired-text-*',
  'libpaired_text-*',
  'monochromatic_audio_decode-*',
  'monochromatic_audio_decode_aac-*',
  'monochromatic_audio_decode_mp3-*',
  'libmonochromatic_audio_decode-*',
  'libmonochromatic_audio_decode_aac-*',
  'libmonochromatic_audio_decode_mp3-*',
  'monochromatic-audio-decode-*',
  'monochromatic-audio-decode-aac-*',
  'monochromatic-audio-decode-mp3-*',
  'search_core-*',
  'libsearch_core-*',
  'search-core-*',
  'row_templates-*',
  'librow_templates-*',
  'row-templates-*',
  'folder_rail-*',
  'libfolder_rail-*',
  'folder-rail-*',
  'theme_roles-*',
  'libtheme_roles-*',
  'theme-roles-*',
  'truepeak_core-*',
  'libtruepeak_core-*',
  'truepeak-core-*',
  'monochromatic_file_read_ahead-*',
  'libmonochromatic_file_read_ahead-*',
  'monochromatic-file-read-ahead-*',
  'monochromatic_sound_engine-*',
  'libmonochromatic_sound_engine-*',
  'monochromatic-sound-engine-*',
  'monochromatic_debounced_folder_watch-*',
  'libmonochromatic_debounced_folder_watch-*',
  'monochromatic-debounced-folder-watch-*',
  'monochromatic_drive_answer-*',
  'libmonochromatic_drive_answer-*',
  'monochromatic-drive-answer-*',
  'monochromatic_desktop_notification-*',
  'libmonochromatic_desktop_notification-*',
  'monochromatic-desktop-notification-*',
];

/**
 The words with which `find` takes an entry that has any of these names.

 @param patterns - The `-name` patterns to match

 @returns The find expression's words

 @example
 ```ts
 const words = nameTestsOf(['music_player-*',]);
 ```
 */
function nameTestsOf(patterns: readonly string[],): readonly string[] {
  return [
    '(',
    ...patterns.flatMap(function nameTest(
      pattern: string,
      at: number,
    ): readonly string[] {
      return at === 0
        ? [
          '-name',
          pattern,
        ]
        : [
          '-o',
          '-name',
          pattern,
        ];
    },),
    ')',
  ];
}

/**
 The artifact patterns of this repository's packages, read from the app's Cargo metadata, for the tests-only cache trim.

 @returns The `find -name` patterns

 @throws {@link StepExitError} With Cargo's status when `cargo metadata` fails

 @example
 ```ts
 const patterns = await ownArtifactPatternsForApp();
 ```
 */
async function ownArtifactPatternsForApp(): Promise<readonly string[]> {
  /**
   The target triple the tests ran for.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The app's Cargo metadata for this target.
   */
  const metadata = await readAppCargoMetadata({
    cwd: process.cwd(),
    target,
  },);
  return ownArtifactPatternsOf({
    metadata,
    repoRoot: process.cwd(),
  },);
}

/**
 The byte an ANSI escape sequence starts with, which `grep --fixed-strings $'\x1b'` looks for.
 */
const ESCAPE_BYTE = 0x1B;

/**
 Launches the program on the fixture folder, checks it stays up, then prints and checks its log, the "Launch the program
 and check it stays up" step.

 @throws {@link StepExitError} With status 1 when the program exited early or the log held an escape byte

 @example
 ```ts
 await launchAndCheckStaysUp();
 ```
 */
export async function launchAndCheckStaysUp(): Promise<void> {
  /**
   The target triple whose debug executable is launched.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner temporary folder that receives the launch log.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The debug executable path relative to the desktop crate folder.
   */
  const exe = `target/${target}/debug/music-player.exe`;
  /**
   The file both standard output and standard error of the background program go to.
   */
  const logPath = `${runnerTemp}/launch.log`;
  /**
   The copy of the test songs the player opens.
   */
  const music = await copyOfTheTestSongs({
    appFolder: APP_FOLDER,
    runnerTemp,
    name: 'music-player-launch-fixture-copy',
  },);
  /**
   The open launch log both streams merge into.
   */
  await using logHandle = await open(
    logPath,
    'w',
  );
  /**
   The background program, which is expected to stay up.
   */
  const child = spawn(
    exe,
    [music,],
    {
      cwd: APP_FOLDER,
      stdio: [
        'ignore',
        logHandle.fd,
        logHandle.fd,
      ],
    },
  );
  /**
   The background program's process id.
   */
  const pid = child.pid ?? (-1);
  await runProgramOrEnd({
    file: 'sleep',
    args: ['15',],
    cwd: APP_FOLDER,
  },);
  if ((child.exitCode !== null) || (child.signalCode !== null)) {
    say('::error::the program exited within 15 seconds',);
    /**
     The launch log's raw bytes.
     */
    const logBytes = await readFile(logPath,);
    process.stdout
      .write(logBytes,);
    throw new StepExitError(1,);
  }
  say('still running after 15 seconds',);
  try {
    process.kill(
      pid,
      'SIGTERM',
    );
  }
  catch (error) {
    // `kill "$pid" || true`: a program already gone is not a failure of this step.
    if (!(Error.isError(error,)))
      throw error;
  }
  child.unref();
  await runProgramOrEnd({
    file: 'head',
    args: [
      '-n',
      '40',
      logPath,
    ],
    cwd: APP_FOLDER,
  },);
  /**
   The log's raw bytes, checked for an ESC byte as `grep --fixed-strings $'\x1b'` does.
   */
  const logBytes = await readFile(logPath,);
  if (logBytes.includes(ESCAPE_BYTE,)) {
    say('::error::the log written to a file holds ANSI escape sequences',);
    throw new StepExitError(1,);
  }
  say('the log file holds no escape sequence',);
}

/**
 Removes this package's own artifacts from the cache directory and reports sizes, the "Prune this package's own
 artifacts from the cache directory" step.

 @throws {@link StepExitError} With the failing find's status

 @example
 ```ts
 await pruneWindowsTarget();
 ```
 */
export async function pruneWindowsTarget(): Promise<void> {
  /**
   The home folder the cargo caches sit under.
   */
  const home = requiredEnvironment('HOME',);
  /**
   Whether the trim belongs to a tests-only run, whose own package artifacts come from Cargo metadata.
   */
  const testsOnly = process.env
    .TESTS_ONLY
    === 'true';
  /**
   The artifact names to remove: every package of the app's metadata for a tests-only run, and the release run's own
   list as before.
   */
  const patterns = testsOnly ? await ownArtifactPatternsForApp() : OWN_ARTIFACT_PATTERNS;
  /**
   The words with which `find` matches those names.
   */
  const nameTests = nameTestsOf(patterns,);
  await runProgramOrEnd({
    file: 'find',
    args: [
      'target',
      '-type',
      'd',
      '-name',
      'incremental',
      '-prune',
      '-exec',
      'rm',
      '-rf',
      '{}',
      '+',
    ],
    cwd: APP_FOLDER,
  },);
  // One search after the other, each for every name at once: a search that walks the tree while another one deletes from
  // it meets folders that are gone, says so and ends with an error.
  await runProgramOrEnd({
    file: 'find',
    args: [
      'target',
      '-type',
      'f',
      '-path',
      '*/deps/*',
      ...nameTests,
      '-delete',
    ],
    cwd: APP_FOLDER,
  },);
  await runProgramOrEnd({
    file: 'find',
    args: [
      'target',
      '-type',
      'd',
      '(',
      '-path',
      '*/.fingerprint/*',
      '-o',
      '-path',
      '*/build/*',
      ')',
      ...nameTests,
      '-prune',
      '-exec',
      'rm',
      '-rf',
      '{}',
      '+',
    ],
    cwd: APP_FOLDER,
  },);
  await runProgram({
    file: 'du',
    args: [
      '-sh',
      'target',
      `${home}/.cargo/registry/index`,
      `${home}/.cargo/registry/cache`,
      `${home}/.cargo/git/db`,
    ],
    discardStderr: true,
    cwd: APP_FOLDER,
  },);
}
