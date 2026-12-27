/** No agent is needed to leave a quiet post. */
import type { Scenario } from '@monochromatic-dev/terminal-recording-recorder/ts';

const prompt = 'recorder@recording:~$ ';

const scenario: Scenario = {
  name: 'send-and-read',
  title: 'Quiet posts and a newest-first inbox',
  columns: 74,
  rows: 13,
  sampleFiles: [{ path: '.bashrc', content: 'unset PROMPT_COMMAND\n' }],
  steps: [
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'aw send "Build passed"' },
    { kind: 'waitFor', text: 'Saved #1 · 0 notices queued', readingPauseMs: 0 },
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'aw send "The sleigh is ready"' },
    { kind: 'waitFor', text: 'Saved #2 · 0 notices queued', readingPauseMs: 0 },
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'aw read' },
    { kind: 'waitFor', text: 'Build passed', readingPauseMs: 0 },
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'exit' },
    { kind: 'waitForExit', code: 0 },
  ],
};

export default scenario;
