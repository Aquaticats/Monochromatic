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
 Whether the state asks the stand-in to refuse key installation.
 */
const failKeyInstall = await (async function check(): Promise<boolean> {
  try {
    await readFile(
      join(
        state,
        'fail-key-install',
      ),
    );
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
})();
if (script.includes('KEY_INSTALLED',)) {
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
  const tryBody = /try \{\n([\s\S]*?)\nif \(\$null -ne \$LASTEXITCODE\)/u.exec(script,);
  /**
   First explicit whole-line exit status the command body carries, when one does.
   */
  const exitMatch = /^exit (\d+)\s*$/mu.exec(tryBody?.[1] ?? '',);
  if (exitMatch !== null)
    process.exitCode = Number(exitMatch[1],);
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
