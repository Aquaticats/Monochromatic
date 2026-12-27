import type { Scenario, } from '../../src/index.ts';

/**
 Fixture that records a PowerShell 7 scenario, proving the staged profile
 runs, the invented home profile is sourced, sample files are placed and an
 outside change keeps its caption.
 */
const scenario: Scenario = {
  name: 'pwsh',
  title: 'Record a PowerShell scenario',
  shell: 'pwsh',
  columns: 100,
  rows: 30,
  characterIntervalMs: 5,
  enterPauseMs: 10,
  readingPauseMs: 100,
  endPauseMs: 100,
  sampleFiles: [
    {
      path: '.config/powershell/Microsoft.PowerShell_profile.ps1',
      content: [
        "Write-Output 'loaded from pwsh config'",
        "if (Test-Path -LiteralPath $env:XDG_RUNTIME_DIR -PathType Container) {",
        "  Write-Output 'runtime folder ready'",
        '}',
        '',
      ].join('\n',),
    },
    {
      path: 'inline.txt',
      content: 'inline pwsh sample file\n',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: 'loaded from pwsh config',
      label: 'text from home pwsh profile',
      timeoutMs: 5000,
    },
    {
      kind: 'waitFor',
      text: 'runtime folder ready',
      label: 'runtime folder check from the home pwsh profile',
      timeoutMs: 5000,
    },
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented pwsh prompt',
      timeoutMs: 5000,
    },
    {
      kind: 'type',
      text: 'Get-Content inline.txt',
    },
    {
      kind: 'waitFor',
      text: 'inline pwsh sample file',
    },
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'pwsh prompt after the command ended',
      timeoutMs: 5000,
    },
    {
      kind: 'writeFile',
      path: 'inline.txt',
      content: 'changed in pwsh\n',
      caption: 'edit inline.txt',
    },
    {
      kind: 'waitFor',
      text: '[outside the terminal] edit inline.txt',
    },
    {
      kind: 'type',
      text: 'Get-Content inline.txt',
    },
    {
      kind: 'waitFor',
      text: 'changed in pwsh',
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
