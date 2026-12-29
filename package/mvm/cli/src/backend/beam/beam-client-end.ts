/**
 Words Beam's own client prints when it loses the sandbox process manager, and
 the marker that keeps a guest command's own output apart from them.

 In the installed `beam-client` 0.2.245, `beam vm exec` in streaming mode calls
 `exec_container` (`beta9/cli/container.py`). An exception while the command
 runs reaches its `except BaseException` block, which tries `process.kill()`;
 when that RPC fails it prints
 `! Unable to cancel process <pid>: <error>` through `terminal.warn`
 (`container.py:135`). The original exception is then caught by the outer block
 (`container.py:141-153`) and printed as `✗ <message>` through `terminal.error`,
 which exits 1. The logged line `✗ sandbox process manager address unavailable`
 is the second line of that pair: the text is the error message of an answer
 the client received (the installed client holds no copy of that sentence).

 The two lines travel on the same standard error stream as the guest command's
 own output, after it. The marker is printed by the wrapper around the guest
 script after the script exits, so only text after the last marker belongs to
 the client. A command that prints the same words itself leaves them before the
 marker.

 @module
 */

import { randomUUID, } from 'node:crypto';

//region Constants

/**
 Sentinel the streaming wrapper prints on standard error after its guest script
 has ended, separating command output from the client's own lines.
 */
export const BEAM_STREAM_END_MARKER: string = '__MVM_BEAM_STREAM_END_5c2f0a__';

/**
 Last line Beam's client prints when its sandbox process manager address is
 unavailable, as captured in the real run log.
 */
const BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE = '✗ sandbox process manager address unavailable';

//endregion Constants

//region Wrapping

/**
 Wraps a guest script so its standard error carries the end marker once the
 script has exited, whatever its exit trap does.

 @param script - guest shell script the port built

 @returns a shell script that runs the original through a child shell and then prints the marker

 @example
 ```ts
 const wrapped = beamScriptWithEndMarker({ script: 'true' });
 ```
 */
export function beamScriptWithEndMarker({ script, }: { readonly script: string; },): string {
  /**
   Heredoc delimiter that the random suffix keeps out of the guest script.
   */
  const delimiter = `MVM_BEAM_SCRIPT_${randomUUID().replaceAll(
    '-',
    '',
  )}`;
  return [
    `mvm_beam_script=$(cat <<'${delimiter}'`,
    script,
    delimiter,
    ')',
    'sh -c "$mvm_beam_script"',
    'mvm_beam_status=$?',
    `printf '%s' '${BEAM_STREAM_END_MARKER}' >&2`,
    'exit "$mvm_beam_status"',
  ].join(
    '\n',
  );
}

//endregion Wrapping

//region Reading

/**
 Whether the text ends with the line Beam's client prints when its sandbox
 process manager address is unavailable.

 @param text - standard error from the client, or the part after the command's end marker

 @returns whether the last non-empty line is that client error line

 @example
 ```ts
 beamClientEndsWithGoneWords('! Unable to cancel process 1: deadline\n✗ sandbox process manager address unavailable\n'); // true
 ```
 */
export function beamClientEndsWithGoneWords(text: string,): boolean {
  /**
   Lines of the text with carriage returns removed.
   */
  const lines = text.replaceAll(
    '\r',
    '',
  )
    .trimEnd()
    .split(
      '\n',
    );
  /**
   Last non-empty line of the text.
   */
  const lastLine = lines.at(-1,)
    ?.trim() ?? '';
  return lastLine === BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE;
}

//endregion Reading
