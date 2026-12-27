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
    '$mvmInPath = [System.IO.Path]::GetTempFileName()',
    '$mvmOutPath = [System.IO.Path]::GetTempFileName()',
    '$mvmErrPath = [System.IO.Path]::GetTempFileName()',
    'Set-Content -LiteralPath $mvmInPath -Value ($mvmPassword + "`n" + $mvmForwarded) -Encoding ASCII -NoNewline',
    '$mvmProc = Start-Process -FilePath \'powershell.exe\' -ArgumentList @(\'-NoProfile\', \'-NonInteractive\', \'-EncodedCommand\', $mvmInner) -RedirectStandardInput $mvmInPath -RedirectStandardOutput $mvmOutPath -RedirectStandardError $mvmErrPath -PassThru -WindowStyle Hidden',
    '$null = $mvmProc.Handle',
    '$mvmProc.WaitForExit()',
    'if (Test-Path -LiteralPath $mvmOutPath) { $mvmOutText = [System.IO.File]::ReadAllText($mvmOutPath); if ($mvmOutText -ne \'\') { Write-Output $mvmOutText.TrimEnd() } }',
    'if (Test-Path -LiteralPath $mvmErrPath) { $mvmErrText = [System.IO.File]::ReadAllText($mvmErrPath); if ($mvmErrText -ne \'\') { Write-Output $mvmErrText.TrimEnd() } }',
    'Remove-Item -LiteralPath $mvmInPath, $mvmOutPath, $mvmErrPath -Force -ErrorAction SilentlyContinue',
    'if ($null -eq $mvmProc.ExitCode) { Write-Output \'Windows gave no exit code for the guest host script\'; exit 1 }',
    'exit $mvmProc.ExitCode',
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
export function windowsCredentialStatements({ machineId, }: { readonly machineId: string; },): readonly string[] {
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
export function windowsSessionOpenStatements({ machineId, }: { readonly machineId: string; },): readonly string[] {
  return [
    ...windowsCredentialStatements({ machineId, },),
    '$mvmSession = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop',
  ];
}

/**
 PowerShell statements closing the session when one stands.

 @returns PowerShell statements

 @example
 ```ts
 const close = sessionCloseStatement();
 ```
 */
export function sessionCloseStatement(): string {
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

 @param network - network mode the call named, when any; `none` leaves the machine without an adapter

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
  network,
  vcpus,
}: {
  readonly baseDiskPath: string;
  readonly computerName: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly memoryGiB: number;
  readonly network?: 'none' | 'user';
  readonly vcpus: number;
},): string {
  /**
   Memory size word PowerShell's Hyper-V cmdlets take.
   */
  const memory = `${String(memoryGiB,)}GB`;
  /**
   Switch argument when the machine keeps the Default Switch adapter, empty
   when the call asked for no network adapter.
   */
  const switchArgument = (network === 'none') ? '' : " -SwitchName 'Default Switch'";
  return [
    '# mvm-windows-machine-create',
    makerIdentityFirstActScript({ folder, },),
    '$ErrorActionPreference = \'Stop\'',
    `$mvmFolder = ${powerShellSingleQuoted(folder,)}`,
    `$mvmComputer = ${powerShellSingleQuoted(computerName,)}`,
    `New-VHD -Path ${powerShellSingleQuoted(diskPath,)} -Differencing -ParentPath ${powerShellSingleQuoted(baseDiskPath,)} | Out-Null`,
    `$mvmVm = New-VM -Name ${powerShellSingleQuoted(machineName,)} -MemoryStartupBytes ${memory} -Generation 2 -Path $mvmFolder -VHDPath ${powerShellSingleQuoted(diskPath,)}${switchArgument}`,
    ...((network === 'none') ? ['Remove-VMNetworkAdapter -VMName $mvmVm.Name'] : []),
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



//region Commands

/**
 Quotes one word for the command line Windows PowerShell 5.1 builds when it
 passes a native program's arguments.

 PowerShell 5.1 joins argument values with spaces and wraps a value in double
 quotes only when it holds whitespace, never escaping a quote or a backslash
 before the closing quote. The text built here is the value PowerShell must
 pass so the program reads the word unchanged: quotes are backslash-escaped,
 trailing backslashes doubled when PowerShell wraps the value, and an empty
 word becomes two quote characters so PowerShell does not drop it.

 @param word - one caller word

 @returns the value to hand PowerShell as the native program's argument

 @example
 ```ts
 windowsNativeArgumentText('a"b'); // 'a\\"b'
 ```
 */
export function windowsNativeArgumentText(word: string,): string {
  if (word === '')
    return '""';
  /**
   Whether PowerShell wraps this value in double quotes, which it does when
   the value holds whitespace.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- one whitespace test over one caller word, no parsing
  const wrapped = /\s/u.test(word,);
  /**
   Escaped text built so far.
   */
  let result = '';
  /**
   Backslashes seen since the last other character.
   */
  let backslashes = 0;
  for (const character of word) {
    if (character === '\\') {
      backslashes += 1;
      continue;
    }
    if (character === '"') {
      result += `${'\\'.repeat((backslashes * 2) + 1)  }"`;
      backslashes = 0;
      continue;
    }
    result += '\\'.repeat(backslashes) + character;
    backslashes = 0;
  }
  result += '\\'.repeat(wrapped ? (backslashes * 2) : backslashes);
  return result;
}

/**
 Builds the PowerShell script the caller's words become, matching the Windows
 machines on the other backends: one word is the whole line, several words are
 literal arguments to the first, a cmd command becomes `cmd.exe /c`, output is
 UTF-8, and an uncaught error prints on standard error and exits 1.

 When the first word names a native program, its arguments are handed to
 PowerShell as text the program reads unchanged, including double quotes,
 trailing backslashes and empty words; a PowerShell command or function gets
 the words themselves.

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
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- anchored parse of one caller command line naming cmd; the input is one line of words
  const cmdMatch = /^cmd(?:\.exe)?\s+(?:\/[ck]\s+)?(?<rest>.*)$/isu.exec(line,);
  /**
   Body PowerShell runs.
   */
  const body = (rest.length === 0)
    ? ((cmdMatch === null)
      ? line
      : `& 'cmd.exe' '/c' ${powerShellSingleQuoted((cmdMatch.groups
        ?.rest
        ?? ''),)}`)
    : [
      `$mvmCommandName = ${powerShellSingleQuoted(only,)}`,
      `$mvmArguments = @(${rest.map(function quoted(word,) {
        return powerShellSingleQuoted(word,);
      },)
        .join(', ')})`,
      `$mvmNativeArguments = @(${rest.map(function nativeQuoted(word,) {
        return powerShellSingleQuoted(windowsNativeArgumentText(word,),);
      },)
        .join(', ')})`,
      '$mvmCommand = Get-Command -Name $mvmCommandName -ErrorAction Stop',
      'if ($mvmCommand.CommandType -eq \'Application\') { & $mvmCommand.Path @mvmNativeArguments } else { & $mvmCommandName @mvmArguments }',
    ]
      .join('\n',);
  return [
    '$ProgressPreference = \'SilentlyContinue\'',
    '$OutputEncoding = New-Object System.Text.UTF8Encoding($false)',
    '[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)',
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

//endregion Commands

export {
  dataLinesText,
  windowsMachinePullScript,
  windowsMachinePushScript,
} from './windows-machine-transfer-scripts.ts';
