/**
 Stand-in for the local OpenSSH client that `run-commit` uses to reach a
 Hyper-V guest through the relay. It models only what these tests ask of a guest
 shell: a readiness probe that answers, a streamed command whose two chunks are
 separated by a release file, a failing setup, a long command that waits to be
 interrupted, and a file pulled by `cat`. Nothing here is a capture of OpenSSH;
 no claim about real behaviour rests on it.

 @module
 */

import {
  access,
  appendFile,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';

/**
 Milliseconds the streamed command waits for its release file before giving up.
 */
const RELEASE_WAIT_MILLISECONDS = 30_000;

/**
 Milliseconds between looks for a release file.
 */
const RELEASE_POLL_MILLISECONDS = 10;

/**
 Milliseconds a long stand-in command waits for its client to be killed: one
 day, so no test waits for it to end by itself.
 */
const LONG_COMMAND_MILLISECONDS = 86_400_000;

/**
 Writes text to standard output.

 @param text - text or bytes to write
 */
function writeOut(text: string | Uint8Array,): void {
  process.stdout
    .write(text,);
}

/**
 Writes text to standard error.

 @param text - text to write
 */
function writeErr(text: string,): void {
  process.stderr
    .write(text,);
}

/**
 Reads an environment variable's text, empty when unset.

 @param name - variable name

 @returns its value or empty text
 */
function envOf(name: string,): string {
  return process.env[name] ?? '';
}

/**
 Whether a path stands.

 @param path - path to check

 @returns whether the path can be reached
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Arguments after the program name.
 */
const argv = process.argv
  .slice(2,);

/**
Remote command the client passes as its last word.
 */
const remoteCommand = argv.at(-1,) ?? '';

/**
 Log file the test names, when it observes the calls.
 */
const logPath = envOf('MVM_GUEST_SSH_LOG',);
if (logPath !== '') {
  await appendFile(
    logPath,
    `${JSON.stringify({
      argv,
      remoteCommand,
    },)}\n`,
  );
}

/**
 Marker selecting the streamed command.
 */
const streamMarker = envOf('MVM_GUEST_SSH_STREAM_MARKER',);
/**
 Marker selecting a setup that fails.
 */
const failMarker = envOf('MVM_GUEST_SSH_FAIL_MARKER',);
/**
 Marker selecting a long command.
 */
const longMarker = envOf('MVM_GUEST_SSH_LONG_MARKER',);
/**
 File whose bytes a `cat` command answers.
 */
const pullFile = envOf('MVM_GUEST_SSH_PULL_FILE',);

if ((streamMarker !== '') && remoteCommand.includes(streamMarker,)) {
  writeOut('first chunk\n',);
  /**
   File whose standing says the first chunk was seen.
   */
  const reachedPath = envOf('MVM_GUEST_SSH_STREAM_REACHED',);
  if (reachedPath !== '') {
    await writeFile(
      reachedPath,
      'reached',
    );
  }
  /**
   File whose standing releases the second chunk.
   */
  const releasePath = envOf('MVM_GUEST_SSH_STREAM_RELEASE',);
  /**
   Time this wait began.
   */
  const began = Date.now();
  // oxlint-disable-next-line no-await-in-loop -- bounded wait for the release file
  while ((!(await pathStands(releasePath,))) && ((Date.now() - began) < RELEASE_WAIT_MILLISECONDS)) {
    // oxlint-disable-next-line no-await-in-loop -- bounded wait for the release file
    await delay(RELEASE_POLL_MILLISECONDS,);
  }
  writeOut('second chunk\n',);
}
else if ((failMarker !== '') && remoteCommand.includes(failMarker,)) {
  writeErr('stand-in setup failed\n',);
  process.exitCode = 125;
}
else if ((longMarker !== '') && remoteCommand.includes(longMarker,)) {
  writeOut('long started\n',);
  await delay(LONG_COMMAND_MILLISECONDS,);
}
else if ((pullFile !== '') && (remoteCommand.includes('cat',) || remoteCommand.includes('base64',))) {
  /**
   Bytes of the file the pull asks for.
   */
  const bytes = await readFile(pullFile,);
  if (remoteCommand.includes('base64',)) {
    /**
     Base64 text wrapped at the width GNU and BSD base64 print, one line at a
     time with its newline.
     */
    const encoded = bytes.toString('base64',);
    for (let at = 0; at < encoded.length; at += 76) {
      writeOut(`${encoded.slice(
        at,
        at + 76
      )}\n`,);
    }
  }
  else
    writeOut(bytes,);
}
