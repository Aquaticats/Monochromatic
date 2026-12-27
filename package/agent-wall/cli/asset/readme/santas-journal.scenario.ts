/** A disposable command supplies fictional rows to the real journal reader. */
import type { Scenario } from '@monochromatic-dev/terminal-recording-recorder/ts';

const prompt = 'recorder@recording:~$ ';

const scenario: Scenario = {
  name: 'santas-journal',
  title: 'Filter a fictional journal and look up the original locally',
  columns: 96,
  rows: 17,
  sampleFiles: [
    {
      path: '.bashrc',
      content: [
        "unset PROMPT_COMMAND",
        "chmod +x \"$HOME/bin/journalctl\"",
        "export PATH=\"$HOME/bin:$PATH\"",
        // Start the fictional service feed before the recording. Wait for the actual import,
        // bounded by the recorder's first prompt deadline.
        "aw journal add --unit=sleigh.service --priority=err >/dev/null",
        "until aw read 1 >/dev/null 2>&1; do sleep 0.1; done",
        "",
      ].join('\n'),
    },
    {
      path: 'bin/journalctl',
      content: [
        "#!/usr/bin/env node",
        "const row = {",
        "  _SYSTEMD_UNIT: 'sleigh.service',",
        "  __REALTIME_TIMESTAMP: String(Date.now() * 1000),",
        "  PRIORITY: '3',",
        "  __CURSOR: 'sleigh-stop',",
        "};",
        "if (process.argv.includes('--reverse'))",
        "  console.log(JSON.stringify({ ...row, PRIORITY: '6', __CURSOR: 'sleigh-start' }));",
        "if (process.argv.includes('--all'))",
        "  row.MESSAGE = 'Santa received the sudo report. @everyone stays literal.';",
        "console.log(JSON.stringify(row));",
        "if (process.argv.includes('--follow'))",
        "  setTimeout(() => process.exit(), 120000);",
        "",
      ].join('\n'),
    },
  ],
  steps: [
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'aw journal preview --unit=sleigh.service --priority=err' },
    { kind: 'waitFor', text: 'Preview only. No posts saved.', readingPauseMs: 0 },
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'aw journal status' },
    { kind: 'waitFor', text: '--priority=err quiet', readingPauseMs: 0 },
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'aw read' },
    { kind: 'waitFor', text: 'aw journal show 1', readingPauseMs: 0 },
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'aw journal show 1' },
    { kind: 'waitFor', text: 'Santa received the sudo report. @everyone stays literal.', readingPauseMs: 0 },
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'aw status 1' },
    { kind: 'waitFor', text: 'No notices were queued.', readingPauseMs: 0 },
    { kind: 'waitFor', text: prompt },
    { kind: 'type', text: 'exit' },
    { kind: 'waitForExit', code: 0 },
  ],
};

export default scenario;
