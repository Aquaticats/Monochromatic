/**
 Running the `beam` command and keeping what it prints out of mvm's own lines.

 One runner starts the command with a JSON standard output, an optional standard
 input buffer and an optional deadline, and answers its status and both streams.
 The provider's identifiers, addresses, links and account names never travel
 further: {@link maskBeamText} replaces anything that looks like one before a
 message quotes the command's own words, and cuts a long text to its two ends.

 @module
 */

import type { Readable, } from 'node:stream';
import { pipeline, } from 'node:stream/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import nanoSpawn, { SubprocessError, } from 'nano-spawn';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../spawn-errors.ts';
import { excerptOfCommandOutput, } from './command-output-excerpt.ts';
import {
  BEAM_REMEDY,
  beamCommand,
} from './beam-configuration.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Masking

/**
 How many groups an IPv4 address has.
 */
const IPV4_GROUP_COUNT = 4;

/**
 Longest one decimal group of an IPv4 address, in digits.
 */
const IPV4_GROUP_MAX_DIGITS = 3;

/**
 Shortest token treated as an address or UUID shape.
 */
const ADDRESS_SHAPE_MIN_LENGTH = 8;

/**
 Fewest separators a token needs to look like an address or UUID.
 */
const ADDRESS_SHAPE_MIN_SEPARATORS = 2;

/**
 Shortest token treated as a long provider identifier.
 */
const IDENTIFIER_MIN_LENGTH = 20;

/**
 Prefix of a Beam VM identifier.
 */
const VM_IDENTIFIER_PREFIX = 'vm-';

/**
 Shortest name after that prefix treated as an identifier.
 */
const VM_IDENTIFIER_MIN_BODY = 8;

/**
 Whether `c` is a hexadecimal digit.

 @param c - character to inspect

 @returns whether `c` is `0`-`9`, `a`-`f` or `A`-`F`
 */
function isHexDigit(c: string,): boolean {
  return ((c >= '0') && (c <= '9'))
    || ((c >= 'a') && (c <= 'f'))
    || ((c >= 'A') && (c <= 'F'));
}

/**
 Whether `c` is a character an identifier is made of: ASCII alphanumeric,
 hyphen or underscore.

 @param c - character to inspect

 @returns whether `c` is in the identifier alphabet
 */
function isIdentifierChar(c: string,): boolean {
  return isHexDigit(c,)
    || (c === '-')
    || (c === '_')
    || ((c >= 'g') && (c <= 'z'))
    || ((c >= 'G') && (c <= 'Z'));
}

/**
 Whether `c` separates words in a line of command output.

 @param c - character to inspect

 @returns whether `c` is whitespace or punctuation that ends a token
 */
function isTokenSeparator(c: string,): boolean {
  return (c === ' ')
    || (c === '\t')
    || (c === '\n')
    || (c === '\r')
    || (c === '"')
    || (c === '\'')
    || (c === '(')
    || (c === ')')
    || (c === ',')
    || (c === ';')
    || (c === '<')
    || (c === '>')
    || (c === '[')
    || (c === ']')
    || (c === '{')
    || (c === '}');
}

/**
 Whether one character of an IPv4 group is a decimal digit.

 @param c - character to inspect

 @returns whether `c` is `0`-`9`
 */
function isDecimalDigit(c: string,): boolean {
  return (c >= '0') && (c <= '9');
}

/**
 Whether a token looks like a provider's IPv4 address: four groups of one to
 three decimal digits separated by dots.

 @param token - one token of output

 @returns whether the token is an IPv4 address

 @example
 ```ts
 looksLikeAnIpv4('203.0.113.7'); // true
 looksLikeAnIpv4('18.2'); // false
 ```
 */
function looksLikeAnIpv4(token: string,): boolean {
  /**
   Dot-separated groups of the token.
   */
  const groups = token.split('.',);
  if (groups.length !== IPV4_GROUP_COUNT)
    return false;
  for (const group of groups) {
    if ((group.length === 0) || (group.length > IPV4_GROUP_MAX_DIGITS))
      return false;
    for (const c of group) {
      if (!isDecimalDigit(c,))
        return false;
    }
  }
  return true;
}

/**
 Whether one character is a separator of the address or UUID shape.

 @param c - character to inspect

 @returns whether `c` is `:` or `-`
 */
function isAddressSeparator(c: string,): boolean {
  return (c === ':') || (c === '-');
}

/**
 Whether a token looks like an IPv6 address or a UUID: hexadecimal digits and
 separators only, with at least two separators inside it.

 @param token - one token of output

 @returns whether the token has the address or UUID shape

 @example
 ```ts
 looksLikeAddressOrUuid('2001:db8::1'); // true
 looksLikeAddressOrUuid('hello'); // false
 ```
 */
function looksLikeAddressOrUuid(token: string,): boolean {
  if (token.length < ADDRESS_SHAPE_MIN_LENGTH)
    return false;
  /**
   How many characters are separators.
   */
  const separators = (function countSeparators(): number {
    /**
     Separators counted so far.
     */
    let total = 0;
    for (const c of token) {
      if (isAddressSeparator(c,))
        total += 1;
    }
    return total;
  })();
  if (separators < ADDRESS_SHAPE_MIN_SEPARATORS)
    return false;
  for (const c of token) {
    if (isHexDigit(c,) || isAddressSeparator(c,)
      || (c === '.'))
      continue;
    return false;
  }
  return true;
}

/**
 Whether a token looks like a long secret or identifier Beam printed: at least
 twenty characters of the identifier alphabet with at least one digit, or a name
 beginning `vm-` followed by an identifier body.

 @param token - one token of output

 @returns whether the token is masked

 @example
 ```ts
 looksLikeAnIdentifier('vm-0123456789abcdef'); // true
 looksLikeAnIdentifier('running'); // false
 ```
 */
function looksLikeAnIdentifier(token: string,): boolean {
  if (token.startsWith(VM_IDENTIFIER_PREFIX,)
    && (token.length > (VM_IDENTIFIER_PREFIX.length + VM_IDENTIFIER_MIN_BODY))) {
    for (const c of token.slice(VM_IDENTIFIER_PREFIX.length,)) {
      if (!isIdentifierChar(c,))
        return false;
    }
    return true;
  }
  if (token.length < IDENTIFIER_MIN_LENGTH)
    return false;
  /**
   Whether the token carries a decimal digit.
   */
  let hasDigit = false;
  for (const c of token) {
    if (!isIdentifierChar(c,))
      return false;
    if (isDecimalDigit(c,))
      hasDigit = true;
  }
  return hasDigit;
}

/**
 Replaces what looks like a provider's address, identifier, link or account in
 one line of the command's output with `<masked>`.

 The scanner makes one linear pass over the text: URLs are masked whole, every
 other token is masked when it looks like an IPv4 or IPv6 address, a UUID, an
 email address or a long identifier, and every other character is kept. A long
 text is cut to its two ends after masking, so no message quotes a whole output.

 @param text - text the command printed

 @returns the same text with such tokens replaced, cut to its two ends when long

 @example
 ```ts
 maskBeamText('connect vm-0123456789abcdef at https://x.example'); // 'connect <masked> at <masked>'
 ```
 */
export function maskBeamText(text: string,): string {
  return (function scan(): string {
    /**
     The masked text being accumulated.
     */
    const out: string[] = [];
    /**
     Scan cursor over `text`.
     */
    let index = 0;
    while (index < text.length) {
      /**
       Tail of the text from the cursor, tested for the two URL schemes.
       */
      const rest = text.slice(index,);
      /**
       Whether a URL starts at the cursor.
       */
      const urlStart = rest.startsWith('https://',) || rest.startsWith('http://',);
      if (urlStart) {
        index += rest.startsWith('https://',) ? 'https://'.length : 'http://'.length;
        while ((index < text.length) && (!isTokenSeparator(text.charAt(index,),)))
          index += 1;
        out.push('<masked>',);
        continue;
      }
      /**
       The character at the cursor.
       */
      const c = text.charAt(index,);
      if (isTokenSeparator(c,)) {
        out.push(c,);
        index += 1;
        continue;
      }
      /**
       Where the token at the cursor ends.
       */
      const start = index;
      while ((index < text.length) && (!isTokenSeparator(text.charAt(index,),)))
        index += 1;
      /**
       The token itself.
       */
      const token = text.slice(
        start,
        index,
      );
      /**
       Whether the token is masked: an address, a UUID, an email or a long id.
       */
      const masked = looksLikeAnIpv4(token,)
        || looksLikeAddressOrUuid(token,)
        || looksLikeAnIdentifier(token,)
        || (token.includes('@',) && token.includes('.',));
      out.push(masked ? '<masked>' : token,);
    }
    return excerptOfCommandOutput(out.join('',),);
  })();
}

//endregion Masking

//region Running

/**
 What one run of the `beam` command answered.

 @example
 ```ts
 const answer: BeamAnswer = { status: 0, stderr: '', stdout: '[]', timedOut: false };
 ```
 */
export type BeamAnswer = {
  /**
   Exit status, or absent when the command did not end by itself (a signal, or
   the deadline stopped it).
   */
  readonly status?: number;
  /**
   Everything the command wrote on standard output.
   */
  readonly stdout: string;
  /**
   Everything the command wrote on standard error.
   */
  readonly stderr: string;
  /**
   Signal that ended the command, absent when it ended by itself.
   */
  readonly signalName?: string;
  /**
   Whether this call's deadline or abort signal ended the command.
   */
  readonly timedOut: boolean;
};

/**
 The words `beam` is started with: the executable and its leading arguments from
 {@link beamCommand}, then `--no-input`, `--json` and this call's own words.

 @param leading - executable and leading arguments of the configured command

 @param args - this call's own words

 @returns the complete argument vector
 */
function beamWords({
  args,
  leading,
}: {
  readonly leading: readonly string[];
  readonly args: readonly string[];
},): readonly string[] {
  return [
    ...leading,
    '--no-input',
    '--json',
    ...args,
  ];
}

/**
 Turns a nano-spawn failure into a Beam answer, keeping the exit status and both
 streams, or throws when the executable itself could not be started.

 @param error - rejection from nano-spawn

 @param executable - the configured executable, named when it is missing

 @returns the answer the failed command gave

 @throws {@link ExecutableNotFoundError} when the executable is missing

 @example
 ```ts
 const answer = failureAnswer({ error, executable: 'beam' });
 ```
 */
function failureAnswer({
  error,
  executable,
}: {
  readonly error: unknown;
  readonly executable: string;
},): BeamAnswer {
  if (isMissingExecutable(error,)) {
    throw new ExecutableNotFoundError({
      cause: error,
      executable,
      remedy: BEAM_REMEDY,
    },);
  }
  if (error instanceof SubprocessError) {
    return {
      stderr: error.stderr,
      stdout: error.stdout,
      ...(error.exitCode === undefined ? {} : { status: error.exitCode, }),
      ...(error.signalName === undefined ? {} : { signalName: error.signalName, }),
      timedOut: error.isCanceled,
    };
  }
  throw error;
}

/**
 Runs the `beam` command once with `--no-input --json`, captures both streams,
 and bounds the wait with a deadline and an optional abort signal.

 @param args - words after the executable's own, without `--no-input` or `--json`

 @param deadlineMs - milliseconds the command may run, or omitted for no bound

 @param cwd - folder the command is run from, or omitted for this process's own

 @param forwardStdin - whether the command reads this process's own standard
 input instead of an input at its end

 @param input - bytes written to the command's standard input, or omitted for an
 input that is already at its end

 @param stdinStream - readable stream piped into the command's standard input,
 for bytes too large to hold as a buffer or a string, or omitted

 @param signal - abort signal that stops the command

 @returns the status and both streams

 @throws {@link ExecutableNotFoundError} when the `beam` command cannot be started

 @example
 ```ts
 const answer = await runBeam({ args: ['vm', 'list'], deadlineMs: 60_000 });
 ```
 */
export async function runBeam({
  args,
  cwd,
  deadlineMs,
  forwardStdin = false,
  input,
  signal,
  stdinStream,
}: {
  readonly args: readonly string[];
  readonly cwd?: string;
  readonly deadlineMs?: number;
  readonly forwardStdin?: boolean;
  readonly input?: Buffer;
  readonly signal?: AbortSignal;
  readonly stdinStream?: Readable;
},): Promise<BeamAnswer> {
  /**
   Command mvm runs for Beam, read at call time.
   */
  const [executable, ...leading] = beamCommand();
  // The deadline is an abort signal of this call's own, not nano-spawn's `timeout`: nano-spawn's `isCanceled` tells of
  // an abort signal alone, so a command that `timeout` ended read as one nothing had stopped.
  /**
   What may end the command before it ends by itself: the caller's signal and the deadline.
   */
  const ends = [
    ...((signal === undefined) ? [] : [signal,]),
    ...((deadlineMs === undefined) ? [] : [AbortSignal.timeout(deadlineMs,),]),
  ];
  /**
   The standard input option the command is started with, one source of input only.
   A stream is piped into the child's own standard input because only a stream
   with an underlying file descriptor may be handed to `child_process` directly.
   */
  const stdinOption = forwardStdin
    ? { stdin: 'inherit' as const, }
    : stdinStream !== undefined
      ? { stdin: 'pipe' as const, }
      : input !== undefined
        ? { input: input.toString('utf8',), }
        : { stdin: 'ignore' as const, };
  try {
    /**
     Subprocess promise, awaited once its input stream is attached when there is one.
     */
    const subprocess = nanoSpawn(
      executable,
      [...beamWords({
        args,
        leading,
      },),],
      {
        ...stdinOption,
        ...(cwd === undefined ? {} : { cwd, }),
        ...(deadlineMs === undefined ? {} : { killSignal: 'SIGKILL' as const, }),
        ...((ends.length === 0) ? {} : { signal: AbortSignal.any(ends,), }),
      },
    );
    /**
     Failure of the input stream's pipe, or null when it piped cleanly.
     */
    const pipeFailurePromise = stdinStream === undefined
      ? Promise.resolve(null,)
      : (async function pipeInput(): Promise<unknown> {
        try {
          /**
           Child process, whose spawn refusal `subprocess` already reported.
           */
          const child = await subprocess.nodeChildProcess;
          if (child.stdin !== null)
            await pipeline(
              stdinStream,
              child.stdin,
            );
          return null;
        }
        catch (error: unknown) {
          return error;
        }
      })();
    /**
     What the successful command printed.
     */
    const result = await subprocess;
    /**
     Failure of the input stream's pipe, or null when it piped cleanly.
     */
    const pipeFailure = await pipeFailurePromise;
    if (pipeFailure !== null) {
      throw new Error(
        `the input stream piped to the beam command failed: ${caughtValueText(pipeFailure,)}`,
        { cause: pipeFailure, },
      );
    }
    return {
      stderr: result.stderr,
      status: 0,
      stdout: result.stdout,
      timedOut: false,
    };
  }
  catch (error: unknown) {
    return failureAnswer({
      error,
      executable,
    },);
  }
}

//endregion Running
