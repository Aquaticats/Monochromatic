/**
 Counts every host program one whole built `mvm --backend gcloud run-commit`
 starts, from the listing of the worktree template to the deletion of the
 machine, and checks that the run answers within two seconds of the command's
 end while Google's delete operation still runs.

 The worktree's checkout, Google's HTTPS answers, the machine's guest, the
 OpenSSH client and the IAP tunnel's far end are stand-ins. No provider is
 reached, and no claim about what Google Cloud really answers rests on the
 stand-ins.

 @module
 */

import {
  type ChildProcess,
  spawn as startProcess,
} from 'node:child_process';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
// oxlint-disable-next-line no-restricted-syntax/no-system-tmpdir -- a kept-connection socket path must be short, and a scratch folder's is not
import { tmpdir, } from 'node:os';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  WebSocketServer,
  type WebSocket,
} from 'ws';

import {
  dataFrame,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  GCLOUD_LOCAL_TEST_TOKEN,
  IAP_TUNNEL_MAX_DATA_FRAME,
  RUN_COMMIT_REPOSITORY_DIR,
  sidFrame,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  CLI_PATH,
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  prepareStandInGuest,
  type StandInGuest,
} from './fixture.gcloud-guest-files.ts';
import {
  createGcloudHttpsWriteStandIn,
  prepareGcloudHttpsFixture,
  startGcloudHttpsServer,
  type GcloudHttpsFixture,
  type GcloudHttpsStandInOperation,
} from './fixture.gcloud-https-server.ts';
import {
  prepareGcloudWorld,
  writeGcloudWorld,
} from './fixture.gcloud-world.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Ledger vocabulary

/**
 The one zone every stand-in offers and creates in.
 */
const ZONE = 'northamerica-northeast1-a';

/**
 Region of {@link ZONE}.
 */
const REGION = 'northamerica-northeast1';

/**
 Project id every stand-in uses.
 */
const PROJECT = 'blue-example-project';

/**
 Instance number the HTTPS instance records carry.
 */
const INSTANCE_ID = '1234567890123456789';

/**
 Public key line of the stand-in host keypair.
 */
const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 Machine type the HTTPS machine-types listing offers.
 */
const MACHINE_TYPE = 'n4-highcpu-4';

/**
 Purpose of the built `mvm` command itself.
 */
const MVM_PURPOSE = 'the mvm command under test';

/**
 Purpose of the host Git queries of the run-commit preflight.
 */
const GIT_PURPOSE = 'run-commit host Git preflight queries';

/**
 Purpose of mvm's hidden IAP tunnel process, OpenSSH's ProxyCommand.
 */
const TUNNEL_PURPOSE = 'mvm own IAP tunnel for the SSH ProxyCommand';

/**
 Purpose of a command over the kept SSH connection.
 */
const KEPT_CALL_PURPOSE = 'a command over the kept SSH connection';

/**
 Purpose of the process that opens a kept SSH connection.
 */
const KEPT_OPEN_PURPOSE = 'opens the kept SSH connection';

/**
 Purpose of the detached process that holds a kept SSH connection.
 */
const KEPT_HOLDER_PURPOSE = 'holds the kept SSH connection open';

/**
 Purpose of a detached SSH attempt streaming a guest script phase.
 */
const STREAM_ATTEMPT_PURPOSE = 'one detached SSH attempt streaming a guest script phase';

/**
 Purpose of ending a kept SSH connection.
 */
const CLOSE_CONNECTION_PURPOSE = 'ends the kept SSH connection';

/**
 Purpose of an scp copy of a guest file.
 */
const SCP_PURPOSE = 'copies a guest file over the kept SSH connection';

/**
 Purpose of the systemd-run probe for a scope around the kept connection.
 */
const SYSTEMD_RUN_PURPOSE = 'probes whether a transient user scope can hold the kept SSH connection';

/**
 Purpose of a forbidden gcloud start.
 */
const GCLOUD_PURPOSE = 'gcloud was started, which this run must never do';

/**
 Every program start a whole run-commit is allowed to make, with the reason
 each is needed.
 */
const NEEDED_STARTS: readonly {
  readonly program: string;
  readonly purpose: string;
  readonly why: string;
}[] = [
  {
    program: 'mvm',
    purpose: MVM_PURPOSE,
    why: 'the command the case runs',
  },
  {
    program: 'git',
    purpose: GIT_PURPOSE,
    why: 'checks the worktree is clean, finds the pushed commit and reads the remote',
  },
  {
    program: 'mvm',
    purpose: TUNNEL_PURPOSE,
    why: 'OpenSSH runs it as ProxyCommand instead of starting gcloud for the tunnel',
  },
  {
    program: 'systemd-run',
    purpose: SYSTEMD_RUN_PURPOSE,
    why: 'checks whether the kept SSH connection can stand in a scope of its own',
  },
  {
    program: 'ssh',
    purpose: KEPT_OPEN_PURPOSE,
    why: 'starts the kept connection used by the SSH readiness probe and the guest metrics pull',
  },
  {
    program: 'ssh',
    purpose: KEPT_HOLDER_PURPOSE,
    why: 'the detached stand-in server of the kept connection',
  },
  {
    program: 'ssh',
    purpose: KEPT_CALL_PURPOSE,
    why: 'runs the readiness true and the metrics-staging commands over the kept connection',
  },
  {
    program: 'ssh',
    purpose: STREAM_ATTEMPT_PURPOSE,
    why: 'streams the setup and command guest scripts through the detached runner',
  },
  {
    program: 'ssh',
    purpose: CLOSE_CONNECTION_PURPOSE,
    why: 'ends the kept connection when the machine is deleted',
  },
  {
    program: 'scp',
    purpose: SCP_PURPOSE,
    why: 'fetches the guest metrics file and any named result file',
  },
];

/**
 Reason of every needed start, by program and purpose.
 */
const WHY_BY_PROGRAM_AND_PURPOSE: ReadonlyMap<string, string> = new Map(
  NEEDED_STARTS.map(function keyOf(entry,) {
    return [
      `${entry.program}\u0000${entry.purpose}`,
      entry.why,
    ] as const;
  },),
);

//endregion Ledger vocabulary

//region Ledger records

/**
 One host program start recorded by the preload or a wrapper.
 */
type StartedProgram = {
  readonly program: string;
  readonly purpose: string;
  readonly why: string;
};

/**
 One raw ledger file's content.
 */
type RawRecord =
  | {
    readonly args: readonly string[];
    readonly cwd: string;
    readonly file: string;
    readonly kind: 'node'
  }
    | {
      readonly args: readonly string[];
      readonly file: string;
      readonly kind: 'exec'
      readonly name: string
    };

/**
 Decodes one NUL-separated wrapper log: kind, program name, arguments.
 */
function execRecordOf({
  bytes,
  file,
}: {
  readonly bytes: Buffer;
  readonly file: string;
}): RawRecord {
  /**
   Tokens split on NUL with the empty trailing sentinel removed.
   */
  const tokens = bytes.toString('utf8',)
    .split('\u0000',);
  if (tokens.at(-1,) === '')
    tokens.pop();
  const [
    kind = '',
    name = '',
    ...args
  ] = tokens;
  if (kind !== 'exec')
    throw new Error(`unknown wrapper ledger record in ${file}: ${kind}`,);
  return {
    args,
    file,
    kind: 'exec',
    name,
  };
}

/**
 Reads every program start the child and its descendants recorded.
 */
async function readLedger(dir: string,): Promise<readonly RawRecord[]> {
  /**
   Entries of the ledger folder.
   */
  const entries = await readdir(dir,);
  /**
   Parsed record of each entry.
   */
  const records: RawRecord[] = [];
  for (const entry of entries) {
    /**
     Full path of one ledger entry.
     */
    const path = join(dir, entry,);
    // oxlint-disable-next-line no-await-in-loop -- one small ledger file at a time
    const bytes = await readFile(path,);
    if (entry.endsWith('.json',)) {
      /**
       Node preload record.
       */
      const parsed = JSON.parse(bytes.toString('utf8',),) as {
        readonly argv: readonly string[];
        readonly cwd: string;
      };
      records.push({
        args: parsed.argv.slice(1,),
        cwd: parsed.cwd,
        file: entry,
        kind: 'node',
      },);
      continue;
    }
    records.push(execRecordOf({
      bytes,
      file: entry,
    },),);
  }
  return records;
}

/**
 What one SSH argument vector is for, from what it carries.
 */
function sshPurposeOf(args: readonly string[],): string {
  /**
   Arguments joined for the few markers the backend passes.
   */
  const text = args.join(' ',);
  if (args.includes('-O',))
    return CLOSE_CONNECTION_PURPOSE;
  if (args.includes('ControlMaster=auto',))
    return KEPT_OPEN_PURPOSE;
  if (args.includes('mvm-kept',))
    return KEPT_CALL_PURPOSE;
  if (text.includes('mvm-detached-runner',))
    return STREAM_ATTEMPT_PURPOSE;
  throw new Error(`unlisted ssh start: ${text}`,);
}

/**
 Names one raw record's program and purpose, or throws on an unlisted start.
 */
function startedProgramOf({
  raw,
  standInSsh,
  standInGcloud,
}: {
  readonly raw: RawRecord;
  readonly standInGcloud: string;
  readonly standInSsh: string;
}): StartedProgram {
  if (raw.kind === 'exec') {
    if (raw.name.startsWith('/',))
      throw new Error(`unlisted absolute program start ${raw.name} with ${raw.args.join(' ',)}`,);
    if (raw.name === 'gcloud')
      return { program: 'gcloud', purpose: GCLOUD_PURPOSE, why: GCLOUD_PURPOSE, };
    if (raw.name === 'git') {
      /**
       Reason a Git start is needed.
       */
      const why = WHY_BY_PROGRAM_AND_PURPOSE.get(`git\u0000${GIT_PURPOSE}`,);
      if (why === undefined)
        throw new Error('no list entry for git',);
      return { program: 'git', purpose: GIT_PURPOSE, why, };
    }
    if (raw.name === 'systemd-run') {
      /**
       Reason a systemd-run start is needed.
       */
      const why = WHY_BY_PROGRAM_AND_PURPOSE.get(`systemd-run\u0000${SYSTEMD_RUN_PURPOSE}`,);
      if (why === undefined)
        throw new Error('no list entry for systemd-run',);
      return { program: 'systemd-run', purpose: SYSTEMD_RUN_PURPOSE, why, };
    }
    throw new Error(`unlisted program start ${raw.name} with ${raw.args.join(' ',)}`,);
  }
  /**
   Script this Node process runs.
   */
  const script = raw.args[0] ?? '';
  if (script.startsWith('/',)
    && (script !== standInGcloud)
    && (script !== standInSsh)
    && (script !== CLI_PATH)
    && (!script.endsWith('/package/mvm/cli/src/cli.ts',)))
    throw new Error(`unlisted absolute program start ${script} with ${raw.args.slice(1,).join(' ',)}`,);
  if ((script === CLI_PATH) || script.endsWith('/package/mvm/cli/src/cli.ts',)) {
    if (raw.args.includes('--internal-iap-tunnel',)) {
      /**
       Reason the hidden tunnel process is needed.
       */
      const why = WHY_BY_PROGRAM_AND_PURPOSE.get(`mvm\u0000${TUNNEL_PURPOSE}`,);
      if (why === undefined)
        throw new Error('no list entry for the IAP tunnel',);
      return { program: 'mvm', purpose: TUNNEL_PURPOSE, why, };
    }
    if (raw.args.includes('run-commit',)) {
      /**
       Reason the mvm command itself is needed.
       */
      const why = WHY_BY_PROGRAM_AND_PURPOSE.get(`mvm\u0000${MVM_PURPOSE}`,);
      if (why === undefined)
        throw new Error('no list entry for the mvm command',);
      return { program: 'mvm', purpose: MVM_PURPOSE, why, };
    }
    throw new Error(`unlisted mvm start with ${raw.args.join(' ',)}`,);
  }
  if (script === standInGcloud)
    return { program: 'gcloud', purpose: GCLOUD_PURPOSE, why: GCLOUD_PURPOSE, };
  if (script === standInSsh) {
    /**
     Role word the stand-in was started as.
     */
    const role = raw.args[1] ?? '';
    if (role === 'serve') {
      /**
       Reason the detached keep-alive process is needed.
       */
      const why = WHY_BY_PROGRAM_AND_PURPOSE.get(`ssh\u0000${KEPT_HOLDER_PURPOSE}`,);
      if (why === undefined)
        throw new Error('no list entry for the kept SSH holder',);
      return { program: 'ssh', purpose: KEPT_HOLDER_PURPOSE, why, };
    }
    if (role === 'ssh') {
      /**
       Purpose this ssh call serves.
       */
      const purpose = sshPurposeOf(raw.args.slice(2,),);
      /**
       Reason this ssh call is needed.
       */
      const why = WHY_BY_PROGRAM_AND_PURPOSE.get(`ssh\u0000${purpose}`,);
      if (why === undefined)
        throw new Error(`no list entry for ssh purpose ${purpose}`,);
      return { program: 'ssh', purpose, why, };
    }
    if (role === 'scp') {
      /**
       Reason the scp copy is needed.
       */
      const why = WHY_BY_PROGRAM_AND_PURPOSE.get(`scp\u0000${SCP_PURPOSE}`,);
      if (why === undefined)
        throw new Error('no list entry for scp',);
      return { program: 'scp', purpose: SCP_PURPOSE, why, };
    }
  }
  throw new Error(`unlisted node program start ${script} with ${raw.args.slice(1,).join(' ',)}`,);
}

//endregion Ledger records

//region Stand-in tunnel server

/**
 A running stand-in IAP tunnel server that bridges each WebSocket tunnel to the
 existing stand-in guest tunnel, so mvm's own tunnel process talks to the same
 far end the gcloud stand-in's `compute start-iap-tunnel` does.
 */
type FarEndTunnelServer = AsyncDisposable & {
  readonly url: string;
};

/**
 Forwards one side's bytes to the other, split into protocol DATA frames.
 */
function forwardAsDataFrames({
  socket,
  source,
}: {
  readonly socket: WebSocket;
  readonly source: NodeJS.ReadableStream;
}): void {
  source.on('data', function chunk(data: Buffer,) {
    for (let offset = 0; offset < data.length; offset += IAP_TUNNEL_MAX_DATA_FRAME) {
      /**
       One frame's payload.
       */
      const payload = data.subarray(
        offset,
        offset + IAP_TUNNEL_MAX_DATA_FRAME,
      );
      /**
       Frame carrying that payload.
       */
      const frame = dataFrame(payload,);
      socket.send(frame,);
    }
  },);
}

/**
 Starts the stand-in tunnel server on 127.0.0.1, spawning one stand-in guest
 tunnel for each WebSocket connection and stopping its children on scope exit.
 */
async function startFarEndTunnelServer({
  farEndScript,
  state,
}: {
  readonly farEndScript: string;
  readonly state: string;
}): Promise<FarEndTunnelServer> {
  /**
   Children spawned for the tunnels, killed when the server ends.
   */
  const children = new Set<ChildProcess>();
  /**
   WebSocket server for the tunnel protocol.
   */
  const wss = new WebSocketServer({ noServer: true, },);
  wss.on('connection', function connected(
    socket: WebSocket,
    request: IncomingMessage,
  ) {
    /**
     Request URL, whose query names the machine the tunnel reaches.
     */
    const url = new URL(request.url ?? '/', 'http://127.0.0.1',);
    /**
     Full machine name the tunnel reaches.
     */
    const instance = url.searchParams.get('instance',) ?? '';
    /**
     Stand-in guest tunnel serving this WebSocket.
     */
    const farEnd = startProcess(
      STAND_IN_RUNTIME,
      [
        farEndScript,
        'compute',
        'start-iap-tunnel',
        instance,
        '22',
        '--listen-on-stdin',
      ],
      {
        env: {
          MVM_FAKE_GCLOUD_DIR: state,
          PATH: process.env.PATH ?? '/usr/bin:/bin',
        },
        stdio: [
          'pipe',
          'pipe',
          'pipe',
        ],
      },
    );
    children.add(farEnd,);
    /**
     Session id bytes.
     */
    const sid = new TextEncoder()
      .encode('stand-in-session',);
    socket.send(sidFrame(sid,),);
    socket.on('message', function message(data: Buffer, isBinary: boolean,) {
      if (!isBinary)
        return;
      if (data.readUInt16BE(0,) !== 0x00_04)
        return;
      /**
       Payload length a DATA frame names.
       */
      const length = data.readUInt32BE(2,);
      /**
       Payload bytes of the frame.
       */
      const payload = data.subarray(
        6,
        6 + length,
      );
      farEnd.stdin?.write(payload,);
    },);
    if (farEnd.stdout === null)
      throw new Error('the stand-in far-end tunnel started without a stdout stream',);
    forwardAsDataFrames({
      socket,
      source: farEnd.stdout,
    },);
    farEnd.stderr?.resume();
    farEnd.once('close', function ended() {
      children.delete(farEnd,);
      if ((socket.readyState === 1) || (socket.readyState === 2))
        socket.close();
    },);
    socket.once('close', function gone() {
      if (!farEnd.killed)
        farEnd.kill('SIGKILL',);
    },);
  },);
  /**
   HTTP server that upgrades to WebSockets.
   */
  const server = createServer();
  server.on('upgrade', function upgraded(
    request: IncomingMessage,
    socket,
    head: Buffer,
  ) {
    /**
     Authorization header the tunnel sends.
     */
    const auth = request.headers.authorization ?? '';
    if (auth !== `Bearer ${GCLOUD_LOCAL_TEST_TOKEN}`) {
      socket.write('HTTP/1.1 401 Unauthorized\r\n\r\n',);
      socket.destroy();
      return;
    }
    wss.handleUpgrade(
      request,
      socket,
      head,
      function accepted(webSocket: WebSocket,) {
        wss.emit('connection', webSocket, request,);
      },
    );
  },);
  /**
   Settles once the server listens.
   */
  const listening = Promise.withResolvers<undefined>();
  server.listen(
    0,
    '127.0.0.1',
    function listeningNow() {
      listening.resolve(undefined,);
    },
  );
  await listening.promise;
  /**
   Port the server listens on.
   */
  const address = server.address();
  /**
   Listening port, or 0 when the address is not a TCP one.
   */
  const port = ((address !== null) && ((typeof address) === 'object')) ? address.port : 0;
  return {
    url: `ws://127.0.0.1:${String(port,)}/v4`,
    async [Symbol.asyncDispose](): Promise<void> {
      for (const child of children)
        child.kill('SIGKILL',);
      for (const client of wss.clients)
        client.terminate();
      wss.close();
      server.closeAllConnections();
      /**
       Settles once the HTTP server closed.
       */
      const closed = Promise.withResolvers<undefined>();
      server.close(function closedNow() {
        closed.resolve(undefined,);
      },);
      await closed.promise;
    },
  };
}

//endregion Stand-in tunnel server

//region HTTPS answers

/**
 Writes one JSON answer.
 */
function answerJson({
  body,
  response,
  status = 200,
}: {
  readonly body: unknown;
  readonly response: ServerResponse;
  readonly status?: number;
},): void {
  response.writeHead(
    status,
    { 'content-type': 'application/json', },
  );
  response.end(JSON.stringify(body,),);
}

/**
 Resource url of one Compute Engine record.
 */
function resourceUrl({
  kind,
  name,
}: {
  readonly kind: string;
  readonly name: string;
}): string {
  return `https://example.invalid/compute/v1/projects/${PROJECT}/zones/${ZONE}/${kind}/${name}`;
}

/**
 The fresh stored dev-tools image record the HTTPS listing answers, so no image
 bake starts beside this run.
 */
function storedImageRecord() {
  return {
    architecture: 'X86_64',
    diskSizeGb: 50,
    labels: {
      mvm: 'true',
      'mvm-image-base': GCLOUD_DEFAULT_IMAGE_FAMILY,
      'mvm-image-digest': '0123456789abcdef0123456789abcdef',
      'mvm-image-made-at': String(Date.now(),),
    },
    name: 'mvm-devtools-stand-in',
    status: 'READY',
  };
}

//endregion HTTPS answers

//region One whole run

/**
 What one whole run-commit started and left behind.
 */
type WholeRun = {
  readonly candidateDisks: readonly string[];
  /**
   Moment the stand-in guest answered the command phase, the command's end.
   */
  readonly commandEndedAt: number;
  readonly createdInstances: readonly string[];
  readonly deleteRequests: number;
  readonly deletedInstances: readonly string[];
  /**
   Moment the built command ended.
   */
  readonly endedAt: number;
  readonly ledger: readonly StartedProgram[];
  readonly operations: readonly GcloudHttpsStandInOperation[];
  readonly result: Awaited<ReturnType<typeof runCli>>;
  readonly waitPaths: readonly string[];
  readonly worldInstances: readonly string[];
};

/**
 Runs one whole built `mvm --backend gcloud run-commit` against the stand-ins
 and answers every host program it started.
 */
async function runWhole({
  commands,
  deleteWaitPolls = 0,
  waitPolls,
}: {
  readonly commands: readonly string[];
  readonly deleteWaitPolls?: number;
  readonly waitPolls: number;
}): Promise<WholeRun> {
  /**
   Disposable sandbox of this run.
   */
  await using sandbox: Sandbox = await createSandbox({},);
  /**
   Stand-in tunnel far end script.
   */
  const farEndScript = new URL('fixture.gcloud-cli-stand-in.ts', import.meta.url,).pathname;
  /**
   Stand-in SSH script.
   */
  const standInSsh = new URL('fixture.openssh-stand-in.ts', import.meta.url,).pathname;
  /**
   Prepared pretend guest.
   */
  await using guest: StandInGuest = await prepareStandInGuest({
    folder: join(sandbox.state, 'guest',),
    repository: RUN_COMMIT_REPOSITORY_DIR,
  },);
  /**
   The gcloud stand-in world directory.
   */
  const state = await prepareGcloudWorld({
    sandbox,
    world: {
      guestFolder: guest.folder,
      instances: [],
      project: PROJECT,
      zones: [{
        name: ZONE,
        region: REGION,
      },],
    },
  },);
  /**
   World record this run updates as its HTTPS writes make and delete instances.
   */
  const world = {
    guestFolder: guest.folder,
    instances: [] as {
      readonly id: string
      readonly labels: { readonly mvm: string }
      readonly name: string
      readonly status: string
      readonly zone: string
    }[],
    project: PROJECT,
    zones: [{
      name: ZONE,
      region: REGION,
    },],
  };
  /**
   Writes the world the far-end tunnel's stand-in guest reads.
   */
  async function writeWorld(): Promise<void> {
    await writeGcloudWorld({
      state,
      world,
    },);
  }
  /**
   Names of instances this run created through HTTPS.
   */
  const createdInstances: string[] = [];
  /**
   Names of instances this run deleted through HTTPS.
   */
  const deletedInstances: string[] = [];
  /**
   HTTPS configuration and stand-in gcloud of this case.
   */
  await using httpsFixture: GcloudHttpsFixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
  /**
   Stateful HTTPS write stand-in.
   */
  const httpsWrites = createGcloudHttpsWriteStandIn({ waitPolls, },);
  /**
   HTTP server answering both reads and writes of Compute Engine.
   */
  await using server = await startGcloudHttpsServer(async function handle(
    request: IncomingMessage,
    response: ServerResponse,
    url: URL,
  ): Promise<void> {
    /**
     HTTP method.
     */
    const method = request.method ?? 'GET';
    /**
     Request path below the compute v1 root.
     */
    const path = url.pathname.replace('/compute/v1', '',);
    if (method === 'GET') {
      if (path.endsWith('/aggregated/routers',)) {
        answerJson({
          body: {
            items: {
              [`regions/${REGION}`]: {
                routers: [{
                  name: `mvm-iap-router-${REGION}`,
                  nats: [{
                    autoNetworkTier: 'PREMIUM',
                    enableEndpointIndependentMapping: false,
                    endpointTypes: ['ENDPOINT_TYPE_VM',],
                    name: `mvm-iap-nat-${REGION}`,
                    natIpAllocateOption: 'AUTO_ONLY',
                    sourceSubnetworkIpRangesToNat: 'ALL_SUBNETWORKS_ALL_IP_RANGES',
                    type: 'PUBLIC',
                  },],
                  network: `https://example.invalid/compute/v1/projects/${PROJECT}/global/networks/default`,
                  region: `https://example.invalid/compute/v1/projects/${PROJECT}/regions/${REGION}`,
                },],
              },
            },
          },
          response,
        },);
        return;
      }
      if (path.endsWith('/zones',)) {
        answerJson({
          body: { items: [{
            name: ZONE,
            region: `https://example.invalid/compute/v1/projects/${PROJECT}/regions/${REGION}`,
            status: 'UP',
          },], },
          response,
        },);
        return;
      }
      if (path.endsWith('/machineTypes',)) {
        answerJson({
          body: { items: [{
            architecture: 'X86_64',
            guestCpus: 4,
            memoryMb: 8_192,
            name: MACHINE_TYPE,
            zone: ZONE,
          },], },
          response,
        },);
        return;
      }
      if (path.endsWith('/disks',)) {
        answerJson({
          body: { items: [...httpsWrites.state.disks.values()]
            .filter(function inZone(disk,) {
              return disk.zone === ZONE;
            },)
            .map(function oneDisk(disk,) {
              return {
                creationTimestamp: new Date(Date.now(),).toISOString(),
                labels: disk.labels,
                name: disk.name,
                status: disk.status,
                type: resourceUrl({
                  kind: 'diskTypes',
                  name: ((typeof disk.type) === 'string')
                    ? (disk.type.split('/')
                      .at(-1,) ?? 'hyperdisk-balanced')
                    : 'hyperdisk-balanced',
                },),
                users: [],
                zone: resourceUrl({
                  kind: 'zones',
                  name: ZONE,
                },),
              };
            },), },
          response,
        },);
        return;
      }
      if (path.endsWith('/instances',) || path.includes('/instances/',)) {
        /**
         Instance record a single-resource read asks for, or empty.
         */
        const wanted = path.includes('/instances/',)
          ? decodeURIComponent(path.split('/instances/')[1] ?? '',)
          : '';
        /**
         Matching instances.
         */
        const instances = [...httpsWrites.state.instances.values()]
          .filter(function inZone(instance,) {
            return (instance.zone === ZONE)
              && ((wanted === '') || (instance.name === wanted));
          },)
          .map(function oneInstance(instance,) {
            return {
              disks: Array.isArray(instance.disks) ? instance.disks : [],
              id: INSTANCE_ID,
              labels: instance.labels,
              machineType: ((typeof instance.machineType) === 'string')
                ? instance.machineType
                : resourceUrl({
                  kind: 'machineTypes',
                  name: MACHINE_TYPE,
                },),
              name: instance.name,
              networkInterfaces: instance.networkInterfaces,
              status: instance.status,
              zone: resourceUrl({
                kind: 'zones',
                name: ZONE,
              },),
            };
          },);
        if (wanted !== '') {
          /**
           The one requested instance, when it stands.
           */
          const [found] = instances;
          if (found === undefined)
            answerJson({ body: { error: { code: 404, message: 'not found', }, }, response, status: 404, },);
          else
            answerJson({ body: found, response, },);
          return;
        }
        answerJson({ body: { items: instances, }, response, },);
        return;
      }
      if (path.endsWith('/global/images',)) {
        answerJson({ body: { items: [storedImageRecord(),], }, response, },);
        return;
      }
      if (path.includes('/regions/',)) {
        answerJson({ body: { name: REGION, quotas: [], }, response, },);
        return;
      }
      httpsWrites.handler(
        request,
        response,
        url,
      );
      return;
    }
    /**
     Parsed value of a write's body.
     */
    const bodyValue: unknown = Reflect.get(request, 'parsedJsonBody',);
    /**
     Name a body carries, narrow when it is text.
     */
    const isBodyObject = ((typeof bodyValue) === 'object') && (bodyValue !== null);
    const bodyName = (isBodyObject && ('name' in bodyValue)
      && ((typeof bodyValue.name) === 'string'))
      ? bodyValue.name
      : '';
    if ((method === 'POST') && path.endsWith('/instances',)
      && (bodyName !== '')
      && (!world.instances.some(function same(instance,) {
        return instance.name === bodyName;
      },))) {
      createdInstances.push(bodyName,);
      world.instances.push({
        id: INSTANCE_ID,
        labels: { mvm: 'true', },
        name: bodyName,
        status: 'RUNNING',
        zone: ZONE,
      },);
      await writeWorld();
    }
    if ((method === 'DELETE') && path.includes('/instances/')) {
      httpsWrites.state.waitPolls = deleteWaitPolls;
      /**
       Name of the deleted instance.
       */
      const name = decodeURIComponent(path.split('/instances/')[1] ?? '',);
      deletedInstances.push(name,);
      world.instances.splice(
        0,
        world.instances.length,
        ...world.instances.filter(function keepsOther(instance,) {
          return instance.name !== name;
        },),
      );
      await writeWorld();
    }
    httpsWrites.handler(
      request,
      response,
      url,
    );
  },);
  /**
   Far-end tunnel server bridging mvm's own tunnel to the stand-in guest.
   */
  await using tunnels = await startFarEndTunnelServer({
    farEndScript,
    state,
  },);
  /**
   Folder holding the run's host keypair, so no ssh-keygen starts.
   */
  const keys = join(sandbox.state, 'gcloud-host',);
  await mkdir(keys, { recursive: true, },);
  await writeFile(join(keys, 'id_ed25519',), 'stand-in private key; no ssh reads it\n', { mode: 0o600, },);
  await writeFile(join(keys, 'id_ed25519.pub',), `${STAND_IN_PUBLIC_KEY}\n`,);
  /**
   Folder holding provider records; its fresh sweep stamp keeps the detached
   gone-run sweep worker from starting during this count.
   */
  const records = join(sandbox.home, 'provider-records',);
  await mkdir(records, { recursive: true, },);
  await writeFile(join(records, GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,), '',);
  /**
   Folder ledger files are written to.
   */
  const ledgerDir = join(sandbox.home, 'program-ledger',);
  await mkdir(ledgerDir, { recursive: true, },);
  /**
   Folder holding wrapper programs that log non-Node starts.
   */
  const programsDir = join(sandbox.home, 'program-wrappers',);
  await mkdir(programsDir, { recursive: true, },);
  /**
   Node preload that records every Node process start.
   */
  const preload = join(sandbox.home, 'preload.mjs',);
  await writeFile(
    preload,
    [
      "import { writeFileSync } from 'node:fs';",
      "import { join } from 'node:path';",
      "if (process.env.MVM_PROGRAM_LEDGER_SKIP !== '1') {",
      '  const dir = process.env.MVM_PROGRAM_LEDGER_DIR;',
      '  if (dir) {',
      '    writeFileSync(',
      '      join(dir, "node-" + String(process.pid) + ".json"),',
      '      JSON.stringify({ argv: process.argv, cwd: process.cwd() }),',
      '    );',
      '  }',
      '}',
      '',
    ].join('\n',),
  );
  /**
   Quotes one shell word for a POSIX shell.
   */
  function shellQuoted(word: string,): string {
    return `'${word.replaceAll("'", `'\\''`,)}'`;
  }
  /**
   Writes a wrapper shell script that logs its program name and execs a target.
   */
  async function writeWrapper({
    name,
    target,
    extraEnv = '',
  }: {
    readonly name: string;
    readonly target: string;
    readonly extraEnv?: string;
  },): Promise<void> {
    /**
     Path of the wrapper.
     */
    const path = join(programsDir, name,);
    await writeFile(
      path,
      [
        '#!/bin/sh',
        `printf '%s\\0' 'exec' ${shellQuoted(name,)} "$@" '' > "$MVM_PROGRAM_LEDGER_DIR/exec-$$.bin"`,
        `${extraEnv}exec ${shellQuoted(target,)} "$@"`,
        '',
      ].join('\n',),
    );
    await chmod(path, 0o700,);
  }
  await writeWrapper({
    name: 'git',
    target: '/usr/bin/git',
  },);
  await writeWrapper({
    name: 'gcloud',
    extraEnv: 'MVM_PROGRAM_LEDGER_SKIP=1 ',
    target: join(httpsFixture.bin, 'gcloud',),
  },);
  await writeWrapper({
    name: 'systemd-run',
    target: '/usr/bin/false',
  },);
  await writeWrapper({
    name: 'ssh-keygen',
    target: '/usr/bin/ssh-keygen',
  },);
  await writeWrapper({
    name: 'ssh',
    target: '/usr/bin/ssh',
  },);
  await writeWrapper({
    name: 'scp',
    target: '/usr/bin/scp',
  },);
  /**
   Short runtime folder holding the kept connection's socket.
   */
  const runtime = await mkdtemp(join(tmpdir(), 'mp-',),);
  /**
   Guard removing the short runtime folder once the case ends.
   */
  await using _runtime = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(runtime, { force: true, recursive: true, },);
    },
  };
  /**
   Checkout whose pushed commit the run starts on.
   */
  const git = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
  {
    /**
     Environment of the built command.
     */
    const env: Readonly<Record<string, string>> = {
      ...checkedSandboxEnvironment({
        env: {
          CLOUDSDK_CONFIG: httpsFixture.configDir,
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
          MVM_FAKE_GCLOUD_DIR: state,
          MVM_GCLOUD_COMPUTE_API_URL: server.apiUrl,
          MVM_GCLOUD_CONNECTION_IDLE_SECONDS: '60',
          MVM_GCLOUD_DATA_DIR: keys,
          MVM_GCLOUD_DESTROY_POLL_MS: '1',
          MVM_GCLOUD_IAP_TUNNEL_URL: tunnels.url,
          MVM_GCLOUD_QUOTA_RETRY_MS: '1',
          MVM_GCLOUD_SCP_COMMAND: JSON.stringify([STAND_IN_RUNTIME, standInSsh, 'scp',],),
          MVM_GCLOUD_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, standInSsh, 'ssh',],),
          MVM_GCLOUD_SSH_READY_POLL_MS: '1',
          MVM_PROGRAM_LEDGER_DIR: ledgerDir,
          MVM_PROVIDER_RECORDS_DIR: records,
          MVM_TEST_GCLOUD_ANSWER: '[]',
          MVM_TEST_GCLOUD_CALLS: httpsFixture.callsFile,
          MVM_TEST_GCLOUD_TOKEN: httpsFixture.freshToken,
          MVM_TEST_GCLOUD_TOKEN_FAIL: '0',
          NODE_OPTIONS: `--import=${pathToFileURL(preload,).href}`,
          PATH: `${programsDir}:${sandbox.bin}:${httpsFixture.bin}:/usr/bin`,
          XDG_CACHE_HOME: join(sandbox.home, '.cache',),
          XDG_RUNTIME_DIR: runtime,
        },
        home: sandbox.home,
      },),
    };
    /**
     What the built command answered.
     */
    const result = await runCli({
      args: [
        'run-commit',
        '--',
        ...commands,
      ],
      backendWords: ['--backend', 'gcloud',],
      cwd: git.work,
      env,
      sandbox,
    },);
    const endedAt = Date.now();
    /**
     Last change of the record the stand-in guest writes for each command it
     answered, which is its answer to the command phase.
     */
    const commandEndedAt = (await stat(join(
      state,
      'guest-ran.jsonl',
    ),)).mtimeMs;
    /**
     Raw ledger records before naming.
     */
    const raws = await readLedger(ledgerDir,);
    /**
     Every start named and checked against the needed list.
     */
    const ledger = raws.map(function named(raw,) {
      return startedProgramOf({
        raw,
        standInGcloud: join(httpsFixture.bin, 'gcloud',),
        standInSsh,
      },);
    },);
    return {
      candidateDisks: [...httpsWrites.state.disks.values()]
        .filter(function unclaimed(disk,) {
          return disk.labels?.['mvm-template'] === undefined;
        },)
        .map(function nameOf(disk,) {
          return disk.name;
        },),
      commandEndedAt,
      createdInstances,
      deleteRequests: server.requests
        .filter(function isInstanceDelete(request,) {
          return (request.method === 'DELETE') && request.path.includes('/instances/',);
        },)
        .length,
      deletedInstances,
      endedAt,
      ledger,
      operations: [...httpsWrites.state.operations.values()],
      result,
      waitPaths: server.requests
        .filter(function isOperationWait(request,) {
          return (request.method === 'POST') && request.path.endsWith('/wait',);
        },)
        .map(function pathOf(request,) {
          return request.path;
        },),
      worldInstances: world.instances.map(function nameOf(instance,) {
        return instance.name;
      },),
    };
  }
}

/**
 Counts program starts by purpose, sorted so two runs' counts compare.
 */
function purposesCounted(ledger: readonly StartedProgram[],): readonly string[] {
  /**
   Counts collected by purpose.
   */
  const counts = new Map<string, number>();
  for (const entry of ledger) {
    /**
     Key naming the program and purpose.
     */
    const key = `${entry.program}: ${entry.purpose}`;
    counts.set(key, (counts.get(key,) ?? 0) + 1,);
  }
  return [...counts.entries()]
    .map(function lineOf([key, count,],) {
      return `${key} x${String(count,)}`;
    },)
    .toSorted();
}

//endregion One whole run

//region Cases

/**
 One command line of the small size.
 */
const SMALL_COMMAND: readonly string[] = ['true',];

/**
 One command line of the large size: several shell commands in one line.
 */
const LARGE_COMMAND: readonly string[] = [
  'sh',
  '-c',
  'true; true; true; true; true',
];

/**
 Operation polls of the small size.
 */
const SMALL_WAIT_POLLS = 0;

/**
 Operation polls of the large size: one more poll per operation than the small
 size, so the start count can be compared across polls.
 */
const LARGE_WAIT_POLLS = 1;

/**
 Wait polls the delete operation answers RUNNING for: at the source's half-second
 poll between two waits, an awaited delete operation would take six times that,
 three seconds, past the two-second bound the run must keep.
 */
const DELETE_OPERATION_POLLS = 6;

/**
 Longest the run may take from the command's end to its own end: two seconds.
 */
const MAXIMUM_ANSWER_MS = 2_000;

await describe({
  name: 'one whole Google Cloud run-commit',
  concurrency: 1,
  children: [
    it({
      name: 'starts no gcloud, lists every started program with its reason, and starts the same count for a larger command and more polls',
      fn: async () => {
        /**
         The run with one command and no operation poll.
         */
        const small = await runWhole({
          commands: SMALL_COMMAND,
          waitPolls: SMALL_WAIT_POLLS,
        },);
        if (small.result.exitCode !== 0)
          throw new Error(`the small run exited ${String(small.result.exitCode,)}: ${small.result.stderr}`,);
        expect(small.result.exitCode,).toBe(0,);
        /**
         The run with several commands and one operation poll.
         */
        const large = await runWhole({
          commands: LARGE_COMMAND,
          waitPolls: LARGE_WAIT_POLLS,
        },);
        if (large.result.exitCode !== 0)
          throw new Error(`the large run exited ${String(large.result.exitCode,)}: ${large.result.stderr}`,);
        expect(large.result.exitCode,).toBe(0,);
        for (const run of [small, large,]) {
          expect(run.createdInstances.length,).toBeGreaterThan(0,);
          for (const created of run.createdInstances)
            expect(run.deletedInstances,).toContain(created,);
          expect(run.worldInstances,).toEqual([],);
          expect(run.candidateDisks,).toEqual([],);
          /**
           Starts of gcloud, with what each was for.
           */
          const gcloudStarts = run.ledger
            .filter(function isGcloud(entry,) {
              return entry.program === 'gcloud';
            },)
            .map(function lineOf(entry,) {
              return `${entry.program}: ${entry.purpose} (${entry.why})`;
            },);
          expect(gcloudStarts,).toEqual([],);
          for (const entry of run.ledger) {
            expect(WHY_BY_PROGRAM_AND_PURPOSE.get(`${entry.program}\u0000${entry.purpose}`,),).toBe(entry.why,);
          }
        }
        expect(small.ledger.length,).toBeGreaterThan(0,);
        expect(purposesCounted(large.ledger,),).toEqual(purposesCounted(small.ledger,),);
      },
      timeout: 300_000,
    },),
    it({
      name: 'answers within two seconds of the command end while the delete operation Google returned still runs',
      fn: async () => {
        /**
         The whole run, its delete operation answering RUNNING for six polls.
         */
        const run = await runWhole({
          commands: SMALL_COMMAND,
          deleteWaitPolls: DELETE_OPERATION_POLLS,
          waitPolls: SMALL_WAIT_POLLS,
        },);
        if (run.result.exitCode !== 0)
          throw new Error(`the run exited ${String(run.result.exitCode,)}: ${run.result.stderr}`,);
        expect(run.result.exitCode,).toBe(0,);
        expect(run.createdInstances.length,).toBeGreaterThan(0,);
        for (const created of run.createdInstances)
          expect(run.deletedInstances,).toContain(created,);
        expect(run.deleteRequests,).toBeGreaterThan(0,);
        expect(run.endedAt - run.commandEndedAt,).toBeLessThan(MAXIMUM_ANSWER_MS,);
        /**
         Operations the stand-in still answered as running when the run ended.
         */
        const running = run.operations.filter(function stillRunning(operation,) {
          return operation.status === 'RUNNING';
        },);
        expect(running.map(function nameOf(operation,) {
          return operation.name;
        },),).toHaveLength(1,);
        for (const operation of running) {
          expect(run.waitPaths.some(function waitsFor(path,) {
            return path.includes(operation.name,);
          },),).toBe(false,);
        }
      },
      timeout: 300_000,
    },),
  ],
},);

//endregion Cases
