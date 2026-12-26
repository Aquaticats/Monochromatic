/**
 Stand-in for the local `ssh` that reaches a Windows for Arm guest through the
 Mac: logs each call and its decoded PowerShell script, answers the key-install
 command, the SSH probe, shutdown, push and pull, and a paragraph of command
 output. Nothing here is a capture of OpenSSH or of Windows PowerShell; no
 claim about real behaviour rests on it.

 @module
 */

import {
  appendFile,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 State directory the stand-in reads its world from.
 */
const state = process.env
  .MVM_FAKE_SSH_DIR
  ?? '';

/**
 Arguments after the stand-in's own path.
 */
const args = process.argv
  .slice(2,);

/**
 PowerShell remote command line ssh passes as its last argument.
 */
const command = args.at(-1) ?? '';

/**
 Prefix of the encoded PowerShell command line.
 */
const ENCODED_PREFIX = 'powershell.exe -NoProfile -NonInteractive -EncodedCommand ';

/**
 Decoded PowerShell script text, or empty when the command was not encoded.
 */
const script = command.startsWith(ENCODED_PREFIX,)
  ? Buffer.from(
    command.slice(ENCODED_PREFIX.length,),
    'base64',
  )
    .toString('utf16le',)
  : command;

await appendFile(
  join(
    state,
    'guest-ssh-calls.jsonl',
  ),
  `${JSON.stringify({
    args,
    script,
  },)}\n`,
);

/**
 Reads a small state file when it stands.

 @param name - state file name

 @returns state file text, or empty when absent
 */
async function stateText(name: string,): Promise<string> {
  try {
    return (await readFile(
      join(
        state,
        name,
      ),
      'utf8',
    )).trim();
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return '';
  }
}

/**
 Whether the state asks the stand-in to refuse key installation.
 */
const failKeyInstall = (await stateText('fail-key-install',)) !== '';
/**
 How the state asks the stand-in to fail the SSH attempt, when it does.
 */
const sshMode = await stateText('ssh-mode',);
if (sshMode === 'no-listener') {
  process.stderr
    .write('channel 0: open failed: connect failed: Connection refused\n',);
  process.exitCode = 255;
}
else if (sshMode === 'refused') {
  process.stderr
    .write('Connection reset by 127.0.0.1 port 2222\n',);
  process.exitCode = 255;
}
else if (sshMode === 'key-denied') {
  process.stderr
    .write('mvm@127.0.0.1: Permission denied (publickey).\n',);
  process.exitCode = 255;
}
else if (script.includes('KEY_INSTALLED',)) {
  if (failKeyInstall) {
    process.stderr
      .write('the guest refused the key\n',);
    process.exitCode = 1;
  }
  else
    process.stdout
      .write('KEY_INSTALLED\n',);
}
else if (script.includes('shutdown',))
  process.stdout
    .write('',);
else if (script.includes('FromBase64String',))
  process.stdout
    .write('PUSHED\n',);
else if (script.includes('ToBase64String',))
  process.stdout
    .write('cHVsbGVk',);
else if (script.includes('MVM_READY',))
  process.stdout
    .write('MVM_READY\n',);
else if (script.includes('hello',))
  process.stdout
    .write('hello\r\n',);
else {
  /**
   Command body inside the script's try block, so the catch's own exit 1 is
   never taken for the command's status.
   */
  const tryStart = script.indexOf('try {\n',);
  /**
   Where the try body ends before the exit status check.
   */
  const tryEnd = script.indexOf(
    '\nif ($null -ne $LASTEXITCODE)',
    tryStart + 6,
  );
  /**
   Whether the script carries the try opener.
   */
  const hasTryStart = script.includes('try {\n',);
  /**
   Whether the script carries the exit status check.
   */
  const hasTryEnd = script.includes('\nif ($null -ne $LASTEXITCODE)',);
  /**
   Command body inside the script's try block.
   */
  const tryBody = (hasTryStart && hasTryEnd)
    ? script.slice(
      tryStart + 6,
      tryEnd,
    )
    : '';
  /**
   First explicit whole-line exit status the command body carries, when one does.
   */
  const exitLine = tryBody
    .split('\n',)
    .map(function trimLine(line,) {
      return line.trim();
    },)
    .find(function isExitLine(line,) {
      return line.startsWith('exit ',);
    },);
  if (exitLine !== undefined) {
    /**
     Digits after the exit word.
     */
    const exitDigits = exitLine.slice(5,)
      .trim();
    /**
     Characters of the exit status digits.
     */
    const digits = Array.from(exitDigits,);
    /**
     Whether every character is a decimal digit.
     */
    const allDigits = digits.every(function isDigit(digit,) {
      return (digit >= '0') && (digit <= '9');
    },);
    if ((exitDigits.length > 0) && allDigits)
      process.exitCode = Number(exitDigits,);
  }
}

/**
 Standard input, read when the call carries any.
 */
const chunks: string[] = [];
for await (const chunk of process.stdin) {
  chunks.push(String(chunk,),);
}
/**
 Standard input text the call carried.
 */
const input = chunks.join('',);
if (input !== '') {
  await writeFile(
    join(
      state,
      'guest-ssh-last-input.txt',
    ),
    input,
  );
}
