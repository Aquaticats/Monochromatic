/**
 Stand-in for the `ssh` and `scp` commands, for the kept connection's tests.

 A stand-in written by hand, modelling what mvm relies on in OpenSSH's
 `ssh_config` and `mux.c`: `ControlMaster=auto` with `ControlPersist` leaves a
 process listening on `ControlPath` that ends after that many idle seconds, and
 one that finds the socket taken goes on without it; `-O exit` and `-O stop`
 speak to it; a client that cannot use it, or loses it before an answer,
 connects by its own `ProxyCommand`; a session the server will not open is
 refused with `session request failed`. The far end is
 `fixture.stand-in-guest.ts`. Nothing here is a capture of OpenSSH, so no claim
 about real behaviour rests on it.

 Words: `ssh|scp` then the program's own. `serve <socket> <seconds> <proxy>
 <host>` is the process left behind.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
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

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isStandInRecord,
  standInRecordOf,
  standInText,
  standInWorld,
  type StandInRecord,
} from './fixture.stand-in-values.ts';
import { pauseStandIn, } from '../../fixture.stand-in-pause.ts';
import { heldUntilReleased, } from '../../fixture.stand-in-hold.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 State directory shared with the stand-in `gcloud`.
 */
const { MVM_FAKE_GCLOUD_DIR: state = '', } = process
  .env;

/**
 Flags that take the next word as their value.
 */
const FLAGS_WITH_VALUE: ReadonlySet<string> = new Set([
  '-E',
  '-F',
  '-O',
  '-i',
  '-o',
],);

/**
 Sessions `sshd` opens on one connection when the world names none, its own
 default for `MaxSessions` (`man sshd_config`).
 */
const DEFAULT_MAX_SESSIONS = 10;

/**
 Exit status of a failure of `ssh` itself.
 */
const SSH_FAILED = 255;

/**
 One tunnel a `ProxyCommand` opened.
 */
type Tunnel = {
  readonly ask: (request: StandInRecord,) => Promise<StandInRecord>;
  readonly ended: Promise<void>;
  readonly close: () => void;
};

/**
 Returned with the words of a tunnel that did not open.
 */
type NoTunnel = { readonly failure: string; };

/**
 Runs a `ProxyCommand` and reads the far end's host key.

 @param proxy - the command, as `$SHELL -c` reads it

 @param host - host the client names, `compute.<instance number>`

 @returns the tunnel, or the words of the failure
 */
async function openTunnel({
  proxy,
  host,
  keepsProxyErrors = true,
}: {
  readonly proxy: string;
  readonly host: string;
  readonly keepsProxyErrors?: boolean;
},): Promise<NoTunnel | Tunnel> {
  /**
   The command with OpenSSH's doubled `%` read back.
   */
  const command = proxy.replaceAll(
    '%%',
    '%',
  );
  /**
   The proxy process.
   */
  const child = spawn(
    '/bin/sh',
    [
      '-c',
      `exec ${command}`,
    ],
    {
      stdio: [
        'pipe',
        'pipe',
        keepsProxyErrors ? 'inherit' : 'ignore',
      ],
    },
  );
  /**
   Requests waiting for their answer.
   */
  const waiting = new Map<number, (answer: StandInRecord,) => void>();
  /**
   Lines the far end writes.
   */
  const lines = createInterface({ input: child.stdout, },);
  /**
   Ends when the far end's output does.
   */
  const closed = once(
    lines,
    'close',
  );
  /**
   Its first line, or nothing when it ended without one.
   */
  const first: unknown[] = await Promise.race([
    once(
      lines,
      'line',
    ),
    closed,
  ],);
  /**
   Text of that line.
   */
  const [line,] = first;
  if ((typeof line) !== 'string')
    return { failure: 'Connection closed by UNKNOWN port 65535', };
  if (host !== `compute.${standInText({
    name: 'ready',
    record: standInRecordOf(line,),
  },)}`) {
    child.kill();
    return { failure: 'Host key verification failed.', };
  }
  lines.on(
    'line',
    function answered(text,) {
      /**
       One answer and its number.
       */
      const {
        n,
        answer,
      } = standInRecordOf(text,);
      waiting.get(Number(n,),)?.(isStandInRecord(answer,) ? answer : {},);
      waiting.delete(Number(n,),);
    },
  );
  /**
   Number of the next request.
   */
  const next = { n: 0, };
  return {
    ask: async function ask(request,): Promise<StandInRecord> {
      next.n += 1;
      /**
       Settled by the answer with this number.
       */
      const {
        promise,
        resolve,
      } = Promise.withResolvers<StandInRecord>();
      waiting.set(
        next.n,
        resolve,
      );
      child.stdin
        .write(`${JSON.stringify({
          n: next.n,
          request,
        },)}\n`,);
      return await promise;
    },
    close: function close(): void {
      child.kill();
    },
    ended: (async function ended(): Promise<void> {
      await closed;
    })(),
  };
}

/**
 Writes one object as a line to a socket.

 @param socket - where to

 @param message - what
 */
function say({
  socket,
  message,
}: {
  readonly socket: Socket;
  readonly message: StandInRecord;
},): void {
  socket.write(`${JSON.stringify(message,)}\n`,);
}

/**
 The process `ControlPersist` leaves behind.

 @param words - socket, idle seconds, `ProxyCommand` and host
 */
async function serve(words: readonly string[],): Promise<void> {
  /**
   The words by their places.
   */
  const [path = '', seconds = '', proxy = '', host = '', verbose = '',] = words;
  /**
   Its one tunnel.
   */
  const tunnel = await openTunnel({
    host,
    // As OpenSSH does with `ControlPersist`: what `ProxyCommand` writes on
    // standard error is kept only with `-v`.
    keepsProxyErrors: verbose === '-v',
    proxy,
  },);
  if ('failure' in tunnel) {
    process.stdout
      .write(`${tunnel.failure}\n`,);
    process.exitCode = SSH_FAILED;
    return;
  }
  /**
   The tunnel that opened.
   */
  const open: Tunnel = tunnel;
  /**
   Sessions open now.
   */
  const held = { sessions: 0, };
  /**
   Clients connected now.
   */
  const clients = new Set<Socket>();
  /**
   Ends the listening, the tunnel and every client, so this process ends.
   */
  async function end(): Promise<void> {
    clearTimeout(idle,);
    server.close();
    for (const connected of clients)
      connected.end();
    open.close();
    await rm(
      path,
      { force: true, },
    );
  }
  /**
   Ends this process once it has been idle long enough.
   */
  const idle = setTimeout(
    function unused() {
      if (held.sessions === 0)
        void end();
    },
    Number(seconds,) * 1_000,
  );
  /**
   Answers what one client asks.

   @param socket - the client

   @param line - its request
   */
  async function answer({
    socket,
    line,
  }: {
    readonly socket: Socket;
    readonly line: string;
  },): Promise<void> {
    /**
     What it asks.
     */
    const {
      op,
      request,
    } = standInRecordOf(line,);
    if (op !== 'run') {
      say({
        message: {},
        socket,
      },);
      if (op === 'exit')
        await end();
      else
        server.close();
      return;
    }
    /**
     Sessions the world's server opens.
     */
    const { maxSessions, } = await standInWorld(state,);
    if (held.sessions >= Number(maxSessions ?? DEFAULT_MAX_SESSIONS,)) {
      say({
        message: { refused: true, },
        socket,
      },);
      return;
    }
    held.sessions += 1;
    /**
     What the machine answered.
     */
    const answered = await open.ask(isStandInRecord(request,) ? request : {},);
    held.sessions -= 1;
    idle.refresh();
    say({
      message: { answer: answered, },
      socket,
    },);
    /**
     Whether this world's connection stops listening once it has answered a
     `true`, as one another call stops does.
     */
    const { closeAfterTrue, } = await standInWorld(state,);
    if ((closeAfterTrue === true)
      && isStandInRecord(request,)
      && (request.command === 'true')) {
      server.close();
    }
  }
  /**
   Listens for clients.
   */
  const server = createServer(function accept(socket,) {
    clients.add(socket,);
    /**
     Lines the client writes.
     */
    const lines = createInterface({ input: socket, },);
    lines.on(
      'line',
      function received(line,) {
        void answer({
          line,
          socket,
        },);
      },
    );
    lines.on(
      'error',
      function lost(error: unknown,) {
        process.stderr
          .write(`a client went away: ${caughtValueText(error,)}\n`,);
      },
    );
  },);
  server.once(
    'error',
    function taken() {
      // As OpenSSH does when another process holds the socket already: go on
      // without one.
      process.stdout
        .write('up\n',);
      clearTimeout(idle,);
      open.close();
    },
  );
  server.listen(
    path,
    function up() {
      process.stdout
        .write('up\n',);
    },
  );
  await open.ended;
  await end();
}

/**
 Sends one message to the process behind a socket.

 @param path - the socket

 @param message - what is asked

 @returns its reply, or an empty object when the socket takes no client or the
 process ended before replying
 */
async function viaSocket({
  path,
  message,
}: {
  readonly path: string;
  readonly message: StandInRecord;
},): Promise<StandInRecord> {
  /**
   Settled by the reply or the loss of the connection.
   */
  const {
    promise,
    resolve,
  } = Promise.withResolvers<StandInRecord>();
  /**
   Connection to the socket.
   */
  const socket = createConnection(path,);
  /**
   Lines the process writes.
   */
  const lines = createInterface({ input: socket, },);
  lines.on(
    'line',
    function replied(line,) {
      resolve({
        reached: true,
        ...standInRecordOf(line,),
      },);
      socket.end();
    },
  );
  lines.on(
    'error',
    function unreachable(error: unknown,) {
      resolve({ failure: caughtValueText(error,), },);
    },
  );
  lines.on(
    'close',
    function gone() {
      resolve({ lost: taken.connected, },);
    },
  );
  /**
   Whether the socket took this client.
   */
  const taken = { connected: false, };
  socket.once(
    'connect',
    function send() {
      taken.connected = true;
      say({
        message,
        socket,
      },);
    },
  );
  return await promise;
}

/**
 Starts the process behind a socket and waits until it listens.

 @param words - its words

 @returns empty text, or the words of its failure
 */
async function startServer(words: readonly string[],): Promise<string> {
  /**
   The process, leader of its own session as `ControlPersist`'s is.
   */
  const child = spawn(
    STAND_IN_RUNTIME,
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
  const first: unknown[] = await once(
    createInterface({ input: child.stdout, },),
    'line',
  );
  child.stdout
    .destroy();
  child.unref();
  /**
   Text of that line.
   */
  const [line,] = first;
  return (line === 'up') ? '' : String(line,);
}

/**
 The words of one call, read apart.

 @param words - the program's words

 @returns flags and `-o` settings by name, and the other words
 */
function readWords(words: readonly string[],): {
  readonly flags: ReadonlyMap<string, string>;
  readonly operands: readonly string[];
} {
  /**
   Flags and their values, and `-o` settings by name.
   */
  const flags = new Map<string, string>();
  /**
   Words that are no flag.
   */
  const operands: string[] = [];
  /**
   Words still to read.
   */
  const left = words.values();
  for (const word of left) {
    if (word === '--') {
      operands.push(...left,);
      break;
    }
    if (word === '-v') {
      flags.set(
        word,
        word,
      );
    }
    if (!FLAGS_WITH_VALUE.has(word,)) {
      if (!word.startsWith('-',))
        operands.push(word,);
      continue;
    }
    /**
     The flag's value, the next word.
     */
    const value = String(left.next()
      .value,);
    if (word === '-o') {
      /**
       Where the setting's name ends.
       */
      const equals = value.indexOf('=',);
      flags.set(
        value.slice(
          0,
          equals,
        ),
        value.slice(equals + 1,),
      );
    }
    else {
      flags.set(
        word,
        value,
      );
    }
  }
  return {
    flags,
    operands,
  };
}

/**
 Everything on this process's standard input.

 @returns it, as base64
 */
async function ownInput(): Promise<string> {
  /**
   Chunks read so far.
   */
  const chunks: Buffer[] = [];
  /**
   This process's standard input.
   */
  const { stdin, } = process;
  stdin.on(
    'data',
    function read(chunk: Buffer,) {
      chunks.push(chunk,);
    },
  );
  await once(
    stdin,
    'end',
  );
  return Buffer.concat(chunks,)
    .toString('base64',);
}

/**
 One call made over a tunnel of its own.

 @param proxy - its `ProxyCommand`

 @param host - host it names

 @param request - what it asks

 @returns the answer, or the failure's words
 */
async function overOwnTunnel({
  proxy,
  host,
  request,
}: {
  readonly proxy: string;
  readonly host: string;
  readonly request: StandInRecord;
},): Promise<NoTunnel | { readonly answer: StandInRecord; }> {
  /**
   The tunnel.
   */
  const tunnel = await openTunnel({
    host,
    proxy,
  },);
  if ('failure' in tunnel)
    return tunnel;
  /**
   The answer, or the loss of the tunnel.
   */
  const answer = await Promise.race([
    tunnel.ask(request,),
    (async function broken(): Promise<StandInRecord> {
      await tunnel.ended;
      return {
        status: SSH_FAILED,
        stderr: 'Connection closed by remote host',
      };
    })(),
  ],);
  tunnel.close();
  return { answer, };
}

/**
 Makes sure a process listens on the socket, when this call may start one.

 @param flags - the call's settings

 @param host - host it names

 @returns empty text, or why none could be started
 */
async function ensureServer({
  flags,
  host,
}: {
  readonly flags: ReadonlyMap<string, string>;
  readonly host: string;
},): Promise<string> {
  /**
   The socket.
   */
  const path = flags.get('ControlPath',) ?? 'none';
  if ((path === 'none') || (flags.get('ControlMaster',) !== 'auto'))
    return '';
  /**
   What a process already there answers to a `true`.
   */
  const there = await viaSocket({
    message: {
      op: 'run',
      request: { command: 'true', },
    },
    path,
  },);
  if (there.reached === true)
    return '';
  /**
   Whether this world's `ssh` may not make the socket.
   */
  const { sshBindFails, } = await standInWorld(state,);
  if (sshBindFails === true)
    return `unix_listener: cannot bind to path ${path}: Permission denied`;
  return await startServer([
    path,
    flags.get('ControlPersist',) ?? '0',
    flags.get('ProxyCommand',) ?? 'false',
    host,
    flags.get('-v',) ?? '',
  ],);
}

/**
 Writes the client's own message where `-E` says.

 @param flags - the call's settings

 @param text - the message
 */
async function complain({
  flags,
  text,
}: {
  readonly flags: ReadonlyMap<string, string>;
  readonly text: string;
},): Promise<void> {
  /**
   File of `-E`, when given.
   */
  const log = flags.get('-E',);
  if (log === undefined) {
    process.stderr
      .write(`${text}\n`,);
    return;
  }
  await appendFile(
    log,
    `${text}\n`,
  );
}

/**
 Where a remote path of an `scp` word begins.

 @param word - `destination:path`

 @returns the path
 */
function remotePath(word: string,): string {
  return word.slice(word.indexOf(':',) + 1,);
}

/**
 What one call asks of the machine, and the host it names.

 @param program - `ssh` or `scp`

 @param operands - words that are no flag

 @returns the request and the host
 */
async function asked({
  program,
  operands,
}: {
  readonly program: string;
  readonly operands: readonly string[];
},): Promise<{
  readonly request: StandInRecord;
  readonly host: string;
}> {
  /**
   First two words.
   */
  const [source = '', target = '',] = operands;
  /**
   Whether an `scp` sends a file to the machine.
   */
  const pushing = target.includes(':',);
  /**
   The word naming the machine.
   */
  const machineWord = ((program === 'scp') && pushing) ? target : source;
  /**
   Destination of it.
   */
  const [destination = '',] = machineWord.split(':',);
  /**
   Host named in it.
   */
  const host = destination.slice(destination.indexOf('@',) + 1,);
  if (program === 'ssh') {
    return {
      host,
      request: {
        command: operands.slice(1,)
          .join(' ',),
        stdin: await ownInput(),
      },
    };
  }
  if (!pushing) {
    return {
      host,
      request: { copyFrom: remotePath(source,), },
    };
  }
  /**
   Bytes sent.
   */
  const bytes = await readFile(source,);
  return {
    host,
    request: {
      copyTo: remotePath(target,),
      data: bytes.toString('base64',),
    },
  };
}

/**
 The client: `ssh` or `scp`.

 @param program - which

 @param words - its words

 @returns the exit status
 */
async function client({
  program,
  words,
}: {
  readonly program: string;
  readonly words: readonly string[];
},): Promise<number> {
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
  await appendFile(
    join(
      state,
      'ssh-processes.jsonl',
    ),
    `${String(process.pid,)}\n`,
  );
  /**
   The words read apart.
   */
  const {
    flags,
    operands,
  } = readWords(words,);
  /**
   File of `-E`, which OpenSSH makes as it starts.
   */
  const messageFile = flags.get('-E',);
  if (messageFile !== undefined) {
    await appendFile(
      messageFile,
      '',
    );
  }
  /**
   Socket of this call, empty when it uses none.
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
    /**
     Whether the world holds `-O` back until the case releases it.
     */
    const { controlHeld, } = await standInWorld(state,);
    if (controlHeld === true)
      await heldUntilReleased(state,);
    /**
     Whether a process took it.
     */
    const taken = await viaSocket({
      message: { op: operation, },
      path,
    },);
    return (taken.reached === true) ? 0 : SSH_FAILED;
  }
  /**
   What is asked, and of whom.
   */
  const {
    request,
    host,
  } = await asked({
    operands,
    program,
  },);
  /**
   Why no process could be left behind, empty when none failed.
   */
  const failed = await ensureServer({
    flags,
    host,
  },);
  if (failed !== '') {
    await complain({
      flags,
      text: failed,
    },);
    return SSH_FAILED;
  }
  /**
   What came over the socket.
   */
  const shared = (path === '') ? {} : await viaSocket({
    message: {
      op: 'run',
      request,
    },
    path,
  },);
  if (shared.lost === true) {
    await complain({
      flags,
      text: 'mux_client_request_session: read from master failed: Broken pipe',
    },);
  }
  else if ((path !== '')
    && (shared.reached !== true)
    && (flags.get('ControlMaster',) === 'no')) {
    await complain({
      flags,
      text: `Control socket connect(${path}): Connection refused`,
    },);
  }
  if (shared.refused === true) {
    await complain({
      flags,
      text: 'mux_client_request_session: session request failed: Session open refused by peer',
    },);
  }
  /**
   The answer, over the socket or a tunnel of this call's own.
   */
  const outcome = isStandInRecord(shared.answer,)
    ? { answer: shared.answer, }
    : await overOwnTunnel({
      host,
      proxy: flags.get('ProxyCommand',) ?? 'false',
      request,
    },);
  if ('failure' in outcome) {
    await complain({
      flags,
      text: outcome.failure,
    },);
    return SSH_FAILED;
  }
  /**
   What the machine answered.
   */
  const { answer, } = outcome;
  /**
   Bytes of a fetched file.
   */
  const data = standInText({
    name: 'data',
    record: answer,
  },);
  if ((program === 'scp') && (data !== '')) {
    await writeFile(
      operands[1] ?? '',
      Buffer.from(
        data,
        'base64',
      ),
    );
  }
  process.stdout
    .write(standInText({
      name: 'stdout',
      record: answer,
    },),);
  process.stderr
    .write(standInText({
      name: 'stderr',
      record: answer,
    },),);
  return Number(answer.status,);
}

await pauseStandIn();
/**
 Words of this invocation.
 */
const [role = '', ...rest] = process.argv
  .slice(2,);

if (role === 'serve') {
  await serve(rest,);
}
else {
  process.exitCode = await client({
    program: role,
    words: rest,
  },);
}
