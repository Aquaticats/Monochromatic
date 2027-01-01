/**
 Reading one `beam vm exec --json` answer and bounding how long one exec may run.

 `beam vm exec` exits with the guest command's own status, so the JSON on its
 standard output is read before the outer status, and the guest's exit code and
 both streams are kept. The CLI's own words are masked before they reach a
 message. An output larger than Beam passes on is named with its command and
 how to get it, keeping what arrived.

 @module
 */

import type { ExecResult, } from '../../exec.ts';
import { isRecord, } from './records.ts';
import {
  maskBeamText,
  type BeamAnswer,
} from './runner.ts';

//region Constants

/**
 Longest one `beam vm exec` may take when no caller deadline applies.

 A command can legitimately take a long time (a test build measured 113.5 s in
 issue 6977); this bound keeps a stuck command from waiting for ever while leaving
 ample room for the work mvm hands a machine.
 */
export const EXEC_TIMEOUT_MS = 3_600_000;

//endregion Constants

//region Answers

/**
 The words Beam's client prints when a gRPC message is larger than it accepts.
 Copied from the real answer of `mvm --backend beam exec` running a command that
 printed 100,000,000 bytes on 2026-12-25:
 `Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (100000007 vs. 16777216)`.
 The client may wrap the line at any space, as the 2026-12-26 streaming probe
 showed between `than` and `max`, so matching collapses every run of white
 space to one space.
 */
const OUTPUT_TOO_LARGE_WORDS: readonly string[] = [
  'resourceexhausted',
  'received message larger than max',
];

/**
 Collapses every run of white space in a lower-cased answer to one space.

 @param text - lower-cased answer text

 @returns the text with single spaces
 */
function withSingleSpaces(text: string,): string {
  /**
   Characters of the collapsed text, gathered in order.
   */
  const parts: string[] = [];
  /**
   Whether the previous character was white space.
   */
  const state = { inWhitespace: false, };
  for (const character of text) {
    if (character.trim() === '') {
      if (!state.inWhitespace) {
        parts.push(' ',);
        state.inWhitespace = true;
      }
      continue;
    }
    parts.push(character,);
    state.inWhitespace = false;
  }
  return parts.join('',);
}

/**
 Whether Beam's client refused a command answer because it was larger than the
 message it accepts, with any whitespace between the words of either phrase.

 @param text - both streams of the answer, or the tail of a streamed one

 @returns whether the answer carries that refusal

 @example
 ```ts
 isBeamOutputTooLarge('Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (100000007 vs. 16777216)'); // true
 isBeamOutputTooLarge('rpc error: code = ResourceExhausted desc = grpc: received message larger than \nmax (20971527 vs. 16777216)'); // true
 ```
 */
export function isBeamOutputTooLarge(text: string,): boolean {
  /**
   Lower-cased answer text with every run of white space collapsed to one space.
   */
  const normalized = withSingleSpaces(text.toLowerCase(),);
  return OUTPUT_TOO_LARGE_WORDS.every(function hasWord(word,) {
    return normalized.includes(word,);
  },);
}

/**
 The sentence an exec throws when Beam refused a command's output as too large,
 naming the command, what happened, how to get the output, and what arrived.

 @param answer - what the exec command answered

 @param command - guest command line the caller asked for, when known

 @returns the diagnostic

 @example
 ```ts
 const message = beamOutputTooLargeMessage({ answer, command: 'cat big.log' });
 ```
 */
function beamOutputTooLargeMessage({
  answer,
  command,
}: {
  readonly answer: BeamAnswer;
  readonly command?: string;
},): string {
  /**
   The guest command named in the sentence, quoted when there is one.
   */
  const named = ((command === undefined) || (command.trim() === ''))
    ? 'the command'
    : `the command \`${command}\``;
  /**
   What the answer did arrive with, masked and cut to its two ends when long.
   */
  const arrived = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
  return `${named} at Beam printed output larger than Beam passes on, so its output and exit status were lost; write its output to a file in the guest and bring that back with \`mvm pull\` or \`--pull\` of \`mvm run-commit\`${
    (arrived === '') ? '' : `; what arrived: ${arrived}`
  }`;
}

/**
 Parses the JSON `beam vm exec --json` printed, or throws the CLI's own words
 masked.

 @param answer - what the exec command answered

 @param command - guest command line the caller asked for, when known

 @returns the parsed JSON value

 @throws Error when the command timed out, Beam refused its output as larger than
 Beam passes on, or it printed no JSON

 @example
 ```ts
 const parsed = parsedExecJson({ answer, command: 'uname -a' });
 ```
 */
function parsedExecJson({
  answer,
  command,
}: {
  readonly answer: BeamAnswer;
  readonly command?: string;
},): unknown {
  if (answer.timedOut) {
    /**
     The command's own words, masked.
     */
    const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
    throw new Error(
      `the beam command for vm exec did not finish before its deadline${(said === '') ? '' : `; it said: ${said}`}`,
    );
  }
  if (isBeamOutputTooLarge(`${answer.stderr}${answer.stdout}`,))
    throw new Error(beamOutputTooLargeMessage({
      answer,
      ...((command === undefined) ? {} : { command, }),
    },),);
  try {
    return JSON.parse(answer.stdout,);
  }
  catch (error) {
    /**
     The command's own words, masked.
     */
    const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
    throw new Error(
      `the beam command for vm exec printed no JSON${
        (answer.status === undefined) ? '' : ` (exited ${String(answer.status,)})`
      }${(said === '') ? '' : `: ${said}`}`,
      { cause: error, },
    );
  }
}

/**
 Reads the JSON `beam vm exec --json` printed, keeping only the guest command's
 exit code and both streams.

 `beam vm exec` exits with the guest command's own status, so a nonzero status is
 the command's answer and not a failure of the CLI: the JSON on standard output is
 read first. A CLI failure that printed no such JSON is reported with its words
 masked.

 @param answer - what the exec command answered

 @param command - guest command line the caller asked for, when known

 @returns the guest command's exit code and both streams

 @throws Error when the command timed out, Beam refused its output as larger than
 Beam passes on, printed no JSON, or printed JSON without the fields an exec
 result carries

 @example
 ```ts
 const result = execResultOf({ answer, command: 'uname -a' });
 ```
 */
export function execResultOf({
  answer,
  command,
}: {
  readonly answer: BeamAnswer;
  readonly command?: string;
},): ExecResult {
  /**
   Parsed JSON value of the command's standard output.
   */
  const parsed = parsedExecJson({
    answer,
    ...((command === undefined) ? {} : { command, }),
  },);
  if (!isRecord(parsed,)) {
    throw new Error('the beam command for vm exec answered JSON that is not an object',);
  }
  /**
   Guest command's exit code, stderr and stdout, read from the answer.
   */
  const {
    exit_code: exitCode,
    stderr,
    stdout,
  } = parsed;
  if ((typeof exitCode) !== 'number') {
    throw new Error('the beam command for vm exec answered a record with no numeric exit_code',);
  }
  return {
    exitCode,
    stderr: ((typeof stderr) === 'string') ? stderr : '',
    stdout: ((typeof stdout) === 'string') ? stdout : '',
  };
}

//endregion Answers
