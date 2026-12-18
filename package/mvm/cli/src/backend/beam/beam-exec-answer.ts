/**
 Reading one `beam vm exec --json` answer and bounding how long one exec may run.

 `beam vm exec` exits with the guest command's own status, so the JSON on its
 standard output is read before the outer status, and the guest's exit code and
 both streams are kept. The CLI's own words are masked before they reach a
 message.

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
 Parses the JSON `beam vm exec --json` printed, or throws the CLI's own words
 masked.

 @param answer - what the exec command answered

 @returns the parsed JSON value

 @throws Error when the command timed out or printed no JSON

 @example
 ```ts
 const parsed = parsedExecJson({ answer });
 ```
 */
function parsedExecJson(answer: BeamAnswer,): unknown {
  if (answer.timedOut) {
    /**
     The command's own words, masked.
     */
    const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
    throw new Error(
      `the beam command for vm exec did not finish before its deadline${(said === '') ? '' : `; it said: ${said}`}`,
    );
  }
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

 @returns the guest command's exit code and both streams

 @throws Error when the command timed out, printed no JSON, or printed JSON
 without the fields an exec result carries

 @example
 ```ts
 const result = execResultOf({ answer });
 ```
 */
export function execResultOf(answer: BeamAnswer,): ExecResult {
  /**
   Parsed JSON value of the command's standard output.
   */
  const parsed = parsedExecJson(answer,);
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
