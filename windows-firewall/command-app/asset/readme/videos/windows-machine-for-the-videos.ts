/**
 The throwaway Windows machine in which the videos of wfwc are recorded.
 */
import type { Scenario, } from '@monochromatic-dev/terminal-recording-windows-desktop-video/ts';

import { ADD_PRETEND_NETWORK_CARD, } from './pretend-network-card.ts';

/**
 Folder of the guest a person would download the three programs to.
 */
const DOWNLOADS = String.raw`C:\Users\Administrator\Downloads`;

/**
 The three programs, built as the README of `command-app` says.
 */
export const WFWC_PROGRAMS: NonNullable<Scenario['pushFiles']> = [
  {
    hostPath: '../../../target/x86_64-pc-windows-gnu/release/wfwc.exe',
    guestPath: String.raw`${DOWNLOADS}\wfwc.exe`,
  },
  {
    hostPath: '../../../../service-app/target/x86_64-pc-windows-gnu/release/wfwc-svc.exe',
    guestPath: String.raw`${DOWNLOADS}\wfwc-svc.exe`,
  },
  {
    hostPath: '../../../../pop-up-app/target/x86_64-pc-windows-gnu/release/wfwc-popup.exe',
    guestPath: String.raw`${DOWNLOADS}\wfwc-popup.exe`,
  },
];

/**
 Turns the firewall on.
 */
export const TURN_FIREWALL_ON: string = 'Set-NetFirewallProfile -All -Enabled True';

/**
 Commands after which wfwc runs and `photo-backup` is a program Windows will stop.

 `photo-backup.exe` is a renamed copy of the curl that comes with Windows.
 It reads its address from the file beside it,
 and that address belongs to a range nobody uses.
 */
export const WFWC_RUNS_AND_PHOTO_BACKUP_WANTS_OUT: readonly string[] = [
  `${TURN_FIREWALL_ON} -DefaultOutboundAction Block`,
  ADD_PRETEND_NETWORK_CARD,
  String.raw`$folder = 'C:\Program Files\Photo Backup'
New-Item -ItemType Directory -Path $folder | Out-Null
Copy-Item C:\Windows\System32\curl.exe "$folder\photo-backup.exe"
Set-Content -Path "$folder\_curlrc" -Value 'url = "https://203.0.113.10/"', 'silent', 'connect-timeout = 3'
[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'Machine') + ";$folder", 'Machine')`,
  `& '${DOWNLOADS}\\wfwc.exe' --yes`,
];

/**
 The same machine after `photo-backup` was stopped and the window that asks closed without an answer.

 The window counts down from 30 seconds, and Windows reports a stopped program about a second later.
 */
export const PHOTO_BACKUP_WAS_STOPPED_AND_NOBODY_ANSWERED: readonly string[] = [
  ...WFWC_RUNS_AND_PHOTO_BACKUP_WANTS_OUT,
  String.raw`& 'C:\Program Files\Photo Backup\photo-backup.exe'
Start-Sleep -Seconds 36
exit 0`,
];
