/**
 Records `rgffplay` refusing a name that matches more than one song.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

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
  // ripgrep walks folders in parallel and prints matches as it finds them, so
  // the two path lines can swap between runs.
  unorderedLines: [
    DEVIL_PATH_LINE,
    ANGEL_PATH_LINE,
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'ls Music',
    },
    {
      kind: 'waitForPrompt',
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
      kind: 'waitForPrompt',
      label: 'prompt after the refused query',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'exit',
      inShell: {
        // Plain `exit` ends PowerShell with 0 whatever the last command returned.
        pwsh: 'exit $LASTEXITCODE',
      },
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
