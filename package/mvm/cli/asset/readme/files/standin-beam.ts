#!/usr/bin/env node
/**
 Stand-in for `beam` in the README recordings: answers the recorded VM
 requests with invented state, saying so on standard error and in JSON.

 @module
 */

import {
  access,
  mkdir,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import process from 'node:process';
/**
 Notice every run writes on standard error and puts into its JSON answers.
 */
const STAND_IN = 'beam (stand-in): sample answers for this recording';
/**
 Values the stand-in reads and answers.
 */
const setup = {
  state: `${homedir()}/.cache/beam-standin.json`,
  machine: '{"name":"mvm-dev-01",'
    + '"spec":{"cpu":4000,"cpu_tier":"spot",'
    + '"disk_size":"53687091200","memory":8192},'
    + `"stand_in":${JSON.stringify(STAND_IN,)},`
    + '"status":"running"}',
  listWords: '--no-input\u0000--json\u0000vm\u0000list',
  templateWords: '--no-input\u0000--json\u0000vm\u0000template\u0000list',
  newWords: '--no-input\u0000--json\u0000vm\u0000new\u0000--cpu\u00004\u0000--memory\u00008192\u0000--cpu-tier\u0000spot\u0000--no-desktop\u0000--no-ssh\u0000--ttl\u0000900\u0000--idle-action\u0000pause\u0000--auto-resume\u0000mvm-dev-01',
  execWords: '--no-input\u0000--json\u0000vm\u0000exec\u0000--cwd\u0000/root\u0000mvm-dev-01\u0000--\u0000sh\u0000-c\u0000echo hello from dev-01',
  rmWords: '--no-input\u0000--json\u0000vm\u0000rm\u0000mvm-dev-01',
};
/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);
/**
 Reports a request the stand-in does not answer and ends.
 */
function fail(): never {
  process.stderr
    .write(`${STAND_IN}: unexpected request: ${args.join(' ',)}\n`,);
  process.exit(2,);
}
/**
 Whether the invented home holds the machine.
 */
const hasMachine = await (async function statePresent(): Promise<boolean> {
  try {
    await access(setup.state,);
    return true;
  }
  catch (error: unknown) {
    if ((Error.isError(error,))
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
})();
if (args.join('\u0000',) === setup.listWords) {
  process.stdout
    .write(`${hasMachine ? `[${setup.machine}]` : '[]'}\n`,);
}
else if (args.join('\u0000',) === setup.templateWords) {
  process.stdout
    .write('[]\n',);
}
else if (args.join('\u0000',) === setup.newWords) {
  if (hasMachine)
    fail();
  await mkdir(
    `${homedir()}/.cache`,
    { recursive: true, },
  );
  await writeFile(
    setup.state,
    `${STAND_IN}\n`,
  );
  process.stdout
    .write(`${setup.machine}\n`,);
}
else if (args.join('\u0000',) === setup.execWords) {
  if (!hasMachine)
    fail();
  process.stdout
    .write(`{"exit_code":0,"stderr":"","stand_in":${JSON.stringify(STAND_IN,)},"stdout":"hello from dev-01\\n"}\n`,);
}
else if (args.join('\u0000',) === setup.rmWords) {
  if (!hasMachine)
    fail();
  await unlink(setup.state,);
  process.stdout
    .write(`{"removed":true,"stand_in":${JSON.stringify(STAND_IN,)}}\n`,);
}
else
  fail();
