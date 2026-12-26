/**
 Stand-in for the local `ssh` that reaches a macOS guest through the Mac: logs
 each call, answers the key-install command, the SSH probe, a paragraph of
 command output and a pulled file's base64 text. Nothing here is a capture of
 OpenSSH; no claim about real behaviour rests on it.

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
 Command text of the guest call, the last argument ssh passes.
 */
const command = args.at(-1) ?? '';

await appendFile(
  join(
    state,
    'guest-ssh-calls.jsonl',
  ),
  `${JSON.stringify(args)}\n`,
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
if (command.includes('KEY_INSTALLED',)) {
  if (failKeyInstall) {
    process.stderr
      .write('the guest refused the key\n',);
    process.exitCode = 1;
  }
  else
    process.stdout
      .write('KEY_INSTALLED\n',);
}
else if (command.includes('shutdown',))
  process.stdout
    .write('',);
else if (command.includes('base64 <'))
  process.stdout
    .write('cHVsbGVk\n',);
else if (command.includes('echo'))
  process.stdout
    .write('hello\n',);

/**
 Standard input, read when the call carries any.
 */
const chunks: string[] = [];
for await (const chunk of process.stdin) {
  chunks.push(String(chunk,));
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
