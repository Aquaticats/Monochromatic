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
  'search_core-*',
  'libsearch_core-*',
  'search-core-*',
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
 */
const OWN_ARTIFACT_NAME_TESTS: readonly string[] = [
  '(',
  ...OWN_ARTIFACT_PATTERNS.flatMap(function nameTest(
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
    ['fixture',],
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
      ...OWN_ARTIFACT_NAME_TESTS,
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
      ...OWN_ARTIFACT_NAME_TESTS,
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
