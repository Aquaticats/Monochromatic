/** Temporary processes supply live session identities without invoking a model. */
import type { Scenario } from '@monochromatic-dev/terminal-recording-recorder/ts';

const scenario: Scenario = {
  name: 'stacked-mentions',
  title: 'Stack a broadcast, a family and a direct mention',
  columns: 80,
  rows: 13,
  sampleFiles: [
    {
      path: '.bashrc',
      content: [
        "unset PROMPT_COMMAND",
        "bash -c 'sleep 120 & aw register claude fern --pid \"$!\" --wake file >/dev/null",
        "sleep 120 & aw register claude ash --pid \"$!\" --wake file >/dev/null",
        "sleep 120 & aw register pi moss --pid \"$!\" --wake file >/dev/null'",
        "",
      ].join('\n'),
    },
  ],
  steps: [
    { kind: 'waitForPrompt' },
    {
      kind: 'type',
      text: 'aw send @everyone @claude @fern -- "Check the sleigh"',
      inShell: {
        pwsh: 'aw send "@everyone" "@claude" "@fern" -- "Check the sleigh"',
      },
    },
    { kind: 'waitFor', text: 'Saved #1 · 3 notices queued', readingPauseMs: 0 },
    { kind: 'waitForPrompt' },
    { kind: 'type', text: 'aw status 1' },
    { kind: 'waitFor', text: 'pi/moss · queued · notice only', readingPauseMs: 0 },
    { kind: 'waitForPrompt' },
    { kind: 'type', text: 'exit' },
    { kind: 'waitForExit', code: 0 },
  ],
};

export default scenario;
