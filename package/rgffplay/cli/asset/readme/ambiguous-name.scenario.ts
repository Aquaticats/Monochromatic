/**
 Records `rgffplay` refusing a name that matches more than one song.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Preparation run by the invented home's `.bashrc` before the first prompt.
 */
const HOME_BASHRC = [
  'export XDG_MUSIC_DIR="$HOME/Music"',
  '',
].join('\n',);

/**
 Invented audio file content, enough to be a tiny non-empty file.
 */
const SONG = 'invented audio placeholder\n';

/**
 Logger fallback notice the process may write before it exits on the uncaught
 error, depending on whether its file sink probe finishes first (issue 7174).
 */
const LOGGER_FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Path line of the song ripgrep may list first in the refusal.
 */
const DEVIL_PATH_LINE = '/home/recorder/Music/Sweet Devil.mp3';

/**
 Path line of the song ripgrep may list second in the refusal.
 */
const ANGEL_PATH_LINE = '/home/recorder/Music/Sweet Angel.mp3';

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'ambiguous-name',
  title: 'rgffplay refuses a name that matches two songs',
  columns: 100,
  rows: 22,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'Music/Sweet Devil.mp3',
      content: SONG,
    },
    {
      path: 'Music/Sweet Angel.mp3',
      content: SONG,
    },
    {
      path: 'Music/Other Tune.mp3',
      content: SONG,
    },
  ],
  knownDefectLines: [
    {
      issue: 7_174,
      text: LOGGER_FALLBACK,
      maxOccurrences: 1,
    },
  ],
  // ripgrep walks folders in parallel and prints matches as it finds them, so
  // the two path lines can swap between runs.
  unorderedLines: [
    DEVIL_PATH_LINE,
    ANGEL_PATH_LINE,
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'ls Music',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the music folder',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'rgffplay sweet',
    },
    {
      kind: 'waitFor',
      text: 'Error: Ambiguous match: 2 files found for glob "*[Ss]weet*" in "/home/recorder/Music":',
      label: 'ambiguous match error listing the two files',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the refused query',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
