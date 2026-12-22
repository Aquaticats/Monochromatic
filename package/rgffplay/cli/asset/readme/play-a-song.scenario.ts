/**
 Records `rgffplay` finding one song by name and passing it to ffplay.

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
  'chmod u+x "$HOME/bin/ffplay"',
  'export PATH="$HOME/bin:$PATH"',
  '',
].join('\n',);

/**
 Invented audio file content, enough to be a tiny non-empty file.
 */
const SONG = 'invented audio placeholder\n';

/**
 Logger fallback notice the process writes while its file sink verifies
 concurrently with the find and playback output (issue 7174).
 */
const LOGGER_FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Matched-file log line as it reads after the clock mask.
 */
const MATCHED_LINE =
  '[info] [<clock>] [rgffplay] [findFiles] matched: /home/recorder/Music/Sweet Devil.mp3';

/**
 Playback log line as it reads after the clock mask.
 */
const PLAYBACK_LINE =
  '[info] [<clock>] [rgffplay] [playback] playing 1 file(s) with ffplay -loop 0 -nodisp';

/**
 Output line of the labelled ffplay stand-in receiving the matched song.
 */
const STAND_IN_LINE =
  'ffplay stand-in: -loop 0 -nodisp /home/recorder/Music/Sweet Devil.mp3';

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'play-a-song',
  title: 'rgffplay finds a song by name and plays it with ffplay',
  columns: 100,
  rows: 16,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'bin/ffplay',
      from: 'files/ffplay-stand-in.ts',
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
  // The logger file sink probes asynchronously while the tool writes its last
  // two log lines and the ffplay stand-in writes its own line, so these lines
  // can appear in any order between the search log line and the next prompt.
  unorderedLines: [
    MATCHED_LINE,
    PLAYBACK_LINE,
    LOGGER_FALLBACK,
    STAND_IN_LINE,
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'ls Music && cat bin/ffplay',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the music folder and the stand-in',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'rgffplay sweet devil',
    },
    {
      kind: 'waitFor',
      text: STAND_IN_LINE,
      label: 'ffplay stand-in receiving the matched song',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after playback',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
