/**
 Facts about the read-only Hyper-V base disk on a host: its name and renewal
 age, where it and its records lie under mvm's folder, and how its records
 parse.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Index after the date part of an ISO timestamp.
 */
const ISO_DATE_END = 11;

/**
 Index after the clock part of an ISO timestamp.
 */
const ISO_CLOCK_END = 19;

//region Constants

/**
 Folder under mvm's own folder on the host that holds the base disks and their
 records.
 */
export const HYPERV_BASE_FOLDER_NAME = 'base';

/**
 File name prefix of the Ubuntu 26.04 amd64 base disk.
 */
export const HYPERV_BASE_FILE_PREFIX = 'ubuntu-26.04-amd64';

/**
 Suffix of a base disk file.
 */
export const HYPERV_BASE_FILE_SUFFIX = '.vhdx';

/**
 Name of the record file a maker writes before it uploads anything and removes
 once its base stands, so a later caller can name and clear a maker that died.
 */
export const HYPERV_BASE_MAKING_FILE = 'making.json';

/**
 Days a Windows base may stand before a call renews it, the owner's decision
 recorded in `doc/planning/mvm-on-the-windows-computer-and-the-mac.md`: a create
 renews one older than 30 days.
 */
export const HYPERV_BASE_MAX_AGE_DAYS = 30;

/**
 Hours a Linux base may stand before a run makes it anew, the owner's decision
 of 2026-12-23: stored images are made anew after a day so they never get stale.
 */
export const HYPERV_BASE_LIFETIME_HOURS = 24;

/**
 Milliseconds in one day.
 */
export const MILLISECONDS_PER_DAY = 86_400_000;

/**
 Milliseconds in one second.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 Environment variable naming the cloud image address instead of Canonical's
 published one, for tests and throwaway mirrors.
 */
export const HYPERV_BASE_IMAGE_URL_ENV = 'MVM_HYPERV_BASE_IMAGE_URL';

/**
 Environment variable naming the command that runs `scp`, as a JSON array of
 non-empty strings, for tests.
 */
export const HOST_SCP_COMMAND_ENV = 'MVM_HOST_SCP_COMMAND';

//endregion Constants

//region Types

/**
 Record written beside a finished base disk, naming its checksum and size as
 the host's file was checked.
 */
export type HyperVBaseRecord = {
  readonly fileName: string;
  readonly madeAt: string;
  readonly sha256: string;
  readonly size: number;
  /**
   Recipe digest of the dev tools baked in, absent on a plain base.
   */
  readonly digest?: string;
  /**
   Digest of the Ubuntu cloud image a plain base was made from, when known.
   */
  readonly sourceDigest?: string;
};

/**
 Record a maker writes before uploading, so a later caller names the half-made
 base and clears it. A Windows maker also names every path its attempt may
 leave mounted or open, so the next making clears exactly those and nothing
 else.
 */
export type HyperVBaseMaking = {
  readonly fileName: string;
  readonly startedAt: string;
  readonly answerPath?: string;
  readonly diskPath?: string;
  readonly efiFolder?: string;
  readonly isoPath?: string;
  readonly machineFolder?: string;
  readonly windowsFolder?: string;
  readonly workFolder?: string;
};

/**
 One base disk found in mvm's base folder and what its record says.
 */
export type FoundBase = {
  readonly fileName: string;
  readonly path: string;
  readonly recordPath: string;
  readonly record?: HyperVBaseRecord;
  readonly size?: number;
};

/**
 Unique sentinel a parse answers when the record text is not a base record.
 */
export const NOT_HYPERV_BASE_RECORD: unique symbol = Symbol('the base record text held no filename, parseable madeAt, sha256 and positive whole size',);

/**
 Unique sentinel a parse answers when the making record text is not one.
 */
export const NOT_BASE_MAKING_RECORD: unique symbol = Symbol('the making record text held no filename and startedAt',);

//endregion Types

//region Paths

/**
 Joins parts onto the host's root folder. A root written with forward slashes
 (the stand-in of the tests on a POSIX filesystem) keeps forward slashes.

 @param parts - trailing path parts

 @param root - host root folder

 @returns the joined path

 @example
 ```ts
 hostPath({ parts: ['base', 'ubuntu-26.04-amd64.vhdx'], root: 'C:\\ProgramData\\mvm' });
 // 'C:\\ProgramData\\mvm\\base\\ubuntu-26.04-amd64.vhdx'
 ```
 */
export function hostPath({
  parts,
  root,
}: {
  readonly parts: readonly string[];
  readonly root: string;
},): string {
  /**
   Separator the root's own spelling asks for.
   */
  const separator = root.includes('/',) ? '/' : '\\';
  /**
   Length of the root without trailing separators.
   */
  const trimmedLength = (function withoutTrailing(): number {
    for (let end = root.length; end > 1; end -= 1) {
      /**
       Character just before the candidate end.
       */
      const character = root.charAt(end - 1,);
      if ((character !== '/') && (character !== '\\'))
        return end;
    }
    return root.length;
  })();
  /**
   Root without trailing separators.
   */
  const trimmed = root.slice(
    0,
    trimmedLength,
  );
  return [
    trimmed,
    ...parts,
  ].join(separator,);
}

/**
 Folder holding the Hyper-V bases and their records on a host.

 @param root - host root folder

 @returns base folder path

 @example
 ```ts
 baseFolderOf('C:\\ProgramData\\mvm'); // 'C:\\ProgramData\\mvm\\base'
 ```
 */
export function baseFolderOf(root: string,): string {
  return hostPath({
    parts: [HYPERV_BASE_FOLDER_NAME,],
    root,
  },);
}

/**
 Record path of one base disk file.

 @param file - base disk path

 @returns record path

 @example
 ```ts
 recordPathOf('C:\\ProgramData\\mvm\\base\\ubuntu-26.04-amd64.vhdx');
 // 'C:\\ProgramData\\mvm\\base\\ubuntu-26.04-amd64.vhdx.json'
 ```
 */
export function recordPathOf(file: string,): string {
  return `${file}.json`;
}

/**
 Path of the making record inside the base folder.

 @param folder - base folder path

 @returns making record path

 @example
 ```ts
 makingPathOf('C:\\ProgramData\\mvm\\base');
 // 'C:\\ProgramData\\mvm\\base\\making.json'
 ```
 */
export function makingPathOf(folder: string,): string {
  return hostPath({
    parts: [HYPERV_BASE_MAKING_FILE,],
    root: folder,
  },);
}

/**
 File name of a base made at one moment, from the UTC time to the second.

 @param madeAt - moment the base is made

 @param digest - recipe digest the dev tools carry, absent on a plain base

 @returns file name

 @example
 ```ts
 baseFileNameAt({ madeAt: new Date('2026-01-02T03:04:05.000Z') });
 // 'ubuntu-26.04-amd64-20260102T030405Z.vhdx'
 ```
 */
export function baseFileNameAt({
  digest,
  madeAt,
}: {
  readonly madeAt: Date;
  readonly digest?: string;
},): string {
  /**
   ISO 8601 text of the moment.
   */
  const iso = madeAt.toISOString();
  /**
   Date part without hyphens.
   */
  const day = iso.slice(
    0,
    10,
  )
    .replaceAll(
    '-',
    '',
    );
  /**
   Time part without colons.
   */
  const clock = iso.slice(
    ISO_DATE_END,
    ISO_CLOCK_END,
  )
    .replaceAll(
    ':',
    '',
    );
  /**
   Digest part of the name, empty on a plain base.
   */
  /**
   Characters of a recipe digest the base file name keeps.
   */
  const DIGEST_NAME_LENGTH = 12;
  /**
   Digest part of the name, empty on a plain base.
   */
  const digestPart = ((digest === undefined) || (digest === ''))
    ? ''
    : `-${digest.slice(
      0,
      DIGEST_NAME_LENGTH,
    )}`;
  return `${HYPERV_BASE_FILE_PREFIX}-${day}T${clock}Z${digestPart}${HYPERV_BASE_FILE_SUFFIX}`;
}

//endregion Paths

//region Parsing

/**
 Parses a base's record text.

 @param text - record file text

 @returns the record, or {@link NOT_HYPERV_BASE_RECORD} when the text is not one

 @example
 ```ts
 parseHyperVBaseRecord('{"fileName":"a.vhdx","madeAt":"2026-12-25T22:00:00.000Z","sha256":"abc","size":12}');
 ```
 */
export function parseHyperVBaseRecord(text: string,): HyperVBaseRecord | typeof NOT_HYPERV_BASE_RECORD {
  /**
   Parsed value, or the sentinel when the text is not JSON.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      tagged({
        tag: parseHyperVBaseRecord.name,
        l,
      },)
        .warn(`the Hyper-V base record is damaged: ${caughtValueText(error,)}`,);
      return NOT_HYPERV_BASE_RECORD;
    }
  })();
  if (((typeof parsed) !== 'object') || (parsed === null))
    return NOT_HYPERV_BASE_RECORD;
  if ((!('fileName' in parsed)) || ((typeof parsed.fileName) !== 'string'))
    return NOT_HYPERV_BASE_RECORD;
  if ((!('madeAt' in parsed)) || ((typeof parsed.madeAt) !== 'string'))
    return NOT_HYPERV_BASE_RECORD;
  if (Number.isNaN(Date.parse(parsed.madeAt,)))
    return NOT_HYPERV_BASE_RECORD;
  if ((!('sha256' in parsed)) || ((typeof parsed.sha256) !== 'string'))
    return NOT_HYPERV_BASE_RECORD;
  if ((!('size' in parsed)) || ((typeof parsed.size) !== 'number')
    || (!Number.isInteger(parsed.size,))
    || (parsed.size === 0))
    return NOT_HYPERV_BASE_RECORD;
  if (('digest' in parsed) && ((typeof parsed.digest) !== 'string'))
    return NOT_HYPERV_BASE_RECORD;
  if (('sourceDigest' in parsed) && ((typeof parsed.sourceDigest) !== 'string'))
    return NOT_HYPERV_BASE_RECORD;
  /**
   Recipe digest the record names, when it is non-empty text.
   */
  const digest = (('digest' in parsed)
    && ((typeof parsed.digest) === 'string')
    && (parsed.digest !== ''))
    ? parsed.digest
    : undefined;
  /**
   Cloud image digest the record names, when it is non-empty text.
   */
  const sourceDigest = (('sourceDigest' in parsed)
    && ((typeof parsed.sourceDigest) === 'string')
    && (parsed.sourceDigest !== ''))
    ? parsed.sourceDigest
    : undefined;
  return {
    fileName: parsed.fileName,
    madeAt: parsed.madeAt,
    sha256: parsed.sha256,
    size: parsed.size,
    ...((digest === undefined) ? {} : { digest, }),
    ...((sourceDigest === undefined) ? {} : { sourceDigest, }),
  };
}

/**
 Parses the making record text a maker writes before uploading.

 @param text - record file text

 @returns the record, or {@link NOT_BASE_MAKING_RECORD} when the text is not one

 @example
 ```ts
 parseMakingRecord('{"fileName":"a.vhdx","startedAt":"2026-12-25T22:00:00.000Z"}');
 ```
 */
export function parseMakingRecord(text: string,): HyperVBaseMaking | typeof NOT_BASE_MAKING_RECORD {
  /**
   Parsed value, or the sentinel when the text is not JSON.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      tagged({
        tag: parseMakingRecord.name,
        l,
      },)
        .warn(`the Hyper-V base making record is damaged: ${caughtValueText(error,)}`,);
      return NOT_BASE_MAKING_RECORD;
    }
  })();
  if (((typeof parsed) !== 'object') || (parsed === null))
    return NOT_BASE_MAKING_RECORD;
  if ((!('fileName' in parsed)) || ((typeof parsed.fileName) !== 'string'))
    return NOT_BASE_MAKING_RECORD;
  if ((!('startedAt' in parsed)) || ((typeof parsed.startedAt) !== 'string'))
    return NOT_BASE_MAKING_RECORD;
  /**
   Answer file path the record names, empty when absent or not text.
   */
  const answerPath = optionalMakingString({
    field: 'answerPath',
    parsed,
  },);
  /**
   Built disk path the record names, empty when absent or not text.
   */
  const diskPath = optionalMakingString({
    field: 'diskPath',
    parsed,
  },);
  /**
   EFI access folder the record names, empty when absent or not text.
   */
  const efiFolder = optionalMakingString({
    field: 'efiFolder',
    parsed,
  },);
  /**
   Evaluation ISO path the record names, empty when absent or not text.
   */
  const isoPath = optionalMakingString({
    field: 'isoPath',
    parsed,
  },);
  /**
   Temporary machine folder the record names, empty when absent or not text.
   */
  const machineFolder = optionalMakingString({
    field: 'machineFolder',
    parsed,
  },);
  /**
   Windows access folder the record names, empty when absent or not text.
   */
  const windowsFolder = optionalMakingString({
    field: 'windowsFolder',
    parsed,
  },);
  /**
   Work folder the record names, empty when absent or not text.
   */
  const workFolder = optionalMakingString({
    field: 'workFolder',
    parsed,
  },);
  return {
    fileName: parsed.fileName,
    startedAt: parsed.startedAt,
    ...(answerPath === '' ? {} : { answerPath, }),
    ...(diskPath === '' ? {} : { diskPath, }),
    ...(efiFolder === '' ? {} : { efiFolder, }),
    ...(isoPath === '' ? {} : { isoPath, }),
    ...(machineFolder === '' ? {} : { machineFolder, }),
    ...(windowsFolder === '' ? {} : { windowsFolder, }),
    ...(workFolder === '' ? {} : { workFolder, }),
  };
}

/**
 Reads one optional path field from a parsed making record.

 @param field - field name to read

 @param parsed - parsed JSON object

 @returns the path text, or empty text when absent or not text

 @example
 ```ts
 optionalMakingString({ field: 'workFolder', parsed: { workFolder: 'C:\\b\\w' } });
 ```
 */
function optionalMakingString({
  field,
  parsed,
}: {
  readonly field: keyof Omit<HyperVBaseMaking, 'fileName' | 'startedAt'>;
  readonly parsed: object;
},): string {
  if (!(field in parsed))
    return '';
  /**
   Value the record holds at that field.
   */
  const value: unknown = Reflect.get(
    parsed,
    field,
  );
  return ((typeof value) === 'string') ? value : '';
}

/**
 Splits the inspect script's output into its header word and any JSON text
 after the length line.

 @param stdout - script output

 @returns header word and remaining text

 @example
 ```ts
 inspectPartsOf('BASE 4096\n{"fileName":"ubuntu-26.04-amd64.vhdx"}');
 // { header: 'BASE 4096', rest: '{"fileName":"ubuntu-26.04-amd64.vhdx"}' }
 ```
 */
export function inspectPartsOf(stdout: string,): {
  readonly header: string;
  readonly rest: string;
} {
  /**
   First newline separating the header line from the record text.
   */
  const newline = stdout.indexOf('\n',);
  if (newline === (-1)) {
    return {
      header: stdout.trim(),
      rest: '',
    };
  }
  return {
    header: stdout.slice(
      0,
      newline,
    )
      .trim(),
    rest: stdout.slice(newline + 1,),
  };
}

//endregion Parsing
