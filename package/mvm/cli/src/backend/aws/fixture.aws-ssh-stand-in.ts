/**
 Stand-in for `ssh` and `scp` against the machines the stand-in `aws` command
 holds. It runs the proxy command it is handed through `sh`, as `ssh` does, and
 then runs the guest's command with `sh` on this computer, in a folder that
 stands for the guest's files. It reaches no network.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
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
import { setTimeout as delay, } from 'node:timers/promises';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { withTheGuestsOwnStartFile, } from '../../fixture.a-guest-does-not-see-the-start-file-of-this-computer.ts';
import { heldUntilReleased, } from '../../fixture.stand-in-hold.ts';
import { pauseStandIn, } from '../../fixture.stand-in-pause.ts';
import {
  answerStandInGuestCommand,
  answerStandInGuestCopy,
  answerStandInGuestPush,
} from '../gcloud/fixture.gcloud-guest-files.ts';
import {
  setStandInMachinesState,
  standInMachines,
} from './fixture.aws-machines-stand-in.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 How long the plugin that never ends by itself stays: one hour, far above the ten seconds a test gives it to go.
 */
const LONGER_THAN_ANY_TEST_MS = 3_600_000;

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

/**
 What a started program answered.
 */
type ProgramAnswer = {
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
};

/**
 Runs a program and answers once it has exited, with both streams.

 @param args - its words

 @param command - program to start

 @param options - working folder, environment and whether the streams are inherited

 @returns its status and streams
 */
async function runProgram({
  args,
  command,
  options = {},
}: {
  readonly args: readonly string[];
  readonly command: string;
  readonly options?: {
    readonly cwd?: string;
    readonly env?: Readonly<Record<string, string>>;
    readonly inherit?: boolean;
  };
},): Promise<ProgramAnswer> {
  /**
   Process started.
   */
  const child = spawn(
    command,
    [...args,],
    {
      cwd: options.cwd,
      env: options.env ?? process.env,
      stdio: (options.inherit === true)
        ? 'inherit'
        : [
          'ignore',
          'pipe',
          'pipe',
        ],
    },
  );
  /**
   Standard output read.
   */
  const stdout: string[] = [];
  /**
   Standard error read.
   */
  const stderr: string[] = [];
  /**
   Standard output of the started program, when piped.
   */
  const out = child.stdout;
  if (out !== null) {
    out.addListener(
      'data',
      function onStdout(chunk: Buffer,) {
        stdout.push(String(chunk,),);
      },
    );
  }
  /**
   Standard error of the started program, when piped.
   */
  const err = child.stderr;
  if (err !== null) {
    err.addListener(
      'data',
      function onStderr(chunk: Buffer,) {
        stderr.push(String(chunk,),);
      },
    );
  }
  /**
   Values of the close event: exit status and signal.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  return {
    stderr: stderr.join('',),
    status: ((typeof closed[0]) === 'number') ? closed[0] : 255,
    stdout: stdout.join('',),
  };
}

/**
 Starts the process standing for the Session Manager plugin that outlives `ssh`.

 @param kind - which stand-in to start

 @returns the started process
 */
function startPlugin(kind: string,): ChildProcess {
  /**
   Plugin process.
   */
  const plugin = spawn(
    STAND_IN_RUNTIME,
    [
      import.meta.filename,
      kind,
    ],
    {
      stdio: [
        'ignore',
        'ignore',
        'inherit',
      ],
    },
  );
  plugin.unref();
  return plugin;
}

/**
 Waits until the stand-in plugin says it runs, so a case sees it before ssh ends.

 @returns the plugin's process number, which the plugin wrote
 */
async function pluginPid(): Promise<number> {
  /**
   File the plugin writes its number into.
   */
  const file = join(
    stateDirectory,
    'plugin.pid',
  );
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one look at the file at a time
      const text = await readFile(
        file,
        'utf8',
      );
      if (text.trim() !== '')
        return Number(text.trim(),);
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT')))
        throw error;
    }
    // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
    await delay(10,);
  }
}

/**
 Waits until a file stands, so a case never reads it before it is written.

 @param file - file waited for
 */
async function waitForFile(file: string,): Promise<void> {
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one look at the file at a time
      await access(file,);
      return;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT')))
        throw error;
    }
    // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
    await delay(10,);
  }
}

/**
 Whether this case's guest connection ends before the command runs.

 @param machines - the case's machine scenario

 @returns whether the stand-in connection ends with status 255
 */
function endsConnection(machines: Readonly<Record<string, unknown>>,): boolean {
  return (machines.guest === 'spot-taken-back')
    || (machines.guest === 'ended-by-timer')
    || (machines.guest === 'connection-breaks');
}

/**
 Where a word of `scp` stands on this computer.

 @param guest - folder standing for the guest's files

 @param word - local path or `account@id:path`

 @returns the file
 */
function placeOf({
  guest,
  word,
}: {
  readonly guest: string;
  readonly word: string;
},): string {
  return word.startsWith('ubuntu@i-',)
    ? join(
      guest,
      basename(word.slice(word.indexOf(':',) + 1,),),
    )
    : word;
}

/**
 Runs the stand-in as `ssh` or `scp`.
 */
async function main(): Promise<void> {
  /**
   Folder standing for the guest's files.
   */
  const guest = join(
    stateDirectory,
    'guest',
  );

  await pauseStandIn();
  await writeFile(
    join(
      stateDirectory,
      'ssh.pid',
    ),
    String(process.pid,),
  );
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
  const machines: Readonly<Record<string, unknown>> = isRecord(parsed.machines,)
    ? parsed.machines
    : {};
  /**
   Folder standing for the guest's files, when the case names one.
   */
  const guestFolder = ((typeof parsed.guestFolder) === 'string')
    ? parsed.guestFolder
    : undefined;

  /**
   The proxy command among the options.
   */
  const proxy = argv.find(function isProxy(word,) {
    return word.startsWith('ProxyCommand=',);
  },)
    ?.slice('ProxyCommand='.length,)
    ?? '';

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
    .split(':',)[0]
    ?? '';
  /**
   Whether this case's machine is taken back by Amazon just after its command,
   and this call is not that command's own connection.
   */
  if (machines.guest === 'spot-taken-back-after-command') {
    /**
     The machine this call reaches, when Amazon still lists it.
     */
    const machine = (await standInMachines(stateDirectory,))
      .find(function sameId(candidate,) {
        return candidate.id === id;
      },);
    if ((machine !== undefined)
      && ((machine.state !== 'running') && (machine.state !== 'pending'))) {
      process.stderr
        .write('client_loop: send disconnect: Broken pipe\n',);
      process.exitCode = 255;
      return;
    }
  }

  /**
   The connection: the proxy command with `ssh`'s own replacements, run by `sh`.
   */
  const carried = await runProgram({
    args: [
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
    command: '/bin/sh',
  },);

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
    if (guestFolder !== undefined) {
      await (to.startsWith('ubuntu@i-',)
        ? answerStandInGuestPush({
          destination: to,
          folder: guestFolder,
          source: from,
        },)
        : answerStandInGuestCopy({
          destination: to,
          folder: guestFolder,
          source: from,
        },));
    }
    else {
      await copyFile(
        placeOf({
          guest,
          word: from,
        },),
        placeOf({
          guest,
          word: to,
        },),
      );
    }
  }
  else {
    if ((machines.leavesProcess === true) || (machines.pluginNeverEnds === true)) {
      startPlugin((machines.pluginNeverEnds === true) ? 'hold-forever' : 'hold',);
      if (machines.pluginNeverEnds === true) {
        await pluginPid();
        await waitForFile(join(
          stateDirectory,
          'plugin.pid',
        ),);
      }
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
    else if (endsConnection(machines,)) {
      if (machines.guest === 'spot-taken-back') {
        await setStandInMachinesState({
          spotStatus: 'instance-terminated-no-capacity',
          state: 'shutting-down',
          stateDirectory,
          stateReason: 'Server.SpotInstanceTermination',
        },);
      }
      else if (machines.guest === 'ended-by-timer') {
        await setStandInMachinesState({
          state: 'shutting-down',
          stateDirectory,
          stateReason: 'Client.InstanceInitiatedShutdown',
        },);
      }
      if ((machines.guest === 'connection-breaks')
        && (machines.describeFailsAfterCommand !== undefined)
        && ((typeof machines.describeFailsAfterCommand) === 'number')
        && (machines.describeFailsAfterCommand > 0)) {
        await writeFile(
          join(
            stateDirectory,
            'amazon-describe-fails',
          ),
          String(machines.describeFailsAfterCommand,),
        );
      }
      process.stderr
        .write('client_loop: send disconnect: Broken pipe\n',);
      process.exitCode = 255;
    }
    else if (guestFolder !== undefined) {
      /**
       Folder of the guest's own stand-in programs, such as `git`.
       */
      const guestBin = join(
        guestFolder,
        'bin',
      );
      if (command.includes('mvm-aws-bake-clear',))
        await writeFile(
          join(
            stateDirectory,
            'aws-clearing-ran',
          ),
          '',
        );
      else if (command.includes('/opt/mvm-dev-tools/manifest',))
        await writeFile(
          join(
            stateDirectory,
            'aws-bake-recipe-ran',
          ),
          '',
        );
      else {
        await answerStandInGuestCommand({
          // The guest script resets PATH to the fixed tool folders; its own bin
          // folder goes first so the stand-in `git` wins over the host's.
          command: command.replaceAll(
            'export PATH=/usr/local/bin',
            `export PATH=${guestBin}:/usr/local/bin`,
          ),
          folder: guestFolder,
        },);
        if ((machines.guest === 'spot-taken-back-after-command')
          && ((command.includes('mvm_command_status_path=',)
            || command.includes('command_started=1',)))
          && (!command.includes('mvm-run-commit-setup-phase',))) {
          /**
           Marker that the one machine of this scenario was already taken back.
           */
          const vanished = join(
            stateDirectory,
            'guest-vanished-after-command',
          );
          /**
           Whether the marker already stood from an earlier machine of this case.
           */
          let already = true;
          try {
            await access(vanished,);
          }
          catch (error: unknown) {
            if (!(Error.isError(error,) && ('code' in error)
              && (error.code === 'ENOENT')))
              throw error;
            already = false;
          }
          if (!already) {
            await writeFile(
              vanished,
              '',
            );
            await setStandInMachinesState({
              spotStatus: 'instance-terminated-no-capacity',
              state: 'shutting-down',
              stateDirectory,
              stateReason: 'Server.SpotInstanceTermination',
            },);
          }
        }
      }
    }
    else {
      /**
       What the guest's command answered.
       */
      const answer = await runProgram({
        args: [
          '-c',
          withTheGuestsOwnStartFile({
            command,
            folder: guest,
          },),
        ],
        command: '/bin/sh',
        options: {
          cwd: guest,
          env: { PATH: '/usr/bin:/bin', },
          inherit: true,
        },
      },);
      process.exitCode = answer.status;
    }
  }
}

if ((tool === 'hold') || (tool === 'hold-forever')) {
  if (tool === 'hold-forever') {
    await writeFile(
      join(
        stateDirectory,
        'plugin.pid',
      ),
      String(process.pid,),
    );
    // Stays far longer than any test waits, so in a test only a signal or the end of the group it stands in ends it.
    await delay(LONGER_THAN_ANY_TEST_MS,);
  }
  else {
    // Stands for the Session Manager plugin that outlives `ssh` and keeps the stream until released.
    await heldUntilReleased(stateDirectory,);
    await writeFile(
      join(
        stateDirectory,
        'plugin.pid',
      ),
      String(process.pid,),
    );
    await writeFile(
      join(
        stateDirectory,
        'holder-ended',
      ),
      '',
    );
    process.exitCode = 0;
  }
}
else {
  await main();
}
