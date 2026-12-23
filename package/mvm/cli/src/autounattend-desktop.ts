/**
 Unattend fragments that turn a Windows Server 2025 Desktop Experience
 installation into a testable desktop guest.

 The Server Core image needs none of them: it has no taskbar, no ordinary
 windows, no Server Manager and no lock screen. The desktop image disables
 Server Manager at logon, makes the built-in Administrator run with the filtered
 token so a `runas` verb raises the consent window, adds an ordinary local user,
 disables the lock screen and screen saver, and keeps the display awake so
 `mvm screenshot` and input tests always meet the signed-in desktop.

 @module
 */

/**
 Name of the ordinary local desktop user the desktop template creates.
 */
export const WINDOWS_DESKTOP_USER_NAME = 'user';

/**
 Password of the ordinary local desktop user.
 */
export const WINDOWS_DESKTOP_USER_PASSWORD = 'mvm';

/**
 Number of automatic Administrator logons the desktop template asks for.

 The Server Core template uses five, but the bake itself logs on several times
 and every guest created from the template starts with the same remaining count.
 A large number leaves every test guest signed in on each boot.
 */
export const WINDOWS_DESKTOP_AUTOLOGON_COUNT = 9_999;

/**
 One synchronous command with its description.
 */
type SynchronousCommand = {
  /**
   Text Windows runs, as `cmd.exe` reads it.
   */
  readonly commandLine: string;
  /**
   Line Windows Setup writes beside the command.
   */
  readonly description: string;
};

/**
 Commands the specialize pass runs before the first desktop logon.

 @returns the `<RunSynchronous>` block for `Microsoft-Windows-Deployment`
 
 @example
 ```ts
 windowsDesktopSpecializeCommandsXml(); // includes DoNotOpenServerManagerAtLogon
 ```
 */
export function windowsDesktopSpecializeCommandsXml(): string {
  /**
   Machine settings that do not depend on the first user's logon token.
   */
  const commands: readonly SynchronousCommand[] = [
    {
      commandLine:
        String.raw`reg.exe add "HKLM\SOFTWARE\Microsoft\ServerManager" /v DoNotOpenServerManagerAtLogon /t REG_DWORD /d 1 /f`,
      description: 'Do not open Server Manager at logon',
    },
    {
      commandLine:
        String.raw`reg.exe add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System" /v InactivityTimeoutSecs /t REG_DWORD /d 0 /f`,
      description: 'Do not lock the session after inactivity',
    },
    {
      commandLine:
        String.raw`reg.exe add "HKLM\SOFTWARE\Policies\Microsoft\Windows\Personalization" /v NoLockScreen /t REG_DWORD /d 1 /f`,
      description: 'Do not display the lock screen',
    },
    {
      commandLine:
        String.raw`reg.exe add "HKLM\SOFTWARE\Policies\Microsoft\Power\PowerSettings\0e796bdb-100d-47d6-a2d5-f7d2daa51f51" /v ACSettingIndex /t REG_DWORD /d 0 /f`,
      description: 'Do not require a password on wake while on AC power',
    },
    {
      commandLine:
        String.raw`reg.exe add "HKLM\SOFTWARE\Policies\Microsoft\Power\PowerSettings\0e796bdb-100d-47d6-a2d5-f7d2daa51f51" /v DCSettingIndex /t REG_DWORD /d 0 /f`,
      description: 'Do not require a password on wake while on battery power',
    },
  ];
  return `
      <RunSynchronous>${
    commands.map(function commandXml(
      command,
      index,
    ) {
      return `
        <RunSynchronousCommand wcm:action="add">
          <Order>${String(index + 1,)}</Order>
          <Path>${command.commandLine}</Path>
          <Description>${command.description}</Description>
        </RunSynchronousCommand>`;
    },)
      .join('',)
  }
      </RunSynchronous>`;
}

/**
 Local account XML the oobeSystem pass adds to `UserAccounts` for the desktop image.

 @returns the `<LocalAccounts>` block
 
 @example
 ```ts
 windowsDesktopLocalAccountsXml(); // includes <Name>user</Name>
 ```
 */
export function windowsDesktopLocalAccountsXml(): string {
  return `
        <LocalAccounts>
          <LocalAccount wcm:action="add">
            <Name>${WINDOWS_DESKTOP_USER_NAME}</Name>
            <DisplayName>${WINDOWS_DESKTOP_USER_NAME}</DisplayName>
            <Description>Ordinary desktop user</Description>
            <Group>Users</Group>
            <Password>
              <Value>${WINDOWS_DESKTOP_USER_PASSWORD}</Value>
              <PlainText>true</PlainText>
            </Password>
          </LocalAccount>
        </LocalAccounts>`;
}

/**
 First-logon commands the desktop image appends after the four every Windows image runs.

 @returns the extra `<SynchronousCommand>` entries
 
 @example
 ```ts
 windowsDesktopFirstLogonCommandsXml(); // includes FilterAdministratorToken
 ```
 */
export function windowsDesktopFirstLogonCommandsXml(): string {
  /**
   Number of first-logon commands the Server Core answer file already carries,
   which these commands follow.
   */
  const coreFirstLogonCommandCount = 4;
  /**
   Order number of the first desktop command, one after the Server Core ones.
   */
  const firstDesktopOrder = coreFirstLogonCommandCount + 1;
  /**
   Settings that keep the display awake and the user session unlocked.
   */
  const commands: readonly SynchronousCommand[] = [
    {
      commandLine:
        String.raw`reg.exe add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System" /v FilterAdministratorToken /t REG_DWORD /d 1 /f`,
      description: 'Run the built-in Administrator with the filtered token so consent opens on elevation',
    },
    {
      commandLine:
        'powershell -NoProfile -Command "powercfg /change monitor-timeout-ac 0; powercfg /change standby-timeout-ac 0; powercfg /change hibernate-timeout-ac 0; powercfg /h off"',
      description: 'Keep the display and guest awake, and turn hibernation off',
    },
    {
      commandLine:
        String.raw`powershell -NoProfile -Command "Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name ScreenSaveActive -Value '0'; Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name ScreenSaveTimeOut -Value '0'; Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name ScreenSaverIsSecure -Value '0'"`,
      description: 'Turn off the signed-in user screen saver and its password prompt',
    },
    {
      commandLine:
        String.raw`reg.exe load HKU\MvmDefault C:\Users\Default\NTUSER.DAT`,
      description: 'Load the default user hive for screen saver settings',
    },
    {
      commandLine:
        String.raw`reg.exe add "HKU\MvmDefault\Control Panel\Desktop" /v ScreenSaveActive /t REG_SZ /d 0 /f`,
      description: 'Turn off the default user screen saver',
    },
    {
      commandLine:
        String.raw`reg.exe add "HKU\MvmDefault\Control Panel\Desktop" /v ScreenSaveTimeOut /t REG_SZ /d 0 /f`,
      description: 'Give the default user screen saver no timeout',
    },
    {
      commandLine:
        String.raw`reg.exe add "HKU\MvmDefault\Control Panel\Desktop" /v ScreenSaverIsSecure /t REG_SZ /d 0 /f`,
      description: 'Do not require a password after the default user screen saver',
    },
    {
      commandLine:
        String.raw`reg.exe unload HKU\MvmDefault`,
      description: 'Unload the default user hive',
    },
  ];
  return commands.map(function commandXml(
    command,
    index,
  ) {
    return `
        <SynchronousCommand wcm:action="add">
          <Order>${String(index + firstDesktopOrder,)}</Order>
          <CommandLine>${command.commandLine}</CommandLine>
          <Description>${command.description}</Description>
        </SynchronousCommand>`;
  },)
    .join('',);
}
