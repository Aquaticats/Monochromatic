/**
 The far end of the stand-in for the IAP tunnel: a machine that answers the
 stand-in `ssh` over the tunnel's own standard streams.

 A stand-in written by hand: it speaks one JSON object a line, which neither
 `gcloud` nor `sshd` does, so it shows only how mvm uses the tunnel command and
 OpenSSH. It runs each command with this host's `/bin/sh` in a folder of the
 state directory and records what it ran. A tunnel ends when its machine leaves
 the world or gets another instance number, and answers nothing while a file
 `silent-<its process number>` stands, as a connection that died without a word
 does.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  appendFile,
  mkdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { createInterface, } from 'node:readline';

/**
 One machine of the world as this file reads it.
 */
type GuestInstance = {
  readonly name: string;
  readonly id?: string;
};

/**
 One request the stand-in `ssh` or `scp` sends.
 */
export type GuestRequest = {
  readonly command?: string;
  readonly stdin?: string;
  readonly copyTo?: string;
  readonly copyFrom?: string;
  readonly data?: string;
};

/**
 One answer the machine gives.
 */
export type GuestAnswer = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly data?: string;
};

/**
 Instance number the listing gives a machine the world names none for.
 */
export const STAND_IN_INSTANCE_ID = '1234567890123456789';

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
  const world = JSON.parse(await readFile(
    join(
      state,
      'world.json',
    ),
    'utf8',
  ),) as { readonly instances?: readonly GuestInstance[]; };
  /**
   The named one.
   */
  const found = (world.instances ?? []).find(function named(instance,) {
    return instance.name === name;
  },);
  return (found === undefined) ? '' : (found.id ?? STAND_IN_INSTANCE_ID);
}

/**
 Does what one request asks on the machine.

 @param request - what was asked

 @param folder - the machine's folder

 @returns what it answered
 */
async function answerRequest({
  request,
  folder,
}: {
  readonly request: GuestRequest;
  readonly folder: string;
},): Promise<GuestAnswer> {
  await mkdir(
    folder,
    { recursive: true, },
  );
  if (request.copyTo !== undefined) {
    /**
     Where the file lands.
     */
    const target = join(
      folder,
      request.copyTo,
    );
    await mkdir(
      dirname(target,),
      { recursive: true, },
    );
    await writeFile(
      target,
      Buffer.from(
        request.data ?? '',
        'base64',
      ),
    );
    return {
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  if (request.copyFrom !== undefined) {
    return {
      data: (await readFile(join(
        folder,
        request.copyFrom,
      ),)).toString('base64',),
      status: 0,
      stderr: '',
      stdout: '',
    };
  }
  await appendFile(
    join(
      folder,
      '..',
      'guest-ran.jsonl',
    ),
    `${JSON.stringify(request.command,)}\n`,
  );
  return await new Promise<GuestAnswer>(function run(resolve,) {
    /**
     The command's process.
     */
    const child = spawn(
      '/bin/sh',
      [
        '-c',
        request.command ?? '',
      ],
      {
        cwd: folder,
        env: { PATH: '/usr/bin:/bin', },
      },
    );
    /**
     What the command printed.
     */
    const printed = {
      stderr: '',
      stdout: '',
    };
    child.stdout
      .on(
        'data',
        function out(chunk: Buffer,) {
          printed.stdout += chunk.toString();
        },
      );
    child.stderr
      .on(
        'data',
        function err(chunk: Buffer,) {
          printed.stderr += chunk.toString();
        },
      );
    child.stdin
      .end(Buffer.from(
        request.stdin ?? '',
        'base64',
      ),);
    child.on(
      'close',
      function closed(code,) {
        resolve({
          ...printed,
          status: code ?? 255,
        },);
      },
    );
  },);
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
   Number of the machine this tunnel reaches.
   */
  const id = await instanceIdNow({
    name,
    state,
  },);
  if (id === '') {
    process.stderr
      .write("ERROR: Error while connecting [4047: 'Failed to lookup instance'].\n",);
    process.exitCode = 1;
    return;
  }
  await appendFile(
    join(
      state,
      'tunnels.jsonl',
    ),
    `${JSON.stringify(process.pid,)}\n`,
  );
  process.stdout
    .write(`${JSON.stringify({ ready: id, },)}\n`,);
  /**
   Ends this process when its machine is no longer the one it reached.
   */
  const watch = setInterval(
    async function gone() {
      if ((await instanceIdNow({
        name,
        state,
      },)) !== id) {
        process.exit(0,);
      }
    },
    50,
  );
  for await (const line of createInterface({ input: process.stdin, },)) {
    /**
     One request and its number.
     */
    const {
      n,
      request,
    } = JSON.parse(line,) as {
      readonly n: number;
      readonly request: GuestRequest;
    };
    try {
      await stat(join(
        state,
        `silent-${String(process.pid,)}`,
      ),);
      continue;
    }
    catch {
      // No file: the tunnel answers.
    }
    void (async function reply(): Promise<void> {
      process.stdout
        .write(`${JSON.stringify({
          answer: await answerRequest({
            folder: join(
              state,
              `guest-${id}`,
            ),
            request,
          },),
          n,
        },)}\n`,);
    })();
  }
  clearInterval(watch,);
}
