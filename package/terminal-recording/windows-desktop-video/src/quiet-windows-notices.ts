/**
 PowerShell text that keeps the notices of Windows off the screen while a video is recorded.

 A recorded guest showed Windows Backup's toast across the terminal: it covers the text
 that the scenario types and appears about two minutes after the desktop is up.
 The text turns every toast off for the person signed in, disables the Windows Backup
 task that raises that toast, and restarts the notification service so the setting takes effect.

 @internal
 */
export const QUIET_WINDOWS_NOTICES: string = String.raw`$ErrorActionPreference = 'Stop'
$person = Split-Path -Leaf (Get-CimInstance Win32_ComputerSystem).UserName
$sid = (New-Object System.Security.Principal.NTAccount($person)).Translate([System.Security.Principal.SecurityIdentifier]).Value
$user = "Registry::HKEY_USERS\$sid"
foreach ($folder in @(
  "$user\Software\Microsoft\Windows\CurrentVersion\PushNotifications",
  "$user\Software\Policies\Microsoft\Windows\CurrentVersion\PushNotifications",
  "$user\Software\Policies\Microsoft\Windows\Explorer"
)) {
  if (-not (Test-Path -Path $folder)) { New-Item -Path $folder -Force | Out-Null }
}
Set-ItemProperty -Path "$user\Software\Microsoft\Windows\CurrentVersion\PushNotifications" -Name ToastEnabled -Value 0 -Type DWord
Set-ItemProperty -Path "$user\Software\Policies\Microsoft\Windows\CurrentVersion\PushNotifications" -Name NoToastApplicationNotification -Value 1 -Type DWord
Set-ItemProperty -Path "$user\Software\Policies\Microsoft\Windows\Explorer" -Name DisableNotificationCenter -Value 1 -Type DWord
Get-Service -Name 'WpnUserService*' | Restart-Service -Force
Get-ScheduledTask -TaskPath '\Microsoft\Windows\CloudRestore\' -TaskName 'Backup' -ErrorAction SilentlyContinue | Disable-ScheduledTask | Out-Null`;
