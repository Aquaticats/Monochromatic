/**
 Settings that make every tab of Windows Terminal readable in a video.
 */

/**
 Identifier of the profile a video uses.

 It is the recorder's own and names no profile Windows Terminal brings,
 because the built-in one starts the Windows PowerShell 5.1 of Windows.
 */
const POWERSHELL_PROFILE = '{b7a0c1de-6f1b-4c39-9a52-3d1f0e7c7a07}';

/**
 File the shell in the terminal creates when it has started.
 */
const READY_FILE = String.raw`$env:PUBLIC\terminal-is-ready`;

/**
 File the shell in the terminal creates once a key has reached it.
 */
const KEY_ARRIVED_FILE = String.raw`$env:PUBLIC\terminal-got-a-key`;

/**
 What the shell does before its first prompt: it says that it is there, then waits for one key.

 Only the first tab waits, because a tab opened later finds the file of the first.
 */
const BEFORE_THE_FIRST_PROMPT =
  `if (-not (Test-Path -Path ${READY_FILE})) { ${
    [
      `New-Item -ItemType File -Path ${READY_FILE} | Out-Null`,
      '[Console]::ReadKey($true) | Out-Null',
      `New-Item -ItemType File -Path ${KEY_ARRIVED_FILE} | Out-Null`,
    ].join('; ',)
  } }`;

/**
 Windows Terminal settings: a maximized window, large text and no start banner.
 */
const TERMINAL_SETTINGS = {
  defaultProfile: POWERSHELL_PROFILE,
  launchMode: 'maximized',
  profiles: {
    defaults: { font: { size: 16, }, },
    list: [
      {
        guid: POWERSHELL_PROFILE,
        name: 'PowerShell',
        commandline: `pwsh.exe -NoLogo -NoExit -Command ${BEFORE_THE_FIRST_PROMPT}`,
      },
    ],
  },
} as const;

/**
 PowerShell text that stores the settings for the person signed in to the guest.

 It runs before Windows Terminal opens for the first time.
 A tab opened later has the same text size, which zooming one tab by keys does not give.
 A guest without PowerShell 7 is refused here:
 its terminal would open no shell, and the recording would wait for a prompt that never comes.

 @internal
 */
export const WRITE_TERMINAL_SETTINGS: string = String.raw`$ErrorActionPreference = 'Stop'
if (-not (Get-Command -Name pwsh.exe -ErrorAction SilentlyContinue)) {
  throw 'This guest has no PowerShell 7. The dev tools of the windows-desktop image bring it: run "mvm --backend libvirt update", then record again.'
}
$person = Split-Path -Leaf (Get-CimInstance Win32_ComputerSystem).UserName
$folder = "$env:SystemDrive\Users\$person\AppData\Local\Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState"
New-Item -ItemType Directory -Force -Path $folder | Out-Null
Set-Content -Path "$folder\settings.json" -Value '${JSON.stringify(TERMINAL_SETTINGS,)}'`;

/**
 PowerShell text that exits zero once the shell in the terminal has started.

 The terminal window alone says nothing:
 on a slow start it stood without a prompt for over five seconds.

 @internal
 */
export const TERMINAL_IS_READY: string = `if (Test-Path -Path "${READY_FILE}") { exit 0 } else { exit 1 }`;

/**
 PowerShell text that exits zero once a key has reached the shell in the terminal.

 @internal
 */
export const A_KEY_ARRIVED: string = `if (Test-Path -Path "${KEY_ARRIVED_FILE}") { exit 0 } else { exit 1 }`;

/**
 PowerShell text that exits zero once Windows Terminal runs.

 @internal
 */
export const TERMINAL_IS_OPEN = 'if (Get-Process -Name WindowsTerminal -ErrorAction SilentlyContinue) { exit 0 } else { exit 1 }';
