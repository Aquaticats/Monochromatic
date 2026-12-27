/**
 Facts about the read-only Windows base disk on a Hyper-V host: its file name
 prefix, the kept evaluation ISO it is installed from, the password made for
 each base, and the rules of Microsoft's 180-day evaluation clock.

 @module
 */

import { randomInt, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { HYPERV_BASE_MAX_AGE_DAYS, } from './base-image-facts.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 File name prefix of the Windows Server 2025 Standard Evaluation base disk.
 */
export const HYPERV_WINDOWS_BASE_FILE_PREFIX: string = 'windows-server-2025-eval';

/**
 File name of the evaluation ISO kept on the host as the base's source, so a
 renewal downloads nothing again.
 */
export const HYPERV_WINDOWS_ISO_FILE_NAME: string = 'windows-server-2025-eval.iso';

/**
 File name of the making record the Windows dev-tools base bake writes beside
 the plain maker's, so a killed bake of the tools layer is cleared by its own
 paths and never hides the plain maker's record.
 */
export const HYPERV_WINDOWS_TOOLS_MAKING_FILE: string = 'making-tools.json';

/**
 Fixed name of the temporary machine that runs the Windows base's first start,
 always inside the base folder and removed once the base stands.
 */
export const HYPERV_WINDOWS_BASE_MACHINE_NAME: string = 'mvm-windows-base-machine';

/**
 WIM image index 1 of the evaluation ISO: Server Core, the edition the
 evidence page installed and found PowerShell Direct in.
 */
export const HYPERV_WINDOWS_BASE_IMAGE_INDEX: number = 1;

/**
 Name of the file inside the base folder that keeps the base's own password,
 readable by the account that runs mvm alone.
 */
export const HYPERV_WINDOWS_CREDENTIALS_FILE_NAME: string = 'windows-credentials.json';

/**
 Local user the base answers PowerShell Direct as.
 */
export const HYPERV_WINDOWS_GUEST_USER: string = 'Administrator';

/**
 Days Microsoft's evaluation edition works before it shuts itself down every
 hour, quoted from the evidence page: a copy inherits the clock.
 */
export const HYPERV_WINDOWS_EVALUATION_DAYS: number = 180;

/**
 Days a Windows base may stand before a create renews it, the design's decision
 in `doc/planning/mvm-on-the-windows-computer-and-the-mac.md`.
 */
export const HYPERV_WINDOWS_BASE_MAX_AGE_DAYS: number = HYPERV_BASE_MAX_AGE_DAYS;

/**
 Milliseconds in one day.
 */
export const MS_PER_DAY: number = 86_400_000;

/**
 Characters a made password draws from: letters, digits, hyphen and underscore.
 None needs XML escaping or PowerShell quoting.
 */
const PASSWORD_ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

/**
 Length of a made password, well over Windows' own minimum.
 */
const PASSWORD_LENGTH = 24;

/**
 Index after the date part of an ISO timestamp.
 */
const ISO_DAY_END = 10;

/**
 Index after the day separator in an ISO timestamp.
 */
const ISO_CLOCK_START = 11;

/**
 Index after the clock part of an ISO timestamp.
 */
const ISO_CLOCK_END = 19;

/**
 Hexadecimal characters a base file name keeps of a recipe digest.
 */
const BASE_NAME_DIGEST_HEX_LENGTH = 12;

//endregion Constants

//region Names

/**
 File name of the Windows base made at one moment, carrying a recipe digest
 when the base holds the repository's dev tools.

 @param madeAt - moment the base is made

 @param digest - recipe digest of the dev tools baked in, absent on a plain base

 @returns base file name

 @example
 ```ts
 baseFileNameAtWindows({ madeAt: new Date('2026-01-02T03:04:05.000Z') });
 // 'windows-server-2025-eval-20260102T030405Z.vhdx'
 ```
 */
export function baseFileNameAtWindows({
  madeAt,
  digest,
}: {
  readonly madeAt: Date;
  readonly digest?: string;
},): string {
  /**
   ISO text of the moment.
   */
  const iso = madeAt.toISOString();
  /**
   Date without hyphens.
   */
  const day = iso.slice(
    0,
    ISO_DAY_END,
  )
    .replaceAll(
    '-',
    '',
    );
  /**
   Clock without colons.
   */
  const clock = iso.slice(
    ISO_CLOCK_START,
    ISO_CLOCK_END,
  )
    .replaceAll(
    ':',
    '',
    );
  return `${HYPERV_WINDOWS_BASE_FILE_PREFIX}-${day}T${clock}Z${
    digest === undefined ? '' : `-${digest.slice(
      0,
      BASE_NAME_DIGEST_HEX_LENGTH,
    )}`
  }.vhdx`;
}

/**
 Path of the evaluation ISO kept on the host.

 @param baseFolder - base folder on the host

 @returns ISO path

 @example
 ```ts
 windowsIsoPathOf('C:\\ProgramData\\mvm\\base');
 // 'C:\\ProgramData\\mvm\\base\\windows-server-2025-eval.iso'
 ```
 */
export function windowsIsoPathOf(baseFolder: string,): string {
  /**
   Separator the folder's own spelling asks for.
   */
  const separator = baseFolder.includes('/',) ? '/' : '\\';
  return `${baseFolder}${separator}${HYPERV_WINDOWS_ISO_FILE_NAME}`;
}

/**
 Path of the making record of one Windows dev-tools base bake inside the base
 folder.

 @param baseFolder - base folder on the host

 @returns making record path

 @example
 ```ts
 windowsToolsMakingPathOf('C:\\ProgramData\\mvm\\base');
 // 'C:\\ProgramData\\mvm\\base\\making-tools.json'
 ```
 */
export function windowsToolsMakingPathOf(baseFolder: string,): string {
  /**
   Separator the folder's own spelling asks for.
   */
  const separator = baseFolder.includes('/',) ? '/' : '\\';
  return `${baseFolder}${separator}${HYPERV_WINDOWS_TOOLS_MAKING_FILE}`;
}

/**
 Path of the credentials file in the base folder.

 @param baseFolder - base folder on the host

 @returns credentials path

 @example
 ```ts
 windowsCredentialsPathOf('C:\\ProgramData\\mvm\\base');
 // 'C:\\ProgramData\\mvm\\base\\windows-credentials.json'
 ```
 */
export function windowsCredentialsPathOf(baseFolder: string,): string {
  /**
   Separator the folder's own spelling asks for.
   */
  const separator = baseFolder.includes('/',) ? '/' : '\\';
  return `${baseFolder}${separator}${HYPERV_WINDOWS_CREDENTIALS_FILE_NAME}`;
}

//endregion Names

//region Evaluation clock

/**
 Whether a Windows base older than the renewal age must be replaced.

 @param now - moment judged at

 @param madeAt - moment the base was made

 @returns whether the base is older than the renewal age

 @example
 ```ts
 windowsBaseNeedsRenewal({ madeAt: 0, now: 31 * MS_PER_DAY }); // true
 ```
 */
export function windowsBaseNeedsRenewal({
  madeAt,
  now,
}: {
  readonly madeAt: number;
  readonly now: number;
},): boolean {
  return (now - madeAt) > (HYPERV_WINDOWS_BASE_MAX_AGE_DAYS * MS_PER_DAY);
}

/**
 Refuses a Windows base whose 180-day evaluation clock has run out, answering
 the sentence to throw, or the empty text when the base may still be copied.

 @param now - moment judged at

 @param madeAt - moment the base was made

 @returns refusal sentence, empty when the base is still good

 @example
 ```ts
 windowsBaseRanOut({ madeAt: 0, now: 181 * MS_PER_DAY }); // 'the Windows evaluation base ...'
 ```
 */
export function windowsBaseRanOut({
  madeAt,
  now,
}: {
  readonly madeAt: number;
  readonly now: number;
},): string {
  if ((now - madeAt) <= (HYPERV_WINDOWS_EVALUATION_DAYS * MS_PER_DAY))
    return '';
  return `the Windows evaluation base made at ${new Date(madeAt,)
    .toISOString()} has run out: Microsoft's evaluation edition works for ${String(HYPERV_WINDOWS_EVALUATION_DAYS,)} days and a copy inherits that clock, so mvm refuses it and a create renews the base first`;
}

//endregion Evaluation clock

//region Passwords

/**
 Makes one password for a Windows base: letters of both cases, digits and one
 hyphen or underscore, 24 characters long. Never logged or placed on a command
 line; it travels to the host on standard input only.

 @returns made password

 @example
 ```ts
 const password = makeWindowsBasePassword();
 ```
 */
export function makeWindowsBasePassword(): string {
  /**
   Classes Windows' complexity rule asks for: the first characters take one
   each, so none can be missing and none can overwrite another.
   */
  const required = [
    'ABCDEFGHIJKLMNOPQRSTUVWXYZ',
    'abcdefghijklmnopqrstuvwxyz',
    '0123456789',
    '-_',
  ];
  /**
   Characters chosen so far, each in a box so the shuffle reads strings only.
   */
  const chosen: { character: string; }[] = [];
  for (let index = 0; index < PASSWORD_LENGTH; index += 1) {
    /**
     Characters this position draws from: a class of its own, then any.
     */
    const group = required.at(index,) ?? PASSWORD_ALPHABET;
    chosen.push({
      character: group.charAt(randomInt(group.length,),),
    },);
  }
  for (let index = PASSWORD_LENGTH - 1; index > 0; index -= 1) {
    /**
     Partner position to swap with.
     */
    const partner = randomInt(index + 1,);
    /**
     Box at the current position.
     */
    const left = chosen.at(index,);
    /**
     Box at the partner position.
     */
    const right = chosen.at(partner,);
    if ((left === undefined) || (right === undefined))
      throw new Error('a password shuffle index fell outside its array',);
    /**
     Character held aside while the two swap.
     */
    const swap = left.character;
    left.character = right.character;
    right.character = swap;
  }
  return chosen.map(function characterOf(box: { readonly character: string; },) {
    return box.character;
  },)
    .join('',);
}

//endregion Passwords

//region Parsing credentials

/**
 Parses the credentials file text kept in the base folder.

 @param text - file content

 @returns the base password, or empty text when the file is not one

 @example
 ```ts
 parseWindowsCredentials('{"password":"abc"}'); // 'abc'
 ```
 */
export function parseWindowsCredentials(text: string,): string {
  /**
   Parsed value, or undefined when the text is not JSON.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      tagged({
        tag: parseWindowsCredentials.name,
        l,
      },)
        .debug(`the credentials file does not parse: ${caughtValueText(error,)}`,);
      return undefined;
    }
  })();
  if (((typeof parsed) !== 'object') || (parsed === null))
    return '';
  if ((!('password' in parsed)) || ((typeof parsed.password) !== 'string'))
    return '';
  return parsed.password;
}

//endregion Parsing credentials
