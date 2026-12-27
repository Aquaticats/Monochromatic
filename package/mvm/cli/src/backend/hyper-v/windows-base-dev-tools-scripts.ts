/**
 PowerShell programs the Windows dev-tools base bake runs on the Hyper-V host:
 copy the plain Windows base beside it, start a machine on that copy, and shut
 the guest down with the base's password read from the credentials file on the
 host so the password never reaches this computer.
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';

//region Copying the plain base

/**
 PowerShell that copies the plain Windows base disk to the new base disk's path
 inside the bake's work folder and makes the copy writable.

 @param diskPath - destination disk path inside the bake work folder

 @param plainPath - read-only plain base disk to copy

 @returns PowerShell statements

 @example
 ```ts
 windowsToolsBakeCopyScript({ diskPath: 'C:\\b\\mvm-windows-tools-1\\disk.vhdx', plainPath: 'C:\\b\\windows-server-2025-eval-20260101T000000Z.vhdx' });
 ```
 */
export function windowsToolsBakeCopyScript({
  diskPath,
  plainPath,
}: {
  readonly diskPath: string;
  readonly plainPath: string;
},): string {
  return [
    '# mvm-windows-tools-copy',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmDisk = ${powerShellSingleQuoted(diskPath,)}`,
    '$mvmParent = Split-Path -Parent $mvmDisk',
    'if ($mvmParent -and (-not (Test-Path -LiteralPath $mvmParent))) { New-Item -ItemType Directory -Force -Path $mvmParent | Out-Null }',
    `Copy-Item -LiteralPath ${powerShellSingleQuoted(plainPath,)} -Destination $mvmDisk -Force`,
    '$mvmDiskItem = Get-Item -LiteralPath $mvmDisk',
    '$mvmDiskItem.IsReadOnly = $false',
    'Write-Output \'COPY_OK\'',
    '',
  ]
    .join('\n',);
}

//endregion Copying the plain base

//region The bake machine

/**
 PowerShell that makes and starts a generation 2 Hyper-V machine on the copied
 base disk alone with the network device the downloads need, then prints
 `MACHINE_ID <identifier>`.

 @param diskPath - copied base disk the machine runs on

 @param folder - attempt folder for the machine's files

 @param machineName - name Hyper-V shows for the bake machine

 @param memoryGiB - memory in gibibytes

 @param vcpus - processor count

 @returns PowerShell statements

 @example
 ```ts
 windowsToolsBakeMachineScript({ diskPath: 'C:\\b\\mvm-windows-tools-1\\disk.vhdx', folder: 'C:\\b\\mvm-windows-tools-1\\machine', machineName: 'mvm-hv-wtools-1', memoryGiB: 6, vcpus: 4 });
 ```
 */
export function windowsToolsBakeMachineScript({
  diskPath,
  folder,
  machineName,
  memoryGiB,
  vcpus,
}: {
  readonly diskPath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly memoryGiB: number;
  readonly vcpus: number;
},): string {
  /**
   Memory word Hyper-V takes.
   */
  const memory = `${String(memoryGiB,)}GB`;
  /**
   Quoted attempt folder.
   */
  const quotedFolder = powerShellSingleQuoted(folder,);
  return [
    '# mvm-windows-tools-machine',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmFolder = ${quotedFolder}`,
    `$mvmOld = @(Get-VM -ErrorAction SilentlyContinue | Where-Object { ($_.Path -eq $mvmFolder) -or $_.Path.StartsWith($mvmFolder + "\\", [StringComparison]::OrdinalIgnoreCase) })`,
    'foreach ($mvmOne in $mvmOld) {',
    '  Write-Output ("MVM_ABOUT: remove machine " + $mvmOne.Name)',
    '  Stop-VM -VM $mvmOne -Force -TurnOff -ErrorAction SilentlyContinue',
    '  Remove-VM -VM $mvmOne -Force -ErrorAction SilentlyContinue',
    '}',
    `if (Test-Path -LiteralPath ${quotedFolder}) { Write-Output ("MVM_ABOUT: delete folder " + ${quotedFolder}); Remove-Item -LiteralPath ${quotedFolder} -Recurse -Force }`,
    'New-Item -ItemType Directory -Force -Path $mvmFolder | Out-Null',
    `$mvmVm = New-VM -Name ${powerShellSingleQuoted(machineName,)} -Generation 2 -MemoryStartupBytes ${memory} -Path $mvmFolder -VHDPath ${powerShellSingleQuoted(diskPath,)} -SwitchName 'Default Switch'`,
    `Set-VMProcessor -VMName $mvmVm.Name -Count ${String(vcpus,)}`,
    `Set-VMMemory -VMName $mvmVm.Name -DynamicMemoryEnabled $false -StartupBytes ${memory}`,
    'Set-VM -VMName $mvmVm.Name -AutomaticCheckpointsEnabled $false',
    'Set-VMFirmware -VMName $mvmVm.Name -EnableSecureBoot Off',
    'Set-VMFirmware -VMName $mvmVm.Name -BootOrder (Get-VMHardDiskDrive -VMName $mvmVm.Name)',
    'Start-VM -VM $mvmVm',
    'Write-Output ("MACHINE_ID " + $mvmVm.Id.ToString())',
    '',
  ]
    .join('\n',);
}

//endregion The bake machine

//region Shutting the guest down

/**
 PowerShell that shuts the bake guest down through PowerShell Direct, taking
 the base's password from the credentials file on the host and waiting until
 Hyper-V shows the machine off, printing `GUEST_OFF` or `SHUTDOWN_WAITING`.

 @param credentialsPath - base credentials file on the host

 @param machineId - Hyper-V identifier of the bake machine

 @param waitSeconds - how long to wait for the machine to be off

 @returns PowerShell statements

 @example
 ```ts
 windowsToolsShutdownScript({ credentialsPath: 'C:\\b\\windows-credentials.json', machineId: 'abc', waitSeconds: 180 });
 ```
 */
export function windowsToolsShutdownScript({
  credentialsPath,
  machineId,
  waitSeconds,
}: {
  readonly credentialsPath: string;
  readonly machineId: string;
  readonly waitSeconds: number;
},): string {
  return [
    '# mvm-windows-tools-shutdown',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmCredentials = Get-Content -LiteralPath ${powerShellSingleQuoted(credentialsPath,)} -Raw | ConvertFrom-Json`,
    '$mvmPw = [string]$mvmCredentials.password',
    '$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force',
    `$mvmCred = New-Object System.Management.Automation.PSCredential(${powerShellSingleQuoted(HYPERV_WINDOWS_GUEST_USER,)}, $mvmSec)`,
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    '$mvmVmNow = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    'if (($null -eq $mvmVmNow) -or ($mvmVmNow.State -eq \'Off\')) { Write-Output \'GUEST_OFF\'; exit 0 }',
    '$mvmSession = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop',
    'try {',
    '  Invoke-Command -Session $mvmSession -ScriptBlock { & shutdown.exe /s /t 0 } -ErrorAction SilentlyContinue | Out-Null',
    '} catch {',
    '}',
    'Remove-PSSession $mvmSession -ErrorAction SilentlyContinue | Out-Null',
    `$mvmDeadline = (Get-Date).AddSeconds(${String(waitSeconds,)})`,
    'while ((Get-Date) -lt $mvmDeadline) {',
    '  $mvmVm = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    '  if (($null -eq $mvmVm) -or ($mvmVm.State -eq \'Off\')) { Write-Output \'GUEST_OFF\'; exit 0 }',
    '  Start-Sleep -Milliseconds 1000',
    '}',
    'Write-Output \'SHUTDOWN_WAITING\'',
    '',
  ]
    .join('\n',);
}

//endregion Shutting the guest down

//region Installing the dev tools

/**
 Host script that decodes the pushed install script into the host folder and
 runs the inner guest script through PowerShell Direct, with the base password
 read from the credentials file on the host.

 @param credentialsPath - base credentials file on the host

 @param innerScript - guest script the host wrapper runs

 @param scriptBase64 - base64 text of the install script pushed to the host

 @param scriptPath - host path of the install script from the shared recipe

 @returns host PowerShell script text

 @example
 ```ts
 windowsToolsInstallHostScript({ credentialsPath: 'C:\\b\\c.json', innerScript: 'exit 0', scriptBase64: 'aGk=', scriptPath: 'C:\\mvm-dev-tools-install.ps1' });
 ```
 */
export function windowsToolsInstallHostScript({
  credentialsPath,
  innerScript,
  scriptBase64,
  scriptPath,
}: {
  readonly credentialsPath: string;
  readonly innerScript: string;
  readonly scriptBase64: string;
  readonly scriptPath: string;
},): string {
  /**
   Encoded inner script, UTF-16LE base64 as PowerShell's encoded command takes.
   */
  const inner = Buffer.from(
    [
      '$ProgressPreference = \'SilentlyContinue\'',
      innerScript,
    ]
      .join('\n',),
    'utf16le',
  )
    .toString('base64',);
  return [
    '# mvm-windows-guest-host',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmCredentials = Get-Content -LiteralPath ${powerShellSingleQuoted(credentialsPath,)} -Raw | ConvertFrom-Json`,
    '$mvmPassword = [string]$mvmCredentials.password',
    'if ($mvmPassword -eq \'\') { throw \'the Windows base credentials file holds no password\' }',
    '$mvmForwarded = [Console]::In.ReadToEnd()',
    `$mvmInner = ${powerShellSingleQuoted(inner,)}`,
    `$mvmScriptPath = ${powerShellSingleQuoted(scriptPath,)}`,
    `$mvmScriptBytes = ${powerShellSingleQuoted(scriptBase64,)}`,
    '$mvmScriptParent = Split-Path -Parent $mvmScriptPath',
    'if ($mvmScriptParent -and (-not (Test-Path -LiteralPath $mvmScriptParent))) { New-Item -ItemType Directory -Force -Path $mvmScriptParent | Out-Null }',
    '[System.IO.File]::WriteAllBytes($mvmScriptPath, [Convert]::FromBase64String($mvmScriptBytes))',
    '$mvmInPath = $mvmScriptPath + \'.stdin\'',
    '$mvmOutPath = $mvmScriptPath + \'.stdout\'',
    '$mvmErrPath = $mvmScriptPath + \'.stderr\'',
    'Set-Content -LiteralPath $mvmInPath -Value ($mvmPassword + "`n" + $mvmForwarded) -Encoding ASCII -NoNewline',
    '$mvmProc = Start-Process -FilePath \'powershell.exe\' -ArgumentList @(\'-NoProfile\', \'-NonInteractive\', \'-EncodedCommand\', $mvmInner) -RedirectStandardInput $mvmInPath -RedirectStandardOutput $mvmOutPath -RedirectStandardError $mvmErrPath -PassThru -WindowStyle Hidden',
    '$null = $mvmProc.Handle',
    '$mvmProc.WaitForExit()',
    'if (Test-Path -LiteralPath $mvmOutPath) { $mvmOutText = [System.IO.File]::ReadAllText($mvmOutPath); if ($mvmOutText -ne \'\') { Write-Output $mvmOutText.TrimEnd() } }',
    'if (Test-Path -LiteralPath $mvmErrPath) { $mvmErrText = [System.IO.File]::ReadAllText($mvmErrPath); if ($mvmErrText -ne \'\') { Write-Output $mvmErrText.TrimEnd() } }',
    'Remove-Item -LiteralPath $mvmInPath, $mvmOutPath, $mvmErrPath -Force -ErrorAction SilentlyContinue',
    'if ($null -eq $mvmProc.ExitCode) { Write-Output \'Windows gave no exit code for the host install script\'; exit 1 }',
    'exit $mvmProc.ExitCode',
    '',
  ]
    .join('\n',);
}

/**
 Host script that copies the pushed install script from the host into the bake
 machine, runs it there and answers `MVM_BAKE_INSTALL_EXIT <status>`, then shuts
 the guest down. It runs on the host, wrapped with the base password read from
 the host's credentials file, and takes the install script's host path.

 @param hostScriptPath - host path of the pushed install script

 @param installScriptPath - guest path the install script takes

 @param machineId - Hyper-V identifier of the bake machine

 @param progressPath - host file the guest output lines are streamed into

 @returns host PowerShell script text

 @example
 ```ts
 windowsToolsInstallGuestScript({ hostScriptPath: 'C:\\b\\m\\mvm-dev-tools-install.ps1', installScriptPath: 'C:\\mvm-dev-tools-install.ps1', machineId: 'abc', progressPath: 'C:\\b\\m\\progress.log' });
 ```
 */
export function windowsToolsInstallGuestScript({
  hostScriptPath,
  installScriptPath,
  machineId,
  progressPath,
}: {
  readonly hostScriptPath: string;
  readonly installScriptPath: string;
  readonly machineId: string;
  readonly progressPath: string;
},): string {
  return [
    '# mvm-windows-tools-install',
    '$ErrorActionPreference = \'Stop\'',
    '$mvmPw = [Console]::In.ReadLine()',
    '$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force',
    `$mvmCred = New-Object System.Management.Automation.PSCredential(${powerShellSingleQuoted(HYPERV_WINDOWS_GUEST_USER,)}, $mvmSec)`,
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    `$mvmProgress = ${powerShellSingleQuoted(progressPath,)}`,
    '$mvmSession = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop',
    'try {',
    `  $mvmPath = ${powerShellSingleQuoted(hostScriptPath,)}`,
    `  $mvmScript = ${powerShellSingleQuoted(installScriptPath,)}`,
    '  $mvmBytes = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes($mvmPath))',
    '  Invoke-Command -Session $mvmSession -ArgumentList $mvmScript, $mvmBytes -ScriptBlock {',
    '    param($Path, $Bytes)',
    '    $parent = Split-Path -Parent $Path',
    '    if ($parent -and (-not (Test-Path -LiteralPath $parent))) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }',
    '    [System.IO.File]::WriteAllBytes($Path, [Convert]::FromBase64String($Bytes))',
    '  } -ErrorAction Stop | Out-Null',
    '  Invoke-Command -Session $mvmSession -ArgumentList $mvmScript -ScriptBlock {',
    '    param($Path)',
    '    $ProgressPreference = \'SilentlyContinue\'',
    '    $ErrorActionPreference = \'Stop\'',
    String.raw`    $log = 'C:\mvm-dev-tools-install.log'`,
    String.raw`    $err = 'C:\mvm-dev-tools-install.err.log'`,
    '    Remove-Item -LiteralPath $log, $err -Force -ErrorAction SilentlyContinue',
    '    $proc = Start-Process -FilePath \'powershell.exe\' -ArgumentList @(\'-NoProfile\', \'-NonInteractive\', \'-ExecutionPolicy\', \'Bypass\', \'-File\', $Path) -RedirectStandardOutput $log -RedirectStandardError $err -PassThru -WindowStyle Hidden',
    '    $null = $proc.Handle',
    '    $seen = 0',
    '    while (-not $proc.HasExited) {',
    '      Start-Sleep -Milliseconds 1000',
    '      if (Test-Path -LiteralPath $log) {',
    '        $lines = @(Get-Content -LiteralPath $log -ErrorAction SilentlyContinue)',
    '        while ($seen -lt $lines.Count) { Write-Output (\'MVM_LOG \' + [string]$lines[$seen]); $seen += 1 }',
    '      }',
    '    }',
    '    if (Test-Path -LiteralPath $log) {',
    '      $lines = @(Get-Content -LiteralPath $log -ErrorAction SilentlyContinue)',
    '      while ($seen -lt $lines.Count) { Write-Output (\'MVM_LOG \' + [string]$lines[$seen]); $seen += 1 }',
    '    }',
    '    if (Test-Path -LiteralPath $err) {',
    '      $errLines = @(Get-Content -LiteralPath $err -ErrorAction SilentlyContinue)',
    '      foreach ($line in $errLines) { Write-Output (\'MVM_LOG \' + [string]$line) }',
    '    }',
    '    $proc.WaitForExit()',
    '    $mvmExit = $proc.ExitCode',
    '    if ($null -eq $mvmExit) {',
    '      Write-Output \'MVM_LOG Windows gave no exit code for the guest install\'',
    '      Write-Output \'MVM_BAKE_INSTALL_EXIT missing\'',
    '    } else {',
    '      Write-Output (\'MVM_BAKE_INSTALL_EXIT \' + $mvmExit)',
    '    }',
    '  } -ErrorAction Stop | ForEach-Object {',
    '    $line = [string]$_',
    '    if ($mvmProgress -ne \'\') { Add-Content -LiteralPath $mvmProgress -Value $line -Encoding UTF8 }',
    '    Write-Output $line',
    '  }',
    '} finally {',
    '  Remove-PSSession $mvmSession -ErrorAction SilentlyContinue | Out-Null',
    '}',
    '',
  ]
    .join('\n',);
}

//endregion Installing the dev tools

//region Finishing the base

/**
 PowerShell that removes the bake machine, moves the disk it ran on to its
 final base path and removes the work folder, printing `BASE_READY <bytes>`.

 @param diskPath - disk inside the work folder the bake machine ran on

 @param finalPath - final base disk path

 @param machineId - Hyper-V identifier of the bake machine

 @param workFolder - work folder holding the disk and the machine's files

 @returns PowerShell statements

 @example
 ```ts
 windowsToolsBakeFinishScript({ diskPath: 'C:\\b\\mvm-windows-tools-1\\disk.vhdx', finalPath: 'C:\\b\\b.vhdx', machineId: 'abc', workFolder: 'C:\\b\\mvm-windows-tools-1' });
 ```
 */
export function windowsToolsBakeFinishScript({
  diskPath,
  finalPath,
  machineId,
  workFolder,
}: {
  readonly diskPath: string;
  readonly finalPath: string;
  readonly machineId: string;
  readonly workFolder: string;
},): string {
  return [
    '# mvm-windows-tools-finish',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(machineId,)} -ErrorAction SilentlyContinue`,
    'if ($null -ne $mvmVm) { Write-Output ("MVM_ABOUT: remove machine " + $mvmVm.Name); Stop-VM -VM $mvmVm -Force -TurnOff -ErrorAction SilentlyContinue; Remove-VM -VM $mvmVm -Force -ErrorAction SilentlyContinue }',
    `if (Test-Path -LiteralPath ${powerShellSingleQuoted(finalPath,)}) { Write-Output ("MVM_ABOUT: delete base disk " + ${powerShellSingleQuoted(finalPath,)}); Remove-Item -LiteralPath ${powerShellSingleQuoted(finalPath,)} -Force }`,
    'for ($mvmTry = 0; $mvmTry -lt 30; $mvmTry += 1) {',
    '  try {',
    `    Move-Item -LiteralPath ${powerShellSingleQuoted(diskPath,)} -Destination ${powerShellSingleQuoted(finalPath,)} -ErrorAction Stop`,
    '    break',
    '  } catch {',
    '    Start-Sleep -Milliseconds 1000',
    '  }',
    '}',
    `if (-not (Test-Path -LiteralPath ${powerShellSingleQuoted(finalPath,)})) { throw 'the baked Windows dev-tools base disk could not be moved out of the work folder' }`,
    `$mvmWork = ${powerShellSingleQuoted(workFolder,)}`,
    'if (Test-Path -LiteralPath $mvmWork) {',
    '  Write-Output ("MVM_ABOUT: delete work folder " + $mvmWork)',
    '  for ($mvmTry = 0; $mvmTry -lt 40; $mvmTry += 1) {',
    '    Remove-Item -LiteralPath $mvmWork -Recurse -Force -ErrorAction SilentlyContinue',
    '    if (-not (Test-Path -LiteralPath $mvmWork)) { break }',
    '    Start-Sleep -Milliseconds 500',
    '  }',
    '}',
    `$mvmSize = (Get-Item -LiteralPath ${powerShellSingleQuoted(finalPath,)}).Length`,
    'Write-Output ("BASE_READY " + $mvmSize)',
    '',
  ]
    .join('\n',);
}

//endregion Finishing the base
