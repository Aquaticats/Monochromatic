/**
 Stand-in for the `ssh` and `scp` commands, for the kept connection's tests.

 A stand-in written by hand, modelling what mvm relies on in OpenSSH's
 `ssh_config` and `mux.c`: `ControlMaster=auto` with `ControlPersist` leaves a
 process listening on `ControlPath` that ends after that many idle seconds;
 `-O exit` and `-O stop` speak to it; a client that cannot use it, or loses it
 before an answer, connects by its own `ProxyCommand`; a session the server will
 not open is refused with `session request failed`. The far end is
 `fixture.stand-in-guest.ts`. Nothing here is a capture of OpenSSH, so no claim
 about real behaviour rests on it.

 Words: `ssh|scp` then the program's own. `serve <socket> <seconds> <proxy>
 <host>` is the process left behind.

 @module
 */

import {
  spawn,
  type ChildProcessByStdio,
} from 'node:child_process';
import {
  appendFile,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  createConnection,
  createServer,
  type Socket,
} from 'node:net';
import { join, } from 'node:path';
import { createInterface, } from 'node:readline';
import type {
  Readable,
  Writable,
} from 'node:stream';

import type {
  GuestAnswer,
  GuestRequest,
} from './fixture.stand-in-guest.ts';

/**
 State directory shared with the stand-in `gcloud`.
 */
const state = process.env
  .MVM_FAKE_GCLOUD_DIR ?? '';

/**
 Flags that take the next word as their value.
 */
const FLAGS_WITH_VALUE: readonly string[] = [
  '-E',
  '-F',
  '-O',
  '-i',
  '-o',
];

/**
 One tunnel a `ProxyCommand` opened.
 */
type Tunnel = {
  readonly id: string;
  readonly ask: (request: GuestRequest,) => Promise<GuestAnswer>;
  readonly ended: Promise<void>;
  readonly close: () => void;
};

/**
 What `sshd`'s `MaxSessions` is in this world.
 */
async function maxSessions(): Promise<number> {
  /**
   The world.
   */
  const world = JSON.parse(await readFile(
    join(
      state,
      'world.json',
    ),
    'utf8',
  ),) as { readonly maxSessions?: number; };
  return world.maxSessions ?? 10;
}

/**
 Runs a `ProxyCommand` and reads the far end's host key.

 @param proxy - the command, as `$SHELL -c` reads it

 @param host - host the client names, `compute.<instance number>`

 @returns the tunnel, or the words of the failure
 */
async function openTunnel({
  proxy,
  host,
}: {
  readonly proxy: string;
  readonly host: string;
},): Promise<Tunnel | string> {
  /**
   The proxy process.
   */
  const child: ChildProcessByStdio<Writable, Readable, null> = spawn(
    '/bin/sh',
    [
      '-c',
      `exec ${proxy.replaceAll(
        '%%',
        '%',
      )}`,
    ],
    {
      stdio: [
        'pipe',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   Requests waiting for their answer.
   */
  const waiting = new Map<number, (answer: GuestAnswer,) => void>();
  /**
   Lines the far end writes.
   */
  const lines = createInterface({ input: child.stdout, },)[Symbol.asyncIterator]();
  /**
   Its first line.
   */
  const first = await lines.next();
  if (first.done === true)
    return 'Connection closed by UNKNOWN port 65535';
  /**
   Instance number the far end shows as its host key.
   */
  const { ready, } = JSON.parse(first.value,) as { readonly ready: string; };
  if (host !== `compute.${ready}`) {
    child.kill();
    return 'Host key verification failed.';
  }
  /**
   Settles when the tunnel ends.
   */
  const ended = (async function read(): Promise<void> {
    for await (const line of { [Symbol.asyncIterator]: () => lines, }) {
      /**
       One answer and its number.
       */
      const {
        n,
        answer,
      } = JSON.parse(line,) as {
        readonly n: number;
        readonly answer: GuestAnswer;
      };
      waiting.get(n,)?.(answer,);
      waiting.delete(n,);
    }
  })();
  /**
   Number of the next request.
   */
  const next = { n: 0, };
  return {
    ask: async function ask(request,) {
      next.n += 1;
      return await new Promise<GuestAnswer>(function sent(resolve,) {
        waiting.set(
          next.n,
          resolve,
        );
        child.stdin
          .write(`${JSON.stringify({
            n: next.n,
            request,
          },)}\n`,);
      },);
    },
    close: function close() {
      child.kill();
    },
    ended,
    id: ready,
  };
}

/**
 Writes one object as a line to a socket.
 */
function say({
  socket,
  message,
}: {
  readonly socket: Socket;
  readonly message: unknown;
},): void {
  socket.write(`${JSON.stringify(message,)}\n`,);
}

/**
 The process `ControlPersist` leaves behind.
 */
async function serve([
  path = '',
  seconds = '',
  proxy = '',
  host = '',
]: readonly string[],): Promise<void> {
  /**
   Its one tunnel.
   */
  const tunnel = await openTunnel({
    host,
    proxy,
  },);
  if ((typeof tunnel) === 'string') {
    process.stdout
      .write(`${tunnel}\n`,);
    process.exit(255,);
  }
  /**
   Sessions open now and whether new ones are taken.
   */
  const held = {
    sessions: 0,
    idle: setTimeout(
      function unused() {},
      0,
    ),
  };
  /**
   Ends this process with its tunnel.
   */
  async function end(): Promise<void> {
    await rm(
      path,
      { force: true, },
    );
    (tunnel as Tunnel).close();
    process.exit(0,);
  }
  /**
   Starts the idle time again.
   */
  function rest(): void {
    clearTimeout(held.idle,);
    if (held.sessions === 0) {
      held.idle = setTimeout(
        end,
        Number(seconds,) * 1000,
      );
    }
  }
  /**
   Listens for clients.
   */
  const server = createServer(function client(socket,) {
    createInterface({ input: socket, },)
      .on(
        'error',
        function lost() {},
      )
      .on(
        'line',
        async function asked(line,) {
          /**
           What the client asks.
           */
          const {
            op,
            request,
          } = JSON.parse(line,) as {
            readonly op: string;
            readonly request?: GuestRequest;
          };
          if (op === 'exit') {
            say({
              message: {},
              socket,
            },);
            await end();
          }
          if (op === 'stop') {
            server.close();
            say({
              message: {},
              socket,
            },);
            return;
          }
          if (held.sessions >= (await maxSessions())) {
            say({
              message: { refused: true, },
              socket,
            },);
            return;
          }
          held.sessions += 1;
          clearTimeout(held.idle,);
          /**
           What the machine answered.
           */
          const answer = await (tunnel as Tunnel).ask(request ?? {},);
          held.sessions -= 1;
          rest();
          say({
            message: { answer, },
            socket,
          },);
        },
      );
    socket.on(
      'error',
      function lost() {},
    );
  },);
  server.once(
    'error',
    function taken() {
      // As OpenSSH does when another process holds the socket already: go on
      // without one.
      process.stdout
        .write('up\n',);
      (tunnel as Tunnel).close();
      process.exit(0,);
    },
  );
  server.listen(
    path,
    function up() {
      process.stdout
        .write('up\n',);
      rest();
    },
  );
  await (tunnel as Tunnel).ended;
  await end();
}

/**
 Sends one message to the process behind a socket.

 @returns its reply, or nothing when the socket takes no client or the process
 ended before replying
 */
async function viaSocket({
  path,
  message,
}: {
  readonly path: string;
  readonly message: unknown;
},): Promise<{
  readonly answer?: GuestAnswer;
  readonly refused?: boolean;
} | undefined> {
  return await new Promise(function talk(resolve,) {
    /**
     Connection to the socket.
     */
    const socket = createConnection(path,);
    socket.once(
      'error',
      function none() {
        resolve(undefined,);
      },
    );
    socket.once(
      'close',
      function closed() {
        resolve(undefined,);
      },
    );
    createInterface({ input: socket, },)
      // The interface repeats the socket's error, which is answered above.
      .on(
        'error',
        function answered() {},
      )
      .once(
        'line',
        function replied(line,) {
          resolve(JSON.parse(line,) as { readonly answer?: GuestAnswer; },);
          socket.end();
        },
      );
    socket.once(
      'connect',
      function send() {
        say({
          message,
          socket,
        },);
      },
    );
  },);
}

/**
 Starts the process behind a socket and waits until it listens.

 @returns empty text, or the words of its failure
 */
async function startServer(words: readonly string[],): Promise<string> {
  /**
   The process, leader of its own session as `ControlPersist`'s is.
   */
  const child = spawn(
    process.execPath,
    [
      import.meta.filename,
      'serve',
      ...words,
    ],
    {
      detached: true,
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   Its first line.
   */
  const first = await createInterface({ input: child.stdout, },)[Symbol.asyncIterator]()
    .next();
  child.stdout
    .destroy();
  child.unref();
  if (first.value === 'up')
    return '';
  return String(first.value,);
}

/**
 The client: `ssh` or `scp`.
 */
async function client({
  program,
  words,
}: {
  readonly program: string;
  readonly words: readonly string[];
},): Promise<void> {
  await appendFile(
    join(
      state,
      'ssh-calls.jsonl',
    ),
    `${JSON.stringify([
      program,
      ...words,
    ],)}\n`,
  );
  /**
   Flags and their values, `-o` settings by name, and the other words.
   */
  const flags = new Map<string, string>();
  /**
   Words that are no flag.
   */
  const operands: string[] = [];
  for (let index = 0; index < words.length; index += 1) {
    /**
     Word at the cursor.
     */
    const word = words[index] ?? '';
    if (word === '--') {
      operands.push(...words.slice(index + 1,),);
      break;
    }
    if (FLAGS_WITH_VALUE.includes(word,)) {
      index += 1;
      /**
       The flag's value.
       */
      const value = words[index] ?? '';
      if (word === '-o') {
        flags.set(
          value.slice(
            0,
            value.indexOf('=',),
          ),
          value.slice(value.indexOf('=',) + 1,),
        );
      }
      else {
        flags.set(
          word,
          value,
        );
      }
    }
    else if (!word.startsWith('-',)) {
      operands.push(word,);
    }
  }
  /**
   Writes the client's own message where `-E` says.
   */
  async function complain(text: string,): Promise<void> {
    /**
     File of `-E`, when given.
     */
    const log = flags.get('-E',);
    if (log === undefined) {
      process.stderr
        .write(`${text}\n`,);
    }
    else {
      await appendFile(
        log,
        `${text}\n`,
      );
    }
  }
  /**
   Socket of this call, or empty text.
   */
  const controlPath = flags.get('ControlPath',) ?? 'none';
  /**
   Socket to use.
   */
  const path = (controlPath === 'none') ? '' : controlPath;
  /**
   Operation of `-O`.
   */
  const operation = flags.get('-O',);
  if (operation !== undefined) {
    process.exitCode = ((await viaSocket({
      message: { op: operation, },
      path,
    },)) === undefined)
      ? 255
      : 0;
    return;
  }
  /**
   Both ends of an `scp`.
   */
  const [source = '', target = '',] = operands;
  /**
   Whether an `scp` sends a file to the machine.
   */
  const pushing = target.includes(':',);
  /**
   The word naming the machine.
   */
  const destination = (program === 'ssh')
    ? source
    : (pushing ? target : source).split(':',)[0] ?? '';
  /**
   Host named in it.
   */
  const host = destination.slice(destination.indexOf('@',) + 1,);
  /**
   What is asked of the machine.
   */
  const request: GuestRequest = (program === 'ssh')
    ? {
      command: operands.slice(1,)
        .join(' ',),
      stdin: Buffer.from(await readOwnInput(),)
        .toString('base64',),
    }
    : (pushing
      ? {
        copyTo: target.slice(target.indexOf(':',) + 1,),
        data: (await readFile(source,)).toString('base64',),
      }
      : { copyFrom: source.slice(source.indexOf(':',) + 1,), });
  /**
   The `ProxyCommand` of this call.
   */
  const proxy = flags.get('ProxyCommand',) ?? 'false';
  if ((path !== '') && (flags.get('ControlMaster',) === 'auto')
    && ((await viaSocket({
      message: {
        op: 'run',
        request: { command: 'true', },
      },
      path,
    },)) === undefined)) {
    if ((await readWorldFlag('sshBindFails',))) {
      await complain(`unix_listener: cannot bind to path ${path}: Permission denied`,);
      process.exitCode = 255;
      return;
    }
    /**
     Why the left-behind process did not start.
     */
    const failed = await startServer([
      path,
      flags.get('ControlPersist',) ?? '0',
      proxy,
      host,
    ],);
    if (failed !== '') {
      process.stderr
        .write(`${failed}\n`,);
      process.exitCode = 255;
      return;
    }
  }
  /**
   What came over the socket.
   */
  const shared = (path === '')
    ? undefined
    : await viaSocket({
      message: {
        op: 'run',
        request,
      },
      path,
    },);
  if (shared?.refused === true) {
    await complain('mux_client_request_session: session request failed: Session open refused by peer',);
  }
  /**
   The answer, over the socket or a tunnel of this call's own.
   */
  let answer = shared?.answer;
  if (answer === undefined) {
    /**
     A tunnel of this call's own.
     */
    const tunnel = await openTunnel({
      host,
      proxy,
    },);
    if ((typeof tunnel) === 'string') {
      await complain(tunnel,);
      process.exitCode = 255;
      return;
    }
    answer = await Promise.race([
      tunnel.ask(request,),
      (async function broken(): Promise<GuestAnswer> {
        await tunnel.ended;
        return {
          status: 255,
          stderr: 'Connection closed by remote host',
          stdout: '',
        };
      })(),
    ],);
    tunnel.close();
  }
  if ((program === 'scp') && (!pushing) && (answer.data !== undefined)) {
    await writeFile(
      target,
      Buffer.from(
        answer.data,
        'base64',
      ),
    );
  }
  process.stdout
    .write(answer.stdout,);
  process.stderr
    .write(answer.stderr,);
  process.exitCode = answer.status;
}

/**
 Reads a yes-or-no field of the world.
 */
async function readWorldFlag(name: string,): Promise<boolean> {
  /**
   The world.
   */
  const world = JSON.parse(await readFile(
    join(
      state,
      'world.json',
    ),
    'utf8',
  ),) as Record<string, unknown>;
  return world[name] === true;
}

/**
 Everything on this process's standard input.
 */
async function readOwnInput(): Promise<string> {
  /**
   Chunks read so far.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of process.stdin) {
    chunks.push(chunk as Buffer,);
  }
  return Buffer.concat(chunks,)
    .toString();
}

/**
 Words of this invocation.
 */
const [role = '', ...rest] = process.argv
  .slice(2,);

if (role === 'serve')
  await serve(rest,);
else {
  await client({
    program: role,
    words: rest,
  },);
}
