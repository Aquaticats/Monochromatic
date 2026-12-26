/**
 PowerShell programs that make, start, wait for, rename and reach one Windows
 machine under Hyper-V. Commands and files travel over PowerShell Direct with
 the base's password read from its credentials file on the Windows computer and
 handed to the guest script on standard input, never on a command line, never
 printed and never brought to this computer.

 @module
 */

import {
  makerIdentityFirstActScript,
  powerShellSingleQuoted,
} from './maker-identity.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';

//region Opening a guest script on the host

/**
 Wraps one guest PowerShell script in the host script that reads the base's
 password from its credentials file on the Windows computer and pipes the
 password, then any forwarded standard input, to that script's standard input.

 @param credentialsPath - base credentials file on the host

 @param innerScript - guest script reading the password on its first line

 @returns host PowerShell script text

 @example
 ```ts
 const host = windowsGuestHostScript({ credentialsPath: 'C:\\b\\c.json', innerScript: 'exit 0' });
 ```
 */
export function windowsGuestHostScript({
  credentialsPath,
  innerScript,
}: {
  readonly credentialsPath: string;
  readonly innerScript: string;
},): string {
  /**
   Encoded inner script, UTF-16LE base64 as PowerShell's encoded command takes.
   */
  const inner = Buffer.from(
    innerScript,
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
    '($mvmPassword + "`n" + $mvmForwarded) | & powershell.exe -NoProfile -NonInteractive -EncodedCommand $mvmInner',
    'if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell statements building the guest credential from the password line.

 @param machineId - Hyper-V identifier of the machine

 @returns PowerShell statements defining `$mvmPw`, `$mvmCred` and `$mvmId`

 @example
 ```ts
 const cred = windowsCredentialStatements({ machineId: 'abc' });
 ```
 */
function windowsCredentialStatements({ machineId, }: { readonly machineId: string; },): readonly string[] {
  return [
    '$mvmPw = [Console]::In.ReadLine()',
    '$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force',
    `$mvmCred = New-Object System.Management.Automation.PSCredential(${powerShellSingleQuoted(HYPERV_WINDOWS_GUEST_USER,)}, $mvmSec)`,
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
  ];
}

/**
 PowerShell statements opening a credential from the password line and one
 PowerShell Direct session to the named machine.

 @param machineId - Hyper-V identifier of the machine

 @returns PowerShell statements defining `$mvmPw`, `$mvmCred`, `$mvmId` and `$mvmSession`

 @example
 ```ts
 const open = windowsSessionOpenStatements({ machineId: 'abc' });
 ```
 */
function windowsSessionOpenStatements({ machineId, }: { readonly machineId: string; },): readonly string[] {
  return [
    ...windowsCredentialStatements({ machineId, },),
    '$mvmSession = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop',
  ];
}

/**
 PowerShell statements closing the session when one stands.

 @returns PowerShell statements
 */
function sessionCloseStatement(): string {
  return 'Remove-PSSession $mvmSession -ErrorAction SilentlyContinue | Out-Null';
}

//endregion Opening a guest script on the host

//region Making and starting

/**
 PowerShell that makes one Windows machine as a differencing child of the
 read-only Windows base, writes the maker's identity into the attempt folder as
 its first act, and prints `MACHINE_ID <identifier>`.

 @param baseDiskPath - read-only parent disk on the host

 @param computerName - unique computer name the machine takes

 @param diskPath - differencing child disk path

 @param folder - attempt folder on the host

 @param machineName - name Hyper-V shows

 @param memoryGiB - memory in gibibytes

 @param vcpus - processor count

 @returns PowerShell statements

 @example
 ```ts
 windowsMachineCreateScript({
   baseDiskPath: 'C:\\ProgramData\\mvm\\base\\windows.vhdx',
   computerName: 'mvm-win-1',
   diskPath: 'C:\\ProgramData\\mvm\\win-1\\disk.vhdx',
   folder: 'C:\\ProgramData\\mvm\\win-1',
   machineName: 'mvm-win-1',
   memoryGiB: 4,
   vcpus: 4,
 });
 ```
 */
export function windowsMachineCreateScript({
  baseDiskPath,
  computerName,
  diskPath,
  folder,
  machineName,
  memoryGiB,
  vcpus,
}: {
  readonly baseDiskPath: string;
  readonly computerName: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly memoryGiB: number;
  readonly vcpus: number;
},): string {
  /**
   Memory size word PowerShell's Hyper-V cmdlets take.
   */
  const memory = `${String(memoryGiB,)}GB`;
  return [
    '# mvm-windows-machine-create',
    makerIdentityFirstActScript({ folder, },),
    '$ErrorActionPreference = \'Stop\'',
    `$mvmFolder = ${powerShellSingleQuoted(folder,)}`,
    `$mvmComputer = ${powerShellSingleQuoted(computerName,)}`,
    `New-VHD -Path ${powerShellSingleQuoted(diskPath,)} -Differencing -ParentPath ${powerShellSingleQuoted(baseDiskPath,)} | Out-Null`,
    `$mvmVm = New-VM -Name ${powerShellSingleQuoted(machineName,)} -MemoryStartupBytes ${memory} -Generation 2 -Path $mvmFolder -VHDPath ${powerShellSingleQuoted(diskPath,)} -SwitchName 'Default Switch'`,
    `Set-VMProcessor -VMName $mvmVm.Name -Count ${String(vcpus,)}`,
    'Set-VMFirmware -VMName $mvmVm.Name -EnableSecureBoot Off',
    'Set-VMFirmware -VMName $mvmVm.Name -BootOrder (Get-VMHardDiskDrive -VMName $mvmVm.Name)',
    'Set-VM -VMName $mvmVm.Name -AutomaticCheckpointsEnabled $false',
    `Set-VMMemory -VMName $mvmVm.Name -DynamicMemoryEnabled $false -StartupBytes ${memory}`,
    'Write-Output ("MACHINE_ID " + $mvmVm.Id.ToString())',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that starts one Windows machine and prints `STARTED`.

 @param machineId - Hyper-V identifier of the machine

 @returns PowerShell statements

 @example
 ```ts
 windowsMachineStartScript({ machineId: 'abc' });
 ```
 */
export function windowsMachineStartScript({ machineId, }: { readonly machineId: string; },): string {
  return [
    '# mvm-windows-machine-start',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(machineId,)}`,
    'Start-VM -VM $mvmVm',
    'Write-Output \'STARTED\'',
    '',
  ]
    .join('\n',);
}

//endregion Making and starting

//region Waiting and renaming

/**
 PowerShell that waits for PowerShell Direct to answer, prints
 `DIRECT_READY <computer name>`, `DIRECT_WAITING`, or `VM_GONE`, and saves a
 thumbnail of the machine when the wait ends unanswered.

 @param machineId - Hyper-V identifier of the machine

 @param name - mvm machine name, for the failure sentence beside a missing picture

 @param picturePath - file path the thumbnail is saved at on the host

 @param waitSeconds - how long this look may wait

 @returns PowerShell statements

 @example
 ```ts
 windowsMachineDirectScript({ machineId: 'abc', name: 'win-1', picturePath: 'C:\\a.png', waitSeconds: 30 });
 ```
 */
export function windowsMachineDirectScript({
  machineId,
  name,
  picturePath,
  waitSeconds,
}: {
  readonly machineId: string;
  readonly name: string;
  readonly picturePath: string;
  readonly waitSeconds: number;
},): string {
  return [
    `# mvm-windows-machine-direct ${name}`,
    '$ErrorActionPreference = \'Stop\'',
    ...windowsCredentialStatements({ machineId, },),
    `$mvmPicture = ${powerShellSingleQuoted(picturePath,)}`,
    `$mvmDeadline = (Get-Date).AddSeconds(${String(waitSeconds,)})`,
    'while ((Get-Date) -lt $mvmDeadline) {',
    '  $mvmVm = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    '  if ($null -eq $mvmVm) { Write-Output \'VM_GONE\'; exit 3 }',
    '  if ($mvmVm.State -eq \'Running\') {',
    '    try {',
    '      $mvmLook = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop',
    '      $mvmName = Invoke-Command -Session $mvmLook -ScriptBlock { $env:COMPUTERNAME } -ErrorAction Stop',
    '      Remove-PSSession $mvmLook -ErrorAction SilentlyContinue | Out-Null',
    '      Write-Output ("DIRECT_READY " + $mvmName)',
    '      exit 0',
    '    } catch {',
    '    }',
    '  }',
    '  Start-Sleep -Milliseconds 2000',
    '}',
    'if ($mvmPicture -ne \'\') {',
    '  try {',
    '    $mvmCs = Get-WmiObject -Namespace root\\virtualization\\v2 -Class Msvm_ComputerSystem -Filter ("Name=\'" + $mvmId + "\'") -ErrorAction Stop',
    '    $mvmVsms = Get-WmiObject -Namespace root\\virtualization\\v2 -Class Msvm_VirtualSystemManagementService -ErrorAction Stop',
    '    $mvmThumb = $mvmVsms.GetVirtualSystemThumbnailImage($mvmCs, 1024, 768)',
    '    $mvmBytes = $null',
    '    if ($mvmThumb -is [byte[]]) { $mvmBytes = $mvmThumb } elseif ($null -ne $mvmThumb.ThumbnailImage) { $mvmBytes = $mvmThumb.ThumbnailImage }',
    '    if ($null -eq $mvmBytes) { throw \'the thumbnail call returned no picture\' }',
    '    Add-Type -AssemblyName System.Drawing',
    '    $mvmBmp = New-Object System.Drawing.Bitmap(1024, 768, [System.Drawing.Imaging.PixelFormat]::Format16bppRgb565)',
    '    $mvmRect = New-Object System.Drawing.Rectangle(0, 0, 1024, 768)',
    '    $mvmData = $mvmBmp.LockBits($mvmRect, [System.Drawing.Imaging.ImageLockMode]::WriteOnly, $mvmBmp.PixelFormat)',
    '    [System.Runtime.InteropServices.Marshal]::Copy($mvmBytes, 4, $mvmData.Scan0, 1024 * 768 * 2)',
    '    $mvmBmp.UnlockBits($mvmData)',
    '    $mvmBmp.Save($mvmPicture, [System.Drawing.Imaging.ImageFormat]::Png)',
    '    $mvmBmp.Dispose()',
    '    Write-Output ("PICTURE " + $mvmPicture)',
    '  } catch {',
    '    Write-Output ("PICTURE_FAILED " + $_.Exception.Message)',
    '  }',
    '}',
    `Write-Output 'DIRECT_WAITING 0'`,
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that renames the Windows computer and restarts it, printing
 `RENAME_REQUESTED` once the request was sent.

 @param machineId - Hyper-V identifier of the machine

 @param newName - unique computer name to take

 @returns PowerShell statements

 @example
 ```ts
 windowsMachineRenameScript({ machineId: 'abc', newName: 'mvm-win-1' });
 ```
 */
export function windowsMachineRenameScript({
  machineId,
  newName,
}: {
  readonly machineId: string;
  readonly newName: string;
},): string {
  return [
    '# mvm-windows-machine-rename',
    '$ErrorActionPreference = \'Stop\'',
    ...windowsSessionOpenStatements({ machineId, },),
    'try {',
    `  Invoke-Command -Session $mvmSession -ScriptBlock { param($mvmNewName) Rename-Computer -NewName $mvmNewName -Force -ErrorAction Stop; Restart-Computer -Force -ErrorAction SilentlyContinue } -ArgumentList ${powerShellSingleQuoted(newName,)} -ErrorAction Stop`,
    '} catch {',
    '}',
    sessionCloseStatement(),
    'Write-Output \'RENAME_REQUESTED\'',
    '',
  ]
    .join('\n',);
}

//endregion Waiting and renaming

//region Commands

/**
 Builds the PowerShell script the caller's words become, matching the Windows
 machines on the other backends: one word is the whole line, several words are
 quoted as literal arguments to the first, a cmd command becomes `cmd.exe /c`,
 output is UTF-8, and an uncaught error prints on standard error and exits 1.

 @param words - words the caller gave after `--`

 @returns PowerShell body text

 @throws Error when the caller gave no word

 @example
 ```ts
 windowsMachineCommandBody({ words: ['Write-Output', 'hi'] });
 ```
 */
export function windowsMachineCommandBody({ words, }: { readonly words: readonly string[]; },): string {
  /**
   First word, which is the whole line when alone.
   */
  const [only, ...rest] = words;
  if (only === undefined) {
    throw new Error('mvm exec needs a command: give one word, the whole PowerShell line, as in `mvm exec <name> -- \'Write-Output hi\'`',);
  }
  /**
   Whole line when only one word was given.
   */
  const line = only;
  /**
   Whether the line names cmd directly.
   */
  const cmdMatch = /^cmd(?:\.exe)?\s+(?:\/[ck]\s+)?(.*)$/is.exec(line,);
  /**
   Body PowerShell runs.
   */
  const body = (rest.length === 0)
    ? ((cmdMatch === null)
      ? line
      : `& 'cmd.exe' '/c' ${powerShellSingleQuoted(cmdMatch[1] ?? '',)}`)
    : `& ${[
      only,
      ...rest,
    ].map(function quoted(word,) {
      return powerShellSingleQuoted(word,);
    },)
      .join(' ',)}`;
  return [
    '$OutputEncoding = New-Object System.Text.UTF8Encoding($false)',
    '[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)',
    '$ProgressPreference = \'SilentlyContinue\'',
    '$ErrorActionPreference = \'Stop\'',
    'try {',
    body,
    'if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }',
    '} catch {',
    '[Console]::Error.WriteLine($_.Exception.Message)',
    'exit 1',
    '}',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that runs one command in the guest through PowerShell Direct and
 prints its exit code and both streams as base64 text, keeping every byte
 including the last newline.

 @param machineId - Hyper-V identifier of the machine

 @param words - words the caller gave after `--`

 @returns PowerShell statements

 @example
 ```ts
 windowsMachineExecScript({ machineId: 'abc', words: ['Write-Output', 'hi'] });
 ```
 */
export function windowsMachineExecScript({
  machineId,
  words,
}: {
  readonly machineId: string;
  readonly words: readonly string[];
},): string {
  /**
   Body script encoded UTF-16LE as PowerShell's encoded command takes.
   */
  const encodedBody = Buffer.from(
    windowsMachineCommandBody({ words, },),
    'utf16le',
  )
    .toString('base64',);
  return [
    '# mvm-windows-exec',
    '$ErrorActionPreference = \'Stop\'',
    ...windowsSessionOpenStatements({ machineId, },),
    '$mvmForwarded = [Console]::In.ReadToEnd().Trim()',
    `$mvmBody = ${powerShellSingleQuoted(encodedBody,)}`,
    'try {',
    '  $mvmResult = Invoke-Command -Session $mvmSession -ArgumentList $mvmBody, $mvmForwarded -ScriptBlock {',
    '    param($EncodedBody, $InputBase64)',
    '    $psi = New-Object System.Diagnostics.ProcessStartInfo',
    '    $psi.FileName = \'powershell.exe\'',
    '    $psi.Arguments = \'-NoProfile -NonInteractive -EncodedCommand \' + $EncodedBody',
    '    $psi.UseShellExecute = $false',
    '    $psi.RedirectStandardOutput = $true',
    '    $psi.RedirectStandardError = $true',
    '    $psi.RedirectStandardInput = $true',
    '    $psi.CreateNoWindow = $true',
    '    $p = [System.Diagnostics.Process]::Start($psi)',
    '    if ($InputBase64) { $inBytes = [Convert]::FromBase64String($InputBase64); $p.StandardInput.BaseStream.Write($inBytes, 0, $inBytes.Length); $p.StandardInput.BaseStream.Flush() }',
    '    $p.StandardInput.Close()',
    '    $out = New-Object System.IO.MemoryStream',
    '    $err = New-Object System.IO.MemoryStream',
    '    $outTask = $p.StandardOutput.BaseStream.CopyToAsync($out)',
    '    $errTask = $p.StandardError.BaseStream.CopyToAsync($err)',
    '    $p.WaitForExit()',
    '    $outTask.Wait()',
    '    $errTask.Wait()',
    '    return [pscustomobject]@{ Code = $p.ExitCode; Out = [Convert]::ToBase64String($out.ToArray()); Err = [Convert]::ToBase64String($err.ToArray()) }',
    '  }',
    '  Write-Output ("MVM_EXIT " + $mvmResult.Code)',
    '  Write-Output ("MVM_OUT " + $mvmResult.Out)',
    '  Write-Output ("MVM_ERR " + $mvmResult.Err)',
    '} finally {',
    `  ${sessionCloseStatement()}`,
    '}',
    '',
  ]
    .join('\n',);
}

//endregion Commands

//region Files

/**
 PowerShell that writes the base64 file content read from standard input into
 the guest through PowerShell Direct in chunks, then prints the guest file's
 SHA-256 hash and byte count.

 @param machineId - Hyper-V identifier of the machine

 @param guestPath - destination path in the guest

 @returns PowerShell statements

 @example
 ```ts
 windowsMachinePushScript({ machineId: 'abc', guestPath: 'C:\\Temp\\in.bin' });
 ```
 */
export function windowsMachinePushScript({
  machineId,
  guestPath,
}: {
  readonly machineId: string;
  readonly guestPath: string;
},): string {
  return [
    '# mvm-windows-push',
    '$ErrorActionPreference = \'Stop\'',
    ...windowsSessionOpenStatements({ machineId, },),
    '$mvmForwarded = [Console]::In.ReadToEnd().Trim()',
    `$mvmPath = ${powerShellSingleQuoted(guestPath,)}`,
    'try {',
    '  Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock {',
    '    param($Path)',
    '    $parent = Split-Path -Parent $Path',
    '    if ($parent) { if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null } }',
    '  }',
    '$mvmFirst = $true',
    '$mvmStart = 0',
    'do {',
    '  $mvmChunk = \'\'',
    '  if ($mvmStart -lt $mvmForwarded.Length) { $mvmChunk = $mvmForwarded.Substring($mvmStart, [Math]::Min(24000, $mvmForwarded.Length - $mvmStart)) }',
    '  Invoke-Command -Session $mvmSession -ArgumentList $mvmPath, $mvmChunk, $mvmFirst -ScriptBlock {',
    '    param($Path, $Chunk, $First)',
    '    $bytes = [Convert]::FromBase64String($Chunk)',
    '    $mode = [System.IO.FileMode]::Create',
    '    if (-not $First) { $mode = [System.IO.FileMode]::Append }',
    '    $stream = New-Object System.IO.FileStream($Path, $mode, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None)',
    '    try { $stream.Write($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }',
    '  }',
    '  $mvmFirst = $false',
    '  $mvmStart += 24000',
    '} while ($mvmStart -lt $mvmForwarded.Length)',
    '  $mvmHash = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock { param($Path) (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash }',
    '  $mvmSize = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock { param($Path) (Get-Item -LiteralPath $Path).Length }',
    '  Write-Output ("GUEST_SHA256 " + $mvmHash)',
    '  Write-Output ("GUEST_SIZE " + $mvmSize)',
    '} finally {',
    `  ${sessionCloseStatement()}`,
    '}',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that reads one guest file through PowerShell Direct in chunks and
 prints its SHA-256 hash, byte count and base64 content lines.

 @param machineId - Hyper-V identifier of the machine

 @param guestPath - source path in the guest

 @returns PowerShell statements

 @example
 ```ts
 windowsMachinePullScript({ machineId: 'abc', guestPath: 'C:\\Temp\\out.bin' });
 ```
 */
export function windowsMachinePullScript({
  machineId,
  guestPath,
}: {
  readonly machineId: string;
  readonly guestPath: string;
},): string {
  return [
    '# mvm-windows-pull',
    '$ErrorActionPreference = \'Stop\'',
    ...windowsSessionOpenStatements({ machineId, },),
    `$mvmPath = ${powerShellSingleQuoted(guestPath,)}`,
    'try {',
    '  $mvmInfo = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock {',
    '    param($Path)',
    '    if (-not (Test-Path -LiteralPath $Path)) { return \'MISSING\' }',
    '    $h = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash',
    '    $s = (Get-Item -LiteralPath $Path).Length',
    '    return ($h + \' \' + $s)',
    '  }',
    '  if ($mvmInfo -eq \'MISSING\') { Write-Output \'GUEST_MISSING\'; exit 2 }',
    '  $mvmParts = ([string]$mvmInfo).Split(\' \')',
    '  Write-Output ("GUEST_SHA256 " + $mvmParts[0])',
    '  Write-Output ("GUEST_SIZE " + $mvmParts[1])',
    '  $mvmSize = [long]$mvmParts[1]',
    '  $mvmOffset = 0',
    '  while ($mvmOffset -lt $mvmSize) {',
    '    $mvmChunkText = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath, $mvmOffset, 18000 -ScriptBlock {',
    '      param($Path, $Offset, $Length)',
    '      $stream = New-Object System.IO.FileStream($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)',
    '      try {',
    '        $stream.Seek($Offset, [System.IO.SeekOrigin]::Begin) | Out-Null',
    '        $buffer = New-Object byte[] $Length',
    '        $read = $stream.Read($buffer, 0, $Length)',
    '        if ($read -le 0) { return \'\' }',
    '        if ($read -lt $Length) { $buffer = $buffer[0..($read - 1)] }',
    '        return [Convert]::ToBase64String($buffer)',
    '      } finally { $stream.Dispose() }',
    '    }',
    '    Write-Output ("DATA " + $mvmChunkText)',
    '    $mvmOffset += 18000',
    '  }',
    '} finally {',
    `  ${sessionCloseStatement()}`,
    '}',
    '',
  ]
    .join('\n',);
}

/**
 Reads the base64 chunks a pull script printed into bytes.

 @param stdout - host script output

 @returns concatenated base64 text

 @example
 ```ts
 dataLinesText('DATA aGk=\n'); // 'aGk='
 ```
 */
export function dataLinesText(stdout: string,): string {
  /**
   Pieces collected in output order.
   */
  const pieces: string[] = [];
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('DATA '))
      pieces.push(trimmed.slice('DATA '.length,),);
  }
  return pieces.join('',);
}

//endregion Files
