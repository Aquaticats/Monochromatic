/**
 Taking a picture of a macOS guest's screen on the Mac through its helper: the
 helper keeps the machine's virtual machine view in a window of its own, so a
 screenshot request in the attempt folder is answered by capturing that view
 into `screen.png` without any host screen recording permission, and mvm brings
 the PNG over after checking its signature and end chunk.

 @module
 */

import { writeFile, } from 'node:fs/promises';

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  NO_MAKER_PROCESS,
  runOnHost,
} from '../hosts/index.ts';
import { isWholePng, } from '../hosts/whole-png.ts';
import { readMacosHelperProcess, } from './mac-starter-process.ts';
import { recordedProcessAlive, } from './mac-recorded-process.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable naming how long a screenshot request waits for the
 helper's answer, in milliseconds, for tests whose stand-in times out.
 */
export const MACOS_SCREENSHOT_WAIT_ENV = 'MVM_UTM_SCREENSHOT_WAIT_MS';

/**
 Longest a screenshot request waits for the helper to write its picture.
 */
const SCREENSHOT_WAIT_DEFAULT_MS = 10_000;

/**
 Milliseconds each poll step of the Mac script sleeps.
 */
const SCREENSHOT_POLL_STEP_MS = 100;

/**
 Characters of the helper's failure text shown in a refusal.
 */
const REPLY_EXCERPT_CHARS = 600;

/**
 Extra milliseconds the host call gets beyond the wait for the helper's answer
 to start the Mac script and bring back its base64 picture.
 */
const SCREENSHOT_HOST_GRACE_MS = 30_000;

//endregion Constants

//region Reading

/**
 Milliseconds a screenshot request waits for the helper's answer.

 @returns the configured wait in milliseconds, or the default when unset
 */
function screenshotWaitMs(): number {
  /**
   Value the environment names, empty text when unset.
   */
  const value = (process.env[MACOS_SCREENSHOT_WAIT_ENV] ?? '').trim();
  if (value === '')
    return SCREENSHOT_WAIT_DEFAULT_MS;
  /**
   Number the variable names.
   */
  const number = Number(value,);
  if ((!Number.isInteger(number,)) || (number <= 0)) {
    throw new Error(`${MACOS_SCREENSHOT_WAIT_ENV} must be a whole number above zero`,);
  }
  return number;
}

//endregion Reading

//region Asking the helper

/**
 Asks the macOS helper of one attempt folder for a picture of its window's
 virtual machine view and answers the PNG as base64 text, after checking the
 helper process still runs and removing the request files from the Mac.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder of the macOS machine

 @param name - machine name for the messages

 @param identifier - UTM identifier of the machine

 @returns base64 text of the PNG the helper wrote

 @throws Error when the helper is not running, does not answer, reports a failure, or wrote no whole PNG
 */
async function requestMacosPng({
  alias,
  folder,
  identifier,
  name,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly identifier: string;
  readonly name: string;
},): Promise<string> {
  /**
   Process record the attempt folder holds for the helper.
   */
  const helper = await readMacosHelperProcess({
    alias,
    folder,
  },);
  if (helper === NO_MAKER_PROCESS) {
    throw new Error(`macOS machine ${name} (UTM ${identifier}) on host ${alias} is not running: its attempt folder ${folder} holds no helper process record, so there is no screen to save`,);
  }
  /**
   Whether the recorded helper process still runs.
   */
  const alive = await recordedProcessAlive({
    alias,
    pid: helper.pid,
    startedAt: helper.startedAt,
  },);
  if (!alive) {
    throw new Error(`macOS machine ${name} (UTM ${identifier}) on host ${alias} is not running: its helper process ${String(helper.pid,)} is gone, so there is no screen to save`,);
  }
  /**
   Milliseconds the request waits for the helper.
   */
  const waitMs = screenshotWaitMs();
  /**
   Poll steps the wait lasts.
   */
  const ticks = Math.max(
    1,
    Math.ceil(waitMs / SCREENSHOT_POLL_STEP_MS,),
  );
  /**
   Request file the helper watches for.
   */
  const request = `${folder}/screenshot.request`;
  /**
   Marker file the helper writes on success.
   */
  const done = `${folder}/screenshot.done`;
  /**
   Marker file the helper writes on failure.
   */
  const failed = `${folder}/screenshot.failed`;
  /**
   PNG file the helper writes.
   */
  const png = `${folder}/screen.png`;
  /**
   Script that clears old files, touches the request, waits bounded, prints
   either PICTURE with base64 or the failure's kind and words, then removes the
   request files from the Mac.
   */
  const script = `rm -f -- ${shellQuote(request,)} ${shellQuote(done,)} ${shellQuote(failed,)} ${shellQuote(png,)}
: > ${shellQuote(request,)}
i=0
while [ ! -f ${shellQuote(done,)} ] && [ ! -f ${shellQuote(failed,)} ] && [ "$i" -lt ${String(ticks,)} ]; do sleep 0.1; i=$((i + 1)); done
if [ -f ${shellQuote(done,)} ] && [ -s ${shellQuote(png,)} ]; then
  printf 'PICTURE\\n'
  base64 < ${shellQuote(png,)} | tr -d '\\n\\r'
elif [ -f ${shellQuote(failed,)} ]; then
  first="$(head -n 1 ${shellQuote(failed,)} 2>/dev/null)"
  if [ "$first" = "NOSESSION" ]; then
    printf 'NOSESSION\\n'
    tail -n +2 ${shellQuote(failed,)} 2>/dev/null | head -c ${String(REPLY_EXCERPT_CHARS,)}
  else
    printf 'FAILED\\n'
    head -c ${String(REPLY_EXCERPT_CHARS,)} ${shellQuote(failed,)} 2>/dev/null
  fi
elif [ -f ${shellQuote(done,)} ]; then
  printf 'NOFILE\\n'
else
  printf 'NOANSWER\\n'
fi
rm -f -- ${shellQuote(request,)} ${shellQuote(done,)} ${shellQuote(failed,)} ${shellQuote(png,)}`;
  /**
   What the Mac answered.
   */
  const answer = await runOnHost({
    alias,
    deadlineMs: waitMs + SCREENSHOT_HOST_GRACE_MS,
    words: [
      'sh',
      '-c',
      shellQuote(script,),
    ],
  },);
  /**
   Text the Mac printed.
   */
  const printed = answer.stdout;
  /**
   End of the answer's first line.
   */
  const newline = printed.indexOf('\n',);
  /**
   Word before the newline naming the answer's kind.
   */
  const kind = (newline === (-1))
    ? printed.trim()
    : printed.slice(
      0,
      newline,
    )
      .trim();
  /**
   Text after the first line: base64 or the helper's failure words.
   */
  const rest = (newline === (-1))
    ? ''
    : printed.slice(newline + 1,)
      .trim();
  if (kind === 'PICTURE')
    return rest;
  if (kind === 'NOSESSION') {
    throw new Error((rest === '')
      ? 'no one was signed in at the Mac\'s screen when this macOS machine started, so it cannot be pictured; one made after someone signs in there can be'
      : rest,);
  }
  if (kind === 'FAILED') {
    throw new Error(`the macOS helper of machine ${name} (UTM ${identifier}) on host ${alias} could not capture its screen: ${(rest === '') ? 'it wrote no reason' : rest}`,);
  }
  if (kind === 'NOFILE') {
    throw new Error(`the macOS helper of machine ${name} (UTM ${identifier}) on host ${alias} wrote a picture marker but left no picture file, so no file was written`,);
  }
  if (kind === 'NOANSWER') {
    throw new Error(`macOS machine ${name} (UTM ${identifier}) on host ${alias} did not answer a picture request within ${String(waitMs,)} ms; its helper runs but wrote no picture, so no file was written`,);
  }
  /**
   Trimmed standard error of the host call.
   */
  const trimmedStderr = answer.stderr
    .trim();
  /**
   Trimmed standard error, or its absence named.
   */
  const stderr = trimmedStderr || 'none';
  throw new Error(`macOS machine ${name} (UTM ${identifier}) on host ${alias} gave no screen picture: the Mac answered "${printed.slice(
    0,
    REPLY_EXCERPT_CHARS,
  )}" (status ${String(answer.status,)}, stderr: ${stderr})`,);
}

//endregion Asking the helper

//region Saving

/**
 Saves the picture of a macOS machine's screen as PNG to a local file, from the
 base64 the helper wrote after the request.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder of the macOS machine

 @param identifier - UTM identifier of the machine

 @param name - machine name for the messages

 @param target - local file to write

 @returns the picture's local absolute path

 @throws Error when the helper is not running, does not answer, reports a failure, or the PNG is not whole

 @example
 ```ts
 const saved = await saveMacosGuestScreenshot({ alias: 'm1', folder, identifier, name: 'mac-1', target });
 ```
 */
export async function saveMacosGuestScreenshot({
  alias,
  folder,
  identifier,
  name,
  target,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly identifier: string;
  readonly name: string;
  readonly target: string;
},): Promise<string> {
  /**
   Logger scoped to this picture.
   */
  const rl = tagged({
    l,
    tag: saveMacosGuestScreenshot.name,
  },);
  /**
   Base64 text the helper's picture is.
   */
  const base64Text = await requestMacosPng({
    alias,
    folder,
    identifier,
    name,
  },);
  /**
   Decoded PNG bytes the Mac sent.
   */
  const pngBytes = Buffer.from(
    base64Text,
    'base64',
  );
  if (!isWholePng(pngBytes,)) {
    throw new Error(`the picture of macOS machine ${name} (UTM ${identifier}) on host ${alias} is not a whole PNG, so no file was written`,);
  }
  await writeFile(
    target,
    pngBytes,
  );
  rl.info(`saved the screen of ${name} (${String(pngBytes.length,)} bytes) to ${target}`,);
  return target;
}

//endregion Saving
