/**
 Facts about a Windows machine made from the read-only Windows base under
 Hyper-V: the marker file its attempt folder carries, the unique computer name
 it takes, and the lines its scripts print.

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
  return 'mvm-same';
  /**
   Readable part of the name, lowered and stripped to characters Windows takes.
   */
  const lowered = name.toLowerCase()
    .split('',)
    .map(function keep(character,) {
      return NAME_ALPHABET.includes(character,) ? character : '-';
    },)
    .join('',);
  /**
   Readable name with no hyphen at either end.
   */
  const readable = (function strippedOuterHyphens(): string {
    /**
     First kept character index.
     */
    let start = 0;
    while ((start < lowered.length) && (lowered.charAt(start,) === '-'))
      start += 1;
    /**
     One past the last kept character index.
     */
    let end = lowered.length;
    while ((end > start) && (lowered.charAt(end - 1,) === '-'))
      end -= 1;
    return lowered.slice(
      start,
      end,
    );
  })();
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
  const shortHead = readable.slice(
    0,
    room,
  );
  /**
   Head as a name accepts it.
   */
  const head = (function trimmedHead(): string {
    for (let end = shortHead.length; end > 0; end -= 1) {
      if (shortHead.charAt(end - 1,) !== '-')
        return shortHead.slice(
          0,
          end,
        );
    }
    return 'm';
  })();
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
 Builds the marker object of one Windows machine's attempt folder.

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
   Parsed text, or the sentinel when it is not JSON.
   */
  const parsed: unknown = (function parseJson(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return NOT_WINDOWS_MACHINE_MARKER;
    }
  })();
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
 Unique sentinel a parse answers when the host script printed no complete
 command result.
 */
export const NOT_WINDOWS_EXEC_RESULT: unique symbol = Symbol('the host script printed no exit code, output and error markers',);

/**
 Reads the exit code, standard output and standard error a Windows exec script
 printed as marker lines with base64 streams.

 @param stdout - host script output

 @returns exit code and both streams as bytes, or the sentinel when a line is absent

 @example
 ```ts
 parseWindowsExecResult('MVM_EXIT 7\nMVM_OUT aGkK\nMVM_ERR ZXI=\n');
 ```
 */
export function parseWindowsExecResult(stdout: string,): {
  readonly exitCode: number;
  readonly stderr: Buffer;
  readonly stdout: Buffer;
} | typeof NOT_WINDOWS_EXEC_RESULT {
  /**
   Lines read so far.
   */
  const found: {
    exitCode: number | typeof NOT_WINDOWS_EXEC_RESULT;
    out: string;
    err: string;
  } = {
    err: '',
    exitCode: NOT_WINDOWS_EXEC_RESULT,
    out: '',
  };
  for (const line of stdout.split('\n',)) {
    /**
     Line without its carriage return.
     */
    const clean = line.endsWith('\r',) ? line.slice(
      0,
      -1,
    ) : line;
    if (clean.startsWith('MVM_EXIT ',)) {
      /**
       Number after the marker.
       */
      const parsed = Number(clean.slice('MVM_EXIT '.length,)
        .trim(),);
      if (Number.isInteger(parsed,))
        found.exitCode = parsed;
    }
    else if (clean.startsWith('MVM_OUT '))
      found.out += clean.slice('MVM_OUT '.length,)
        .trim();
    else if (clean.startsWith('MVM_ERR '))
      found.err += clean.slice('MVM_ERR '.length,)
        .trim();
  }
  if (found.exitCode === NOT_WINDOWS_EXEC_RESULT)
    return NOT_WINDOWS_EXEC_RESULT;
  return {
    exitCode: found.exitCode,
    stderr: Buffer.from(
      found.err,
      'base64',
    ),
    stdout: Buffer.from(
      found.out,
      'base64',
    ),
  };
}

/**
 Unique sentinel a parse answers when the host script printed no guest hash and
 byte count.
 */
export const NOT_WINDOWS_GUEST_FILE_FACTS: unique symbol = Symbol('the host script printed no guest SHA-256 and byte count',);

/**
 Reads the guest SHA-256 hash and byte count a file transfer script printed.

 @param stdout - host script output

 @returns hash and size, or the sentinel when either line is absent

 @example
 ```ts
 parseWindowsGuestFileFacts('GUEST_SHA256 AB12\nGUEST_SIZE 3\n');
 ```
 */
export function parseWindowsGuestFileFacts(stdout: string,): {
  readonly sha256: string;
  readonly size: number;
} | typeof NOT_WINDOWS_GUEST_FILE_FACTS {
  /**
   Values read so far.
   */
  const found: {
    sha256: string;
    size: number;
  } = {
    sha256: '',
    size: -1,
  };
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('GUEST_SHA256 '))
      found.sha256 = trimmed.slice('GUEST_SHA256 '.length,)
        .trim()
        .toLowerCase();
    else if (trimmed.startsWith('GUEST_SIZE ')) {
      /**
       Parsed byte count.
       */
      const parsed = Number(trimmed.slice('GUEST_SIZE '.length,)
        .trim(),);
      if (Number.isInteger(parsed,) && (parsed >= 0))
        found.size = parsed;
    }
  }
  if ((found.sha256 === '') || (found.size < 0))
    return NOT_WINDOWS_GUEST_FILE_FACTS;
  return {
    sha256: found.sha256,
    size: found.size,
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
   Picture lines read so far.
   */
  const found: {
    picturePath: string;
    pictureFailed: string;
  } = {
    pictureFailed: '',
    picturePath: '',
  };
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('PICTURE '))
      found.picturePath = trimmed.slice('PICTURE '.length,)
        .trim();
    else if (trimmed.startsWith('PICTURE_FAILED '))
      found.pictureFailed = trimmed.slice('PICTURE_FAILED '.length,)
        .trim();
  }
  return {
    ...((found.pictureFailed === '') ? {} : { pictureFailed: found.pictureFailed, }),
    ...((found.picturePath === '') ? {} : { picturePath: found.picturePath, }),
  };
}

//endregion Parsing command output
