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
  appendFileSync,
  existsSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';

/**
 Milliseconds the streamed command waits for its release file before giving up.
 */
const RELEASE_WAIT_MILLISECONDS = 30_000;

/**
 Reads an environment variable's text, empty when unset.

 @param name - variable name

 @returns its value or empty text
 */
function envOf(name: string,): string {
  return process.env[name] ?? '';
}

/**
 One pause between two looks for the release file.
 */
async function pause(): Promise<void> {
  await new Promise(function wait(resolve,) {
    setTimeout(
      resolve,
      10,
    );
  },);
}

/**
 Arguments after the program name.
 */
const argv = process.argv.slice(2,);

/**
Remote command the client passes as its last word.
 */
const remoteCommand = argv.at(-1,) ?? '';

/**
 Log file the test names, when it observes the calls.
 */
const logPath = envOf('MVM_GUEST_SSH_LOG',);
if (logPath !== '') {
  appendFileSync(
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
if ((streamMarker !== '') && remoteCommand.includes(streamMarker,)) {
  process.stdout.write('first chunk\n',);
  /**
   File whose standing says the first chunk was seen.
   */
  const reachedPath = envOf('MVM_GUEST_SSH_STREAM_REACHED',);
  if (reachedPath !== '')
    writeFileSync(
      reachedPath,
      'reached',
    );
  /**
   File whose standing releases the second chunk.
   */
  const releasePath = envOf('MVM_GUEST_SSH_STREAM_RELEASE',);
  /**
   Time this wait began.
   */
  const began = Date.now();
  while ((!existsSync(releasePath,)) && ((Date.now() - began) < RELEASE_WAIT_MILLISECONDS))
    await pause();
  process.stdout.write('second chunk\n',);
  process.exit(0);
}

/**
 Marker selecting a setup that fails.
 */
const failMarker = envOf('MVM_GUEST_SSH_FAIL_MARKER',);
if ((failMarker !== '') && remoteCommand.includes(failMarker,)) {
  process.stderr.write('stand-in setup failed\n',);
  process.exit(125);
}

/**
 Marker selecting a long command.
 */
const longMarker = envOf('MVM_GUEST_SSH_LONG_MARKER',);
if ((longMarker !== '') && remoteCommand.includes(longMarker,)) {
  process.stdout.write('long started\n',);
  setInterval(
    function stay() {
      // The long stand-in command runs until its client is killed.
    },
    1_000,
  );
}

if (remoteCommand === 'true')
  process.exit(0);

/**
 File whose bytes a `cat` command answers.
 */
const pullFile = envOf('MVM_GUEST_SSH_PULL_FILE',);
if ((pullFile !== '') && remoteCommand.includes('cat',)) {
  process.stdout.write(readFileSync(pullFile,),);
  process.exit(0);
}

process.exit(0);
