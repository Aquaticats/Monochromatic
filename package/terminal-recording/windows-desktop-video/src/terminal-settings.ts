/**
 Settings that make every tab of Windows Terminal readable in a video.
 */

/**
 Identifier Windows Terminal gives its built-in Windows PowerShell profile.
 */
const WINDOWS_POWERSHELL_PROFILE = '{61c54bbd-c2c6-5271-96e7-009a87ff44bf}';

/**
 Windows Terminal settings: a maximized window, large text and no start banner.
 */
const TERMINAL_SETTINGS = {
  defaultProfile: WINDOWS_POWERSHELL_PROFILE,
  launchMode: 'maximized',
  profiles: {
    defaults: { font: { size: 16, }, },
    list: [
      {
        guid: WINDOWS_POWERSHELL_PROFILE,
        name: 'Windows PowerShell',
        commandline: 'powershell.exe -NoLogo',
      },
    ],
  },
} as const;

/**
 PowerShell text that stores the settings for the person signed in to the guest.

 It runs before Windows Terminal opens for the first time.
 A tab opened later has the same text size, which zooming one tab by keys does not give.

 @internal
 */
export const WRITE_TERMINAL_SETTINGS: string = String.raw`$ErrorActionPreference = 'Stop'
$person = Split-Path -Leaf (Get-CimInstance Win32_ComputerSystem).UserName
$folder = "$env:SystemDrive\Users\$person\AppData\Local\Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState"
New-Item -ItemType Directory -Force -Path $folder | Out-Null
Set-Content -Path "$folder\settings.json" -Value '${JSON.stringify(TERMINAL_SETTINGS,)}'`;
