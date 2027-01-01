/**
 A PowerShell script handed over on standard input ends with the exit status it
 has when it stands on the command line. Both ways run in a real PowerShell,
 because its rules are what the short reader has to keep; no host is reached.

 A script also answers when its input never ends: OpenSSH for Windows 10.4
 sometimes hands over every byte and never says that the input ended.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { hostPowerShellCall, } from '../../../dist/final/node/index.mjs';

/**
 Scripts and what each of them shows about the way a script ends.
 */
const SCRIPTS: readonly { readonly name: string; readonly script: string }[] = [
  {
    name: 'a script that goes well',
    script: "Write-Output 'x'",
  },
  {
    name: 'an exit of its own',
    script: "Write-Output 'x'; exit 7",
  },
  {
    name: 'an exit inside a function',
    script: 'function Stop-Here { exit 3 }; Stop-Here',
  },
  {
    name: 'a thrown error',
    script: "throw 'no'",
  },
  {
    name: 'a last command that fails',
    script: "Write-Output 'x'; Get-Item '/no-such-item-of-mvm'",
  },
  {
    name: 'a command that fails before one that goes well',
    script: "Get-Item '/no-such-item-of-mvm'; Write-Output 'x'",
  },
  {
    name: 'a program that fails before a command that goes well',
    script: "sh -c 'exit 5'; Write-Output 'x'",
  },
  {
    name: 'a program that fails last',
    script: "Write-Output 'x'; sh -c 'exit 5'",
  },
  {
    name: 'a comment on the last line',
    script: "Write-Output 'x' # said",
  },
];

/**
 Milliseconds a script may take whose input never ends, before it counts as
 waiting for that end. Starting PowerShell is all such a script does.
 */
const INPUT_STAYS_OPEN_LIMIT_MS = 30_000;

/**
 Calls whose input stays open, and the exit status each script ends with.
 */
const OPEN_INPUT_CALLS: readonly { readonly input?: string; readonly name: string; readonly script: string; readonly status: string }[] = [
  {
    name: 'a script that wants no input',
    script: 'exit 7',
    status: '7',
  },
  {
    input: 'four',
    name: 'a script that reads the line it was given',
    script: 'exit ([Console]::In.ReadLine()).Length',
    status: '4',
  },
  {
    name: 'a script that asks for a line it was not given',
    script: 'exit 5 + ([Console]::In.ReadLine()).Length',
    status: '5',
  },
];

/**
 Runs PowerShell with some words and a text on its standard input.

 @param words - words of the host's command line, PowerShell's name first

 @param stdinText - text for its standard input

 @returns its exit status as text, `null` when a signal ended it
 */
async function statusOf({
  stdinText,
  words,
}: {
  readonly stdinText: string;
  readonly words: readonly string[]
},): Promise<string> {
  /**
   The PowerShell of this computer, which has another name than on a Windows host.
   */
  const child = spawn(
    'pwsh',
    words.slice(1,),
    {
      stdio: [
        'pipe',
        'ignore',
        'ignore',
      ],
    },
  );
  child.stdin
    .end(stdinText,);
  await once(
    child,
    'close',
  );
  return String(child.exitCode,);
}

/**
 Runs PowerShell with a text on a standard input that is never closed.

 @param words - words of the host's command line, PowerShell's name first

 @param stdinText - text for its standard input

 @returns its exit status as text, `null` when it still waited at the limit
 */
async function statusWithOpenInput({
  stdinText,
  words,
}: {
  readonly stdinText: string;
  readonly words: readonly string[]
},): Promise<string> {
  /**
   The PowerShell of this computer, ended when it still waits at the limit.
   */
  const child = spawn(
    'pwsh',
    words.slice(1,),
    {
      killSignal: 'SIGKILL',
      stdio: [
        'pipe',
        'ignore',
        'ignore',
      ],
      timeout: INPUT_STAYS_OPEN_LIMIT_MS,
    },
  );
  child.stdin
    .write(stdinText,);
  await once(
    child,
    'exit',
  );
  child.stdin
    .destroy();
  return String(child.exitCode,);
}

await describe({
  name: 'a script over standard input ends as on the command line',
  children: SCRIPTS.map(function endsTheSame({ name, script, },) {
    return it({
      name: `with ${name}`,
      fn: async () => {
        /**
         Status with the script on the command line, where it stands when the caller brings an input.
         */
        const onTheCommandLine = await statusOf(hostPowerShellCall({
          input: '',
          script,
        },),);
        /**
         Status with the script on standard input.
         */
        const onStandardInput = await statusOf(hostPowerShellCall({ script, },),);
        expect(onTheCommandLine,).not.toBe('null',);
        expect(onStandardInput,).toBe(onTheCommandLine,);
      },
      timeout: 60_000,
    },);
  },),
},);

await describe({
  name: 'a script answers although its input never ends',
  children: OPEN_INPUT_CALLS.map(function answers({ input, name, script, status, },) {
    return it({
      name: `with ${name}`,
      fn: async () => {
        /**
         Words and standard input of the call.
         */
        const call = hostPowerShellCall({
          ...(input === undefined ? {} : { input, }),
          script,
        },);
        expect(await statusWithOpenInput(call,),).toBe(status,);
      },
      timeout: 60_000,
    },);
  },),
},);

await describe({
  name: 'an input for a script on a Windows host',
  children: [
    it({
      name: 'is refused when it holds more than the one line a script reads',
      fn: async () => {
        expect(() => hostPowerShellCall({
          input: 'one\ntwo',
          script: 'exit 0',
        },),).toThrow('reads one line of standard input',);
        expect(hostPowerShellCall({
          input: 'one\n',
          script: 'exit 0',
        },).stdinText,).toBe('one\n',);
      },
    },),
  ],
},);
