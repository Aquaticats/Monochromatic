/**
 The maker's own identity on the Windows host: its process number and start
 time, written into the attempt's folder as the maker script's first act.

 No maker process exists when the note is written, so the note names only the
 folder; clean-up reads the identity there, ends that maker process or waits
 until it is gone, and only then looks for what the attempt left on the
 machine.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 File inside the attempt's folder holding the maker's process number and start
 time.
 */
export const MAKER_IDENTITY_FILE = 'maker.json';

//endregion Constants

//region Types

/**
 The maker process number and start time a maker script wrote into the attempt
 folder.
 */
export type MakerIdentity = {
  readonly pid: number;
  readonly startTime: string;
};

/**
 Unique sentinel a parse answers when the text is not a maker identity.
 */
export const NOT_MAKER_IDENTITY: unique symbol = Symbol('the text is not json holding a positive whole pid and a non-empty start time',);

//endregion Types

//region Paths

/**
 Path of the maker identity file inside one attempt folder on the Windows host.

 @param folder - attempt folder on the host

 @returns file path

 @example
 ```ts
 makerIdentityPath('C:\\ProgramData\\mvm\\m1-attempt'); // 'C:\\ProgramData\\mvm\\m1-attempt\\maker.json'
 ```
 */
export function makerIdentityPath(folder: string,): string {
  return `${folder}\\${MAKER_IDENTITY_FILE}`;
}

//endregion Paths

//region Parsing

/**
 Parses the maker identity file's text.

 @param text - file content

 @returns the identity, or undefined when the text is not one

 @example
 ```ts
 parseMakerIdentity('{"pid":42,"startTime":"2026-12-25T21:00:00.0000000Z"}');
 ```
 */
export function parseMakerIdentity(text: string,): MakerIdentity | typeof NOT_MAKER_IDENTITY {
  /**
   Parsed file value, or undefined when it is not JSON.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      tagged({
        tag: parseMakerIdentity.name,
        l,
      },)
        .warn(`the maker identity file is damaged: ${caughtValueText(error,)}`,);
      return NOT_MAKER_IDENTITY;
    }
  })();
  if (((typeof parsed) !== 'object') || (parsed === null)) {
    return NOT_MAKER_IDENTITY;
  }
  if ((!('pid' in parsed)) || ((typeof parsed.pid) !== 'number')) {
    return NOT_MAKER_IDENTITY;
  }
  if ((!Number.isInteger(parsed.pid,)) || (parsed.pid <= 0)) {
    return NOT_MAKER_IDENTITY;
  }
  if ((!('startTime' in parsed)) || ((typeof parsed.startTime) !== 'string')) {
    return NOT_MAKER_IDENTITY;
  }
  if (parsed.startTime === '') {
    return NOT_MAKER_IDENTITY;
  }
  return {
    pid: parsed.pid,
    startTime: parsed.startTime,
  };
}

//endregion Parsing

//region Process matching

/**
 Whether a running process is the maker that wrote the identity: the same
 process number, and the same start time, so a process number the system reused
 is not mistaken for the maker.

 @param identity - identity read from the attempt folder

 @param running - pid and start time of the process the host found

 @returns whether it is the same process

 @example
 ```ts
 isSameMakerProcess({ pid: 42, startTime: 't' }, { pid: 42, startTime: 't' }); // true
 ```
 */
export function isSameMakerProcess({
  identity,
  running,
}: {
  readonly identity: MakerIdentity;
  readonly running: MakerIdentity;
},): boolean {
  return (identity.pid === running.pid)
    && (identity.startTime === running.startTime);
}

//endregion Process matching

//region PowerShell quoting and scripts

/**
 Quotes text as one PowerShell single-quoted string.

 @param text - text to quote

 @returns the quoted string

 @example
 ```ts
 powerShellSingleQuoted('a b'); // "'a b'"
 ```
 */
export function powerShellSingleQuoted(text: string,): string {
  return `'${text.replaceAll(
    "'",
    "''",
  )}'`;
}

/**
 PowerShell that writes the running script's own process number and start time
 into the attempt folder, creating the folder first. The maker script starts
 with this, before anything touches Hyper-V, so clean-up can always name the
 maker process.

 @param folder - attempt folder on the host

 @returns PowerShell statements

 @example
 ```ts
 const prefix = makerIdentityFirstActScript({ folder: 'C:\\ProgramData\\mvm\\m1-a1' });
 ```
 */
export function makerIdentityFirstActScript({ folder, }: { readonly folder: string; },): string {
  /**
   Quoted attempt folder.
   */
  const quotedFolder = powerShellSingleQuoted(folder,);
  /**
   Quoted identity file path.
   */
  const quotedFile = powerShellSingleQuoted(makerIdentityPath(folder,),);
  return [
    `New-Item -ItemType Directory -Force -Path ${quotedFolder} | Out-Null`,
    `$mvmMaker = [ordered]@{ pid = $PID; startTime = (Get-Process -Id $PID).StartTime.ToUniversalTime().ToString('o') }`,
    `[System.IO.File]::WriteAllText(${quotedFile}, ($mvmMaker | ConvertTo-Json -Compress))`,
  ]
    .join('\n',);
}

/**
 PowerShell statements that end the maker process named by the identity file,
 or wait until it is gone, and print whether it is gone. A process number whose
 start time differs is not the maker and is left alone.

 @param folder - attempt folder on the host

 @param waitMilliseconds - longest wait for the process to end

 @returns PowerShell statements printing `MAKER_GONE` or `MAKER_LEFT`

 @example
 ```ts
 const end = endMakerProcessScript({ folder: 'C:\\ProgramData\\mvm\\m1-a1', waitMilliseconds: 10000 });
 ```
 */
export function endMakerProcessScript({
  folder,
  waitMilliseconds,
}: {
  readonly folder: string;
  readonly waitMilliseconds: number;
},): string {
  /**
   Quoted identity file path.
   */
  const quotedFile = powerShellSingleQuoted(makerIdentityPath(folder,),);
  return [
    `if (!(Test-Path -LiteralPath ${quotedFile})) { Write-Output 'MAKER_GONE'; exit 0 }`,
    `$mvmMaker = Get-Content -LiteralPath ${quotedFile} -Raw | ConvertFrom-Json`,
    `$mvmDeadline = (Get-Date).AddMilliseconds(${String(waitMilliseconds,)})`,
    'while ($true) {',
    '  $mvmProcess = Get-Process -Id $mvmMaker.pid -ErrorAction SilentlyContinue',
    '  if ($null -eq $mvmProcess) { break }',
    `  $mvmStart = $mvmProcess.StartTime.ToUniversalTime().ToString('o')`,
    '  if ($mvmStart -ne $mvmMaker.startTime) { break }',
    '  Stop-Process -Id $mvmMaker.pid -Force -ErrorAction SilentlyContinue',
    "  if ((Get-Date) -ge $mvmDeadline) { Write-Output 'MAKER_LEFT'; exit 0 }",
    '  Start-Sleep -Milliseconds 200',
    '}',
    `Write-Output 'MAKER_GONE'`,
  ]
    .join('\n',);
}

//endregion PowerShell quoting and scripts
