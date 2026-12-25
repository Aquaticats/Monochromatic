/**
 Stand-in for `ssh` and `scp` against the machines the stand-in `aws` command
 holds. It runs the proxy command it is handed through `sh`, as `ssh` does, and
 then runs the guest's command with `sh` on this computer, in a folder that
 stands for the guest's files. It reaches no network.

 @module
 */

import {
  spawn,
  spawnSync,
} from 'node:child_process';
import {
  appendFile,
  copyFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { heldUntilReleased, } from '../../fixture.stand-in-hold.ts';
import { pauseStandIn, } from '../../fixture.stand-in-pause.ts';
import type {
  AwsWorld,
  MachineWorld,
} from './fixture.aws-world.ts';

/**
 Directory holding the case's state.
 */
const stateDirectory = process.env
  .MVM_FAKE_AWS_DIR
  ?? '';

/**
 Which program this stands for, then its words.
 */
const [
  tool = '',
  ...argv
] = process.argv
  .slice(2,);

if (tool === 'hold') {
  // Stands for the Session Manager plugin that outlives `ssh`: it keeps the stream it was handed until released.
  await heldUntilReleased(stateDirectory,);
  await writeFile(
    join(
      stateDirectory,
      'holder-ended',
    ),
    '',
  );
  process.exit(0,);
}

/**
 Folder standing for the guest's files.
 */
const guest = join(
  stateDirectory,
  'guest',
);

await pauseStandIn();
await appendFile(
  join(
    stateDirectory,
    'ssh-calls.jsonl',
  ),
  `${JSON.stringify({
    argv,
    shell: process.env
      .SHELL,
    tool,
  },)}\n`,
);
await mkdir(
  guest,
  { recursive: true, },
);

/**
 The case's world.
 */
const parsed: unknown = JSON.parse(await readFile(
  join(
    stateDirectory,
    'world.json',
  ),
  'utf8',
),);
if (!isRecord(parsed,))
  throw new Error('the stand-in world file holds no world',);
/**
 What the case says of machines.
 */
const machines: MachineWorld = (parsed as AwsWorld).machines ?? {};

/**
 The proxy command among the options.
 */
const proxy = argv.find(function isProxy(word,) {
  return word.startsWith('ProxyCommand=',);
},)
  ?.slice('ProxyCommand='.length,) ?? '';

/**
 Word naming the machine: `account@id` for `ssh`, `account@id:path` for `scp`.
 */
const remote = argv.find(function isRemote(word,) {
  return word.startsWith('ubuntu@i-',);
},) ?? '';

/**
 The machine's id.
 */
const id = remote.slice('ubuntu@'.length,)
  .split(':',)[0] ?? '';

/**
 The connection: the proxy command with `ssh`'s own replacements, run by `sh`.
 */
const carried = spawnSync(
  '/bin/sh',
  [
    '-c',
    proxy.replaceAll(
      '%%',
      '\u0000',
    )
      .replaceAll(
        '%h',
        id,
      )
      .replaceAll(
        '%p',
        '22',
      )
      .replaceAll(
        '\u0000',
        '%',
      ),
  ],
  { encoding: 'utf8', },
);

if (machines.guest === 'held-by-a-firewall') {
  // The words OpenSSH 10.6 wrote on 2026-12-25 when a firewall held the plugin.
  process.stderr
    .write('Connection timed out during banner exchange\n',);
  process.exitCode = 255;
}
else if ((carried.status !== 0) || (machines.guest === 'never-answers')) {
  process.stderr
    .write(`${carried.stderr}kex_exchange_identification: Connection closed by remote host\nConnection closed by UNKNOWN port 65535\n`,);
  process.exitCode = 255;
}
else if (tool === 'scp') {
  /**
   Source and destination, the last two words.
   */
  const [
    from = '',
    to = '',
  ] = argv.slice(-2,);
  /**
   Where a word of `scp` stands on this computer.

   @param word - local path or `account@id:path`

   @returns the file
   */
  function placeOf(word: string,): string {
    return word.startsWith('ubuntu@i-',)
      ? join(
        guest,
        basename(word.slice(word.indexOf(':',) + 1,),),
      )
      : word;
  }
  await copyFile(
    placeOf(from,),
    placeOf(to,),
  );
}
else {
  if (machines.leavesProcess === true) {
    spawn(
      process.execPath,
      [
        import.meta.filename,
        'hold',
      ],
      {
        detached: true,
        stdio: [
          'ignore',
          'ignore',
          'inherit',
        ],
      },
    )
      .unref();
  }
  /**
   The guest's command, the last word.
   */
  const command = argv.at(-1,) ?? '';
  if (command.includes('mvm-end.timer',)) {
    if (machines.guest === 'no-end-timer')
      process.exitCode = 3;
    else {
      process.stdout
        .write('us-east-1a',);
    }
  }
  else {
    process.exitCode = spawnSync(
      '/bin/sh',
      [
        '-c',
        command,
      ],
      {
        cwd: guest,
        env: { PATH: '/usr/bin:/bin', },
        stdio: 'inherit',
      },
    )
      .status ?? 255;
  }
}
