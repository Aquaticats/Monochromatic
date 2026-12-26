/**
 Facts about a Windows machine made from the read-only Windows base under
 Hyper-V: the marker file its attempt folder carries, the unique computer name
 it takes, and the deadline its waiting pictures use.

 @module
 */

import { createHash, } from 'node:crypto';

//region Constants

/**
 File inside a Windows machine's attempt folder that tells a Windows machine
 from a Linux one and keeps the computer name and credentials path mvm chose.
 */
export const WINDOWS_MACHINE_MARKER_FILE: string = 'windows-machine.json';

/**
 Picture file a Windows machine's stall timeout saves inside its attempt folder
 on the host.
 */
export const WINDOWS_MACHINE_PICTURE_FILE: string = 'windows-stall.png';

/**
 Longest lowercase computer name Windows takes without NetBIOS trouble.
 */
const COMPUTER_NAME_MAX_LENGTH = 15;

/**
 Prefix every Windows machine computer name carries, so a person sees mvm's
 machine on the network.
 */
const COMPUTER_NAME_PREFIX = 'mvm-';

/**
 Characters kept in the readable part of a computer name.
 */
const NAME_ALPHABET = 'abcdefghijklmnopqrstuvwxyz0123456789-';

/**
 Characters of the hash suffix that keep long names distinct.
 */
const HASH_SUFFIX_LENGTH = 4;

//endregion Constants

//region Computer names

/**
 Makes the network computer name of one Windows machine: `mvm-` plus the
 machine's own name when it fits Windows' 15-character limit, and otherwise a
 shortened readable part with a hash of the full name, so two machines of one
 base never share a name.

 @param name - mvm machine name

 @returns unique Windows computer name, at most 15 characters

 @example
 ```ts
 windowsMachineComputerName('win-1'); // 'mvm-win-1'
 ```
 */
export function windowsMachineComputerName(name: string,): string {
  /**
   Readable part of the name, lowered and stripped to characters Windows takes.
   */
  const readable = name.toLowerCase()
    .split('',)
    .map(function keep(character,) {
      return NAME_ALPHABET.includes(character,) ? character : '-';
    },)
    .join('',)
    .replace(/^-+|-+$/g, '');
  /**
   Plain name when it fits.
   */
  const plain = `${COMPUTER_NAME_PREFIX}${readable === '' ? 'machine' : readable}`;
  if (plain.length <= COMPUTER_NAME_MAX_LENGTH)
    return plain;
  /**
   Hash of the whole mvm name.
   */
  const digest = createHash('sha256',)
    .update(name,)
    .digest('hex',)
    .slice(
      0,
      HASH_SUFFIX_LENGTH,
    );
  /**
   Readable head left after the prefix, hyphen and hash.
   */
  const room = COMPUTER_NAME_MAX_LENGTH
    - COMPUTER_NAME_PREFIX.length
    - 1
    - HASH_SUFFIX_LENGTH;
  /**
   Shortened readable part without a trailing hyphen.
   */
  const head = readable.slice(
    0,
    room,
  )
    .replace(/-+$/g, '') || 'm';
  return `${COMPUTER_NAME_PREFIX}${head}-${digest}`;
}

//endregion Computer names

//region Marker

/**
 What a Windows machine's attempt marker holds.

 @example
 ```ts
 const marker: WindowsMachineMarker = { computerName: 'mvm-win-1', credentialsPath: 'C:\\b\\windows-credentials.json' };
 ```
 */
export type WindowsMachineMarker = {
  readonly computerName: string;
  readonly credentialsPath: string;
};

/**
 Builds the marker text of one Windows machine's attempt folder.

 @param computerName - unique computer name the machine takes

 @param credentialsPath - base credentials file on the Windows computer

 @returns marker object

 @example
 ```ts
 windowsMachineMarker({ computerName: 'mvm-win-1', credentialsPath: 'C:\\b\\c.json' });
 ```
 */
export function windowsMachineMarker({
  computerName,
  credentialsPath,
}: {
  readonly computerName: string;
  readonly credentialsPath: string;
},): WindowsMachineMarker {
  return {
    computerName,
    credentialsPath,
  };
}

/**
 Unique sentinel a marker parse answers when the text is not a marker.
 */
export const NOT_WINDOWS_MACHINE_MARKER: unique symbol = Symbol('the text is not a Windows machine marker holding a computer name and credentials path',);

/**
 Parses the text of a Windows machine's attempt marker.

 @param text - file content

 @returns the marker, or the sentinel when the text is not one

 @example
 ```ts
 parseWindowsMachineMarker('{"computerName":"mvm-win-1","credentialsPath":"C:\\\\b\\\\c.json"}');
 ```
 */
export function parseWindowsMachineMarker(text: string,): WindowsMachineMarker | typeof NOT_WINDOWS_MACHINE_MARKER {
  /**
   Parsed text, or undefined when it is not JSON.
   */
  let parsed: unknown;
  try {
    parsed = JSON.parse(text,);
  }
  catch {
    return NOT_WINDOWS_MACHINE_MARKER;
  }
  if (((typeof parsed) !== 'object') || (parsed === null))
    return NOT_WINDOWS_MACHINE_MARKER;
  if ((!('computerName' in parsed)) || ((typeof parsed.computerName) !== 'string')
    || (parsed.computerName === ''))
    return NOT_WINDOWS_MACHINE_MARKER;
  if ((!('credentialsPath' in parsed)) || ((typeof parsed.credentialsPath) !== 'string')
    || (parsed.credentialsPath === ''))
    return NOT_WINDOWS_MACHINE_MARKER;
  return {
    computerName: parsed.computerName,
    credentialsPath: parsed.credentialsPath,
  };
}

//endregion Marker

//region Parsing command output

/**
 Reads the exit code, standard output and standard error a Windows exec script
 printed as marker lines with base64 streams.

 @param stdout - host script output

 @returns exit code and both streams as bytes, or undefined when a line is absent

 @example
 ```ts
 parseWindowsExecResult('MVM_EXIT 7\nMVM_OUT aGkK\nMVM_ERR ZXI=\n');
 ```
 */
export function parseWindowsExecResult(stdout: string,): {
  readonly exitCode: number;
  readonly stderr: Buffer;
  readonly stdout: Buffer;
} | undefined {
  /**
   Exit code found, undefined until its line stands.
   */
  let exitCode: number | undefined;
  /**
   Base64 standard output found so far.
   */
  let out = '';
  /**
   Base64 standard error found so far.
   */
  let err = '';
  for (const line of stdout.split('\n',)) {
    /**
     Line without its carriage return.
     */
    const clean = line.endsWith('\r',) ? line.slice(0, -1,) : line;
    if (clean.startsWith('MVM_EXIT ',)) {
      /**
       Number after the marker.
       */
      const parsed = Number(clean.slice('MVM_EXIT '.length,)
        .trim(),);
      if (Number.isInteger(parsed,))
        exitCode = parsed;
    }
    else if (clean.startsWith('MVM_OUT '))
      out += clean.slice('MVM_OUT '.length,)
        .trim();
    else if (clean.startsWith('MVM_ERR '))
      err += clean.slice('MVM_ERR '.length,)
        .trim();
  }
  if (exitCode === undefined)
    return undefined;
  return {
    exitCode,
    stderr: Buffer.from(
      err,
      'base64',
    ),
    stdout: Buffer.from(
      out,
      'base64',
    ),
  };
}

/**
 Reads the guest SHA-256 hash and byte count a file transfer script printed.

 @param stdout - host script output

 @returns hash and size, or undefined when either line is absent

 @example
 ```ts
 parseWindowsGuestFileFacts('GUEST_SHA256 AB12\nGUEST_SIZE 3\n');
 ```
 */
export function parseWindowsGuestFileFacts(stdout: string,): {
  readonly sha256: string;
  readonly size: number;
} | undefined {
  /**
   Hash found, empty until its line stands.
   */
  let sha256 = '';
  /**
   Size found, undefined until its line stands.
   */
  let size: number | undefined;
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('GUEST_SHA256 '))
      sha256 = trimmed.slice('GUEST_SHA256 '.length,)
        .trim()
        .toLowerCase();
    else if (trimmed.startsWith('GUEST_SIZE ')) {
      /**
       Parsed byte count.
       */
      const parsed = Number(trimmed.slice('GUEST_SIZE '.length,)
        .trim(),);
      if (Number.isInteger(parsed,) && (parsed >= 0))
        size = parsed;
    }
  }
  if ((sha256 === '') || (size === undefined))
    return undefined;
  return {
    sha256,
    size,
  };
}

/**
 Reads the picture path or failure reason a Windows wait script printed.

 @param stdout - host script output

 @returns picture path and failure reason, each absent when its line is absent

 @example
 ```ts
 parseWindowsPictureLines('PICTURE C:\\a\\windows-stall.png\n');
 ```
 */
export function parseWindowsPictureLines(stdout: string,): {
  readonly picturePath?: string;
  readonly pictureFailed?: string;
} {
  /**
   Picture path found, when any.
   */
  let picturePath: string | undefined;
  /**
   Failure reason found, when any.
   */
  let pictureFailed: string | undefined;
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('PICTURE '))
      picturePath = trimmed.slice('PICTURE '.length,)
        .trim();
    else if (trimmed.startsWith('PICTURE_FAILED '))
      pictureFailed = trimmed.slice('PICTURE_FAILED '.length,)
        .trim();
  }
  return {
    ...((picturePath === undefined) ? {} : { picturePath, }),
    ...((pictureFailed === undefined) ? {} : { pictureFailed, }),
  };
}

//endregion Parsing command output
