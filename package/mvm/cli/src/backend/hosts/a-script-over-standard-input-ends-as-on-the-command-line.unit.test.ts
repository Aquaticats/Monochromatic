/**
 A PowerShell script handed over on standard input ends with the exit status it
 has when it stands on the command line. Both ways run in a real PowerShell,
 because its rules are what the short reader has to keep; no host is reached.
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
