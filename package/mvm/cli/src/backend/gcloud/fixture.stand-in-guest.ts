/**
 The far end of the stand-in for the IAP tunnel: a machine that answers the
 stand-in `ssh` over the tunnel's own standard streams.

 A stand-in written by hand: it speaks one JSON object a line, which neither
 `gcloud` nor `sshd` does, so it shows only how mvm uses the tunnel command and
 OpenSSH. It runs each command with this host's `/bin/sh` in a folder of the
 state directory and records what it ran. A tunnel ends when its machine leaves
 the world or gets another instance number, and answers nothing while a file
 `silent-<its process number>` stands, as a connection that died without a word
 does. A world's `tunnelRefusals` makes that many tunnels answer as IAP does
 for an instance it does not know yet, and its `tunnelDelayMs` holds each back.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  appendFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { createInterface, } from 'node:readline';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { withTheGuestsOwnStartFile, } from '../../fixture.a-guest-does-not-see-the-start-file-of-this-computer.ts';
import {
  runStandInGuestCommand,
  standInGuestHostPath,
} from './fixture.gcloud-guest-files.ts';
import {
  isStandInRecord,
  standInFileStands,
  standInRecordOf,
  standInText,
  standInWorld,
  STAND_IN_INSTANCE_ID,
  type StandInRecord,
} from './fixture.stand-in-values.ts';

/**
 How often a tunnel looks whether its machine still stands.
 */
const LOOK_INTERVAL_MS = 50;

/**
 Instance number of the named machine now, or empty text when none stands.

 @param state - state directory

 @param name - full machine name

 @returns the number
 */
async function instanceIdNow({
  state,
  name,
}: {
  readonly state: string;
  readonly name: string;
},): Promise<string> {
  /**
   The world's machines.
   */
  const { instances, } = await standInWorld(state,);
  /**
   The named one.
   */
  const found = (Array.isArray(instances,) ? instances : [])
    .filter(function isRecordOfOne(value: unknown,) {
      return isStandInRecord(value,);
    },)
    .find(function named(instance,) {
      return instance.name === name;
    },);
  if (found === undefined)
    return '';
  return standInText({
    name: 'id',
    record: found,
  },) || STAND_IN_INSTANCE_ID;
}

/**
 What a command printed and left.

 @param command - the command line

 @param input - its standard input

 @param folder - the folder it runs in

 @returns status and both streams
 */
async function ranCommand({
  command,
  input,
  folder,
}: {
  readonly command: string;
  readonly input: string;
  readonly folder: string;
},): Promise<StandInRecord> {
  /**
   The command's process.
   */
  const guestTmp = join(
    folder,
    'tmp',
  );
  await mkdir(
    guestTmp,
    { recursive: true, },
  );
  /**
   Child running the command line.
   */
  const child = spawn(
    '/bin/sh',
    [
      '-c',
      withTheGuestsOwnStartFile({
        command,
        folder,
      },),
    ],
    {
      cwd: folder,
      env: {
        PATH: '/usr/bin:/bin',
        TMPDIR: guestTmp,
      },
    },
  );
  /**
   Chunks of standard output.
   */
  const out: string[] = [];
  /**
   Chunks of standard error.
   */
  const err: string[] = [];
  /**
   The command's three streams.
   */
  const {
    stdin,
    stdout,
    stderr,
  } = child;
  stdout.on(
    'data',
    function printed(chunk: Buffer,) {
      out.push(chunk.toString(),);
    },
  );
  stderr.on(
    'data',
    function complained(chunk: Buffer,) {
      err.push(chunk.toString(),);
    },
  );
  // A command that reads nothing may have ended before its input is written.
  stdin.on(
    'error',
    function unread(error: unknown,) {
      process.stderr
        .write(`the command read no input: ${caughtValueText(error,)}\n`,);
    },
  );
  stdin.end(Buffer.from(
    input,
    'base64',
  ),);
  /**
   What the close event carried.
   */
  const closed: unknown[] = await once(
    child,
    'close',
  );
  /**
   Exit status.
   */
  const [code,] = closed;
  return {
    status: ((typeof code) === 'number') ? code : 255,
    stderr: err.join('',),
    stdout: out.join('',),
  };
}

/**
 Does what one request asks on the machine.

 @param request - what was asked

 @param folder - the machine's folder

 @returns what it answered
 */
async function answerRequest({
  guestFolder,
  request,
  folder,
}: {
  readonly guestFolder: string;
  readonly request: StandInRecord;
  readonly folder: string;
},): Promise<StandInRecord> {
  /**
   Folder the guest's files stand under: the pretend guest when the world
   names one, else the machine's folder of this state directory.
   */
  const targetFolder = (guestFolder === '') ? folder : guestFolder;
  await mkdir(
    targetFolder,
    { recursive: true, },
  );
  /**
   Where a sent file lands, empty for any other request.
   */
  const copyTo = standInText({
    name: 'copyTo',
    record: request,
  },);
  if (copyTo !== '') {
    /**
     The file's place in the machine's folder.
     */
    const target = (guestFolder === '')
      ? join(
        folder,
        copyTo,
      )
      : standInGuestHostPath({
        folder: guestFolder,
        guestPath: copyTo,
      },);
    await mkdir(
      dirname(target,),
      { recursive: true, },
    );
    await writeFile(
      target,
      Buffer.from(
        standInText({
          name: 'data',
          record: request,
        },),
        'base64',
      ),
    );
    return { status: 0, };
  }
  /**
   File asked back, empty for a command.
   */
  const copyFrom = standInText({
    name: 'copyFrom',
    record: request,
  },);
  if (copyFrom !== '') {
    /**
     Its bytes.
     */
    const bytes = await readFile((guestFolder === '')
      ? join(
        folder,
        copyFrom,
      )
      : standInGuestHostPath({
        folder: guestFolder,
        guestPath: copyFrom,
      },),);
    return {
      data: bytes.toString('base64',),
      status: 0,
    };
  }
  /**
   The command line.
   */
  const command = standInText({
    name: 'command',
    record: request,
  },);
  await appendFile(
    join(
      folder,
      '..',
      'guest-ran.jsonl',
    ),
    `${JSON.stringify(command,)}\n`,
  );
  if (guestFolder !== '') {
    // The detached runner's setup phase and the streamed guest scripts are stand-in workloads:
    // answering their end status here keeps the stand-in guest from needing the checkout and tools.
    if (command.includes('mvm-detached-runner',) || command.includes('mvm-run-commit-setup-phase',)) {
      return {
        status: 0,
        stderr: '',
        stdout: 'MVM1 END 0\n',
      };
    }
    if (command === 'true') {
      return {
        status: 0,
        stderr: '',
        stdout: '',
      };
    }
    if (command.includes('mvm-run-metrics',) || command.includes('base64',)) {
      return {
        status: 1,
        stderr: 'the stand-in guest has no metrics file\n',
        stdout: '',
      };
    }
    /**
     Guest command's answer.
     */
    const answer = await runStandInGuestCommand({
      command,
      folder: guestFolder,
      input: standInText({
        name: 'stdin',
        record: request,
      },),
    },);
    return {
      status: answer.status,
      stderr: answer.stderr,
      stdout: answer.stdout,
    };
  }
  return await ranCommand({
    command,
    folder,
    input: standInText({
      name: 'stdin',
      record: request,
    },),
  },);
}

/**
 Whether this tunnel is one the world says IAP refuses, counting it.

 @param state - state directory

 @param refusals - how many tunnels the world refuses

 @returns whether it is refused
 */
async function isRefused({
  state,
  refusals,
}: {
  readonly state: string;
  readonly refusals: number;
},): Promise<boolean> {
  /**
   File holding one byte for each tunnel refused so far.
   */
  const tally = join(
    state,
    'refused',
  );
  /**
   What it holds.
   */
  const refused = (await standInFileStands(tally,))
    ? await readFile(
      tally,
      'utf8',
    )
    : '';
  if (refused.length >= refusals)
    return false;
  await appendFile(
    tally,
    'x',
  );
  return true;
}

/**
 Serves one tunnel until its standard input ends or its machine is gone.

 @param state - state directory

 @param name - full machine name the tunnel was opened to

 @example
 ```ts
 await serveStandInTunnel({ state, name: 'mvm-dev' });
 ```
 */
export async function serveStandInTunnel({
  state,
  name,
}: {
  readonly state: string;
  readonly name: string;
},): Promise<void> {
  /**
   The world as the tunnel starts.
   */
  const world = await standInWorld(state,);
  /**
   Pretend guest folder the world names, empty when the world names none.
   */
  const guestFolder = standInText({
    name: 'guestFolder',
    record: world,
  },);
  /**
   Number of the machine this tunnel reaches.
   */
  const id = await instanceIdNow({
    name,
    state,
  },);
  await wait(Number(world.tunnelDelayMs ?? 0,),);
  if ((id === '') || (await isRefused({
    refusals: Number(world.tunnelRefusals ?? 0,),
    state,
  },))) {
    /**
     Warning lines of the case's length, none when it names none.
     */
    const noise = (world.tunnelRefusalNoiseCharacters === undefined)
      ? ''
      : `${'w'.repeat(Number(world.tunnelRefusalNoiseCharacters,),)}\n`;
    process.stderr
      .write(`${noise}ERROR: Error while connecting [4047: 'Failed to lookup instance'].\n${noise}`,);
    process.exitCode = 1;
    return;
  }
  await appendFile(
    join(
      state,
      'tunnels.jsonl',
    ),
    `${String(process.pid,)}\n`,
  );
  process.stdout
    .write(`${JSON.stringify({ ready: id, },)}\n`,);
  /**
   Requests arriving on standard input.
   */
  const requests = createInterface({ input: process.stdin, },);
  /**
   Ends the tunnel when its machine is no longer the one it reached.
   */
  async function look(): Promise<void> {
    if ((world.tunnelOutlivesMachine !== true) && ((await instanceIdNow({
      name,
      state,
    },)) !== id)) {
      requests.close();
      process.stdin
        .destroy();
      return;
    }
    watch.refresh();
  }
  /**
   Timer of the next look.
   */
  const watch = setTimeout(
    function lookAgain() {
      void look();
    },
    LOOK_INTERVAL_MS,
  );
  /**
   Answers one request, unless the tunnel was told to say nothing.

   @param line - the request's line
   */
  async function reply(line: string,): Promise<void> {
    /**
     The request and its number.
     */
    const {
      n,
      request,
    } = standInRecordOf(line,);
    if (await standInFileStands(join(
      state,
      `silent-${String(process.pid,)}`,
    ),))
      return;
    /**
     What the machine answered.
     */
    const answer = await answerRequest({
      folder: join(
        state,
        `guest-${id}`,
      ),
      guestFolder,
      request: isStandInRecord(request,) ? request : {},
    },);
    process.stdout
      .write(`${JSON.stringify({
        answer,
        n,
      },)}\n`,);
  }
  requests.on(
    'line',
    function asked(line,) {
      void reply(line,);
    },
  );
  await once(
    requests,
    'close',
  );
  clearTimeout(watch,);
}
