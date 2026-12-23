#!/usr/bin/env node
/**
 Windows desktop video command: record a scenario into an H.264 video and check
 scenario sentences against source.
 */
import {
  main,
} from '../src/cli.ts';

/**
 Exit status of SIGINT interruption.
 */
const SIGINT_EXIT = 130;

/**
 Exit status of SIGTERM interruption.
 */
const SIGTERM_EXIT = 143;

/**
 Writes one piece to standard output.

 @param text - text to print
 */
function writeStdout(text: string,): void {
  process.stdout
    .write(text,);
}

/**
 Writes one piece to standard error.

 @param text - text to print
 */
function writeStderr(text: string,): void {
  process.stderr
    .write(text,);
}

/**
 Aborts the running command when the process is interrupted.
 */
const controller = new AbortController();

/**
 Signal exit status chosen by the first interruption.
 */
const signalState = { status: 0, };

/**
 Stops the process after its guest cleanup when SIGINT arrives.
 */
function onSigint(): void {
  if (signalState.status === 0)
    signalState.status = SIGINT_EXIT;
  controller.abort();
}

/**
 Stops the process after its guest cleanup when SIGTERM arrives.
 */
function onSigterm(): void {
  if (signalState.status === 0)
    signalState.status = SIGTERM_EXIT;
  controller.abort();
}

process.on(
  'SIGINT',
  onSigint,
);
process.on(
  'SIGTERM',
  onSigterm,
);

/**
 Exit status main returned for the command.
 */
const status = await main({
  argv: process.argv
    .slice(2,),
  stdout: writeStdout,
  stderr: writeStderr,
  signal: controller.signal,
},);
process.exitCode = signalState.status !== 0 ? signalState.status : status;
