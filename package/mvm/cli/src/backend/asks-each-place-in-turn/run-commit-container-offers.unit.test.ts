/**
 Controls for the Beam container `run-commit` port: the port is in the virtual
 provider's map, a container job over the `LXO` limit takes Beam's container
 sandbox and never a virtual machine, a refusal moves on to the next offer,
 every end of the run removes the container, the command's own streams and exit
 code survive success and failure, and both the Cloud Run skip reason and the
 final refusal name what was tried and passed over.

 Every provider is a stand-in, with fixture prices and disposable records; the
 built `mvm` code and the Beam command stand-in are exercised, and no real
 provider is reached.

 @module
 */

import {
  execFileSync,
  spawn as startProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  copyFile,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  ContainerRouteFailureError,
  GcloudRunCommitFailureError,
  LXO_JOB_THRESHOLD_PERCENT,
  LXO_THRESHOLD_PERCENT,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  defaultRunCommitPorts,
  type Backend,
  type BeamPriceListRead,
  type CloudRunPricedOffer,
  type CloudRunPriceListRead,
  type CreatedMachine,
  type GcloudPricedOffer,
  type GcloudPriceListRead,
  type LocalContainerToolchainCheck,
  type LocalResourceProbe,
  type LocalToolchainCheck,
  type ProviderName,
  type RunCommitPort,
  type VmInfo,
} from '../../../dist/final/node/index.mjs';
import { probeWithOnlyTheDiskBusy, } from '../fixture.probe-with-only-the-disk-busy.ts';
import {
  checkedSandboxEnvironment,
  createSandbox,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from '../beam/fixture.beam-world.ts';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} from '../price-lists/fixture.price-lists.ts';
import {
  it,
  LAST_RESORT_MS,
} from '../../fixture.test-limits.ts';
import { endAtTheLastResort, } from '../../fixture.wait-with-an-end.ts';

//region Stand-ins

/**
 One provider a stand-in stands for.
 */
type StandInKind = 'aws' | 'beam' | 'beam-container' | 'gcloud' | 'gcloud-run' | 'libvirt' | 'podman';

/**
 One stand-in provider's calls and held machines.
 */
type StandIn = {
  readonly kind: StandInKind;
  readonly backend: Backend;
  readonly machines: Map<string, VmInfo>;
  readonly creates: Parameters<Backend['create']>[0][];
  readonly destroys: string[];
  readonly execs: Parameters<Backend['exec']>[0][];
  createError?: Error;
  execError?: Error;
};

/**
 Builds one stand-in provider over an in-memory machine map.

 @param kind - provider this stand-in stands for

 @returns the stand-in

 @example
 ```ts
 const beamContainer = standIn('beam-container');
 ```
 */
function standIn(kind: StandInKind,): StandIn {
  /**
   Machines the stand-in holds.
   */
  const machines = new Map<string, VmInfo>();
  /**
   Calls the stand-in recorded.
   */
  const creates: Parameters<Backend['create']>[0][] = [];
  const destroys: string[] = [];
  const execs: Parameters<Backend['exec']>[0][] = [];
  /**
   The stand-in record its backend closes over.
   */
  const record: StandIn = {
    backend: {
      clone: async function clone(): Promise<void> {},
      create: async function create(args,): Promise<CreatedMachine> {
        creates.push(args,);
        if (record.createError !== undefined)
          throw record.createError;
        machines.set(
          args.name,
          {
            name: args.name,
            state: 'running',
          },
        );
        return {
          machineKind: (kind === 'podman') || (kind === 'beam-container') || (kind === 'gcloud-run')
            ? 'container'
            : 'virtual-machine',
          provider: kind,
          providerName: `${kind}-${args.name}`,
          sizeLine: `${kind} size for ${args.name}`,
        };
      },
      destroy: async function destroy(target,) {
        destroys.push(target.word,);
        machines.delete(target.word,);
      },
      destroyAll: async function destroyAll(): Promise<void> {
        machines.clear();
      },
      exec: async function exec(args,) {
        execs.push(args,);
        if (record.execError !== undefined)
          throw record.execError;
        return {
          exitCode: 0,
          stderr: '',
          stdout: '',
        };
      },
      leftovers: async function leftovers() {
        return [];
      },
      list: async function list(): Promise<readonly VmInfo[]> {
        return [...machines.values(),];
      },
      pullFile: async function pullFile() {
        return Buffer.from('',);
      },
      pushFile: async function pushFile(args,) {
        return args.guestPath;
      },
      run: async function run() {
        throw new Error('a stand-in run is never called directly',);
      },
      shell: async function shell(): Promise<void> {},
      sizes: async function sizes() {
        return { lines: [`${kind} sizes`,], };
      },
      update: async function update(): Promise<void> {},
    },
    creates,
    destroys,
    execs,
    kind,
    machines,
  };
  return record;
}

/**
 The containers a stand-in provider map holds for every provider name.

 @returns every provider's stand-in

 @example
 ```ts
 const providers = standIns();
 ```
 */
function standIns(): Readonly<Record<StandInKind, StandIn>> {
  return {
    aws: standIn('aws',),
    beam: standIn('beam',),
    'beam-container': standIn('beam-container',),
    gcloud: standIn('gcloud',),
    'gcloud-run': standIn('gcloud-run',),
    libvirt: standIn('libvirt',),
    podman: standIn('podman',),
  };
}

//endregion Stand-ins

//region World

/**
 The default ports that run through the stand-in providers. Those of Beam's and
 Google Cloud's machines start the real `beam` and `gcloud`, so no case has them.

 @param providers - every provider's stand-in

 @returns the ports of this workstation and of Beam's containers

 @example
 ```ts
 const ports = portsOfStandIns(standIns());
 ```
 */
function portsOfStandIns(providers: Readonly<Record<StandInKind, StandIn>>,): ReadonlyMap<ProviderName, RunCommitPort> {
  return new Map([...defaultRunCommitPorts({
    aws: providers.aws
      .backend,
    beam: providers.beam
      .backend,
    'beam-container': providers['beam-container'].backend,
    gcloud: providers.gcloud
      .backend,
    'gcloud-run': providers['gcloud-run'].backend,
    libvirt: providers.libvirt
      .backend,
    podman: providers.podman
      .backend,
  },),].filter(function staysHere([place,],) {
    return (place !== 'aws') && (place !== 'beam') && (place !== 'gcloud');
  },),);
}

/**
 A share above the `LXO` threshold, in percent.
 */
const OVER_PERCENT = LXO_THRESHOLD_PERCENT + 1;

/**
 A machine whose memory is above the `LXO` threshold.
 */
const OVER_THRESHOLD: LocalResourceProbe = {
  atOrAboveThreshold: true,
  readings: [{
    atOrAboveThreshold: true,
    fraction: OVER_PERCENT / 100,
    resource: 'memory',
    source: '/fixture/meminfo',
    status: 'measured',
    total: 100,
    used: OVER_PERCENT,
  },],
  thresholdResource: {
    atOrAboveThreshold: true,
    fraction: OVER_PERCENT / 100,
    resource: 'memory',
    source: '/fixture/meminfo',
    status: 'measured',
    total: 100,
    used: OVER_PERCENT,
  },
};

/**
 Whole, the base of a percentage.
 */
const PERCENT = 100;

/**
 Kibibytes per gibibyte, the unit `/proc/meminfo` counts in.
 */
const KIBIBYTES_PER_GIBIBYTE = 1_048_576;

/**
 An idle machine of a hundred gibibytes, one for each percent, so that a job's
 gibibytes are its own percentage: only the line for what a job asks can pass it
 over.

 @returns the probe

 @example
 ```ts
 const probe = idleMemoryProbe();
 ```
 */
function idleMemoryProbe(): LocalResourceProbe {
  return {
    atOrAboveThreshold: false,
    readings: [{
      atOrAboveThreshold: false,
      resource: 'memory',
      source: '/fixture/meminfo',
      status: 'measured',
      total: PERCENT * KIBIBYTES_PER_GIBIBYTE,
      used: 0,
    },],
  };
}

/**
 A machine with room under the `LXO` threshold.
 */
const ADMITTED: LocalResourceProbe = {
  atOrAboveThreshold: false,
  readings: [],
};

/**
 The container toolchain answer of a machine with Podman.
 */
const USABLE_CONTAINER_TOOLCHAIN: LocalContainerToolchainCheck = {
  platform: 'linux',
  podman: true,
  reason: '',
  usable: true,
};

/**
 The virtual-machine toolchain answer of a usable local backend.
 */
const USABLE_VM_TOOLCHAIN: LocalToolchainCheck = {
  kvm: true,
  platform: 'linux',
  qemuImg: true,
  reason: '',
  usable: true,
  virsh: true,
};

/**
 One case's stand-ins and backend.
 */
type World = {
  readonly backend: Backend;
  readonly providers: Readonly<Record<StandInKind, StandIn>>;
  readonly records: ReturnType<typeof createProviderRecordStore>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Builds one case's world with stand-in providers and fixture prices.

 @param options - price list answers, probe, toolchain and ports overrides

 @returns the world

 @example
 ```ts
 await using world = await buildWorld({});
 ```
 */
async function buildWorld({
  beamPrices,
  cloudRunOffers,
  containerToolchain = USABLE_CONTAINER_TOOLCHAIN,
  probe = ADMITTED,
  runCommitPorts,
}: {
  readonly beamPrices?: () => Promise<BeamPriceListRead>;
  readonly cloudRunOffers?: () => Promise<readonly CloudRunPricedOffer[]>;
  readonly containerToolchain?: LocalContainerToolchainCheck;
  readonly probe?: LocalResourceProbe;
  readonly runCommitPorts?: ReadonlyMap<ProviderName, RunCommitPort>;
} = {},): Promise<World> {
  /**
   Disposable record folder.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-run-commit-container-',
  ),);
  /**
   Records store of this case.
   */
  const records = createProviderRecordStore({
    dir,
    overrides: {
      isAlive: function alive(pid: number,): boolean {
        return pid === process.pid;
      },
      processStartOf: async function startOf(pid: number,) {
        return (pid === process.pid)
          ? { found: true as const, start: 'start-current', }
          : { found: false as const, gone: true, };
      },
    },
  },);
  /**
   Every provider's stand-in.
   */
  const providers = standIns();
  /**
   Attempt counter for deterministic records.
   */
  const attempts = { count: 0, };
  /**
   The assembled backend.
   */
  const backend = createAsksEachPlaceInTurnBackend({
    containerToolchain: async function containerToolchainAnswer(): Promise<LocalContainerToolchainCheck> {
      return containerToolchain;
    },
    isLocalCustomTemplate: async function notCustom(): Promise<boolean> {
      return false;
    },
    listCloudRunOffers: cloudRunOffers ?? async function defaultRunOffers(): Promise<readonly CloudRunPricedOffer[]> {
      return [{
        memoryGiB: 8,
        priceReadOn: FIXTURE_PRICE_READ_ON,
        priceStatus: 'current',
        priceUsdPerHour: 0.1,
        region: 'us-central1',
        vcpus: 4,
      },];
    },
    listGcloudOffers: async function defaultVmOffers(): Promise<readonly GcloudPricedOffer[]> {
      return [{
        custom: false,
        machineType: 'n4-highcpu-4',
        memoryGiB: 8,
        model: 'SPOT',
        priceReadOn: FIXTURE_PRICE_READ_ON,
        priceStatus: 'current',
        priceUsdPerHour: 0.001,
        region: 'northamerica-northeast1',
        vcpus: 4,
        zone: 'northamerica-northeast1-a',
      },];
    },
    logReadings: function log(): void {},
    newAttemptId: function nextAttempt(): string {
      attempts.count += 1;
      return `attempt-${String(attempts.count,)}`;
    },
    notifyOwner: async function notify() {
      return {
        failure: '',
        sent: true,
      };
    },
    now: function fixedNow(): Date {
      return new Date('2026-12-22T12:00:00Z',);
    },
    probeResources: async function probeAnswer(): Promise<LocalResourceProbe> {
      return probe;
    },
    providers: {
      aws: providers.aws.backend,
      beam: providers.beam.backend,
      'beam-container': providers['beam-container'].backend,
      gcloud: providers.gcloud.backend,
      'gcloud-run': providers['gcloud-run'].backend,
      libvirt: providers.libvirt.backend,
      podman: providers.podman.backend,
    },
    readBeamPriceList: beamPrices ?? async function beamRates(): Promise<BeamPriceListRead> {
      return fixtureBeamPriceListRead();
    },
    readCloudRunPriceList: async function cloudRunRates(): Promise<CloudRunPriceListRead> {
      return fixtureCloudRunPriceListRead();
    },
    readGcloudPriceList: async function gcloudRates(): Promise<GcloudPriceListRead> {
      return fixtureGcloudPriceListRead();
    },
    records,
    runCommitPorts: runCommitPorts ?? portsOfStandIns(providers,),
    spotProviderVerdicts: () => Promise.resolve(new Map(),),
    toolchain: async function vmToolchain(): Promise<LocalToolchainCheck> {
      return USABLE_VM_TOOLCHAIN;
    },
  },);
  return {
    backend,
    providers,
    records,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        dir,
        { force: true, recursive: true, },
      );
    },
  };
}

//endregion World

//region Git fixture and child

/**
 Lock file that marks a repository whose commands get the pinned build tools.
 */
const TOOLCHAIN_LOCK = 'chromapm.lock.json';

/**
 This repository's own lock file.
 */
const REPOSITORY_LOCK_PATH = join(
  import.meta.dirname,
  '../../../../../..',
  TOOLCHAIN_LOCK,
);

/**
 The environment a fixture's Git command runs with, isolated from the host.
 */
function gitEnvOf(sandbox: Sandbox,): NodeJS.ProcessEnv {
  return {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: sandbox.home,
  };
}

/**
 Runs one Git command in a fixture checkout with no global or system config.
 */
function gitIn({
  sandbox,
  work,
  args,
}: {
  readonly sandbox: Sandbox;
  readonly work: string;
  readonly args: readonly string[];
},): string {
  return execFileSync(
    standingGitProgram,
    [
      '-C',
      work,
      ...args,
    ],
    {
      encoding: 'utf8',
      env: gitEnvOf(sandbox,),
    },
  ).trim();
}

/**
 One floating checkout with its bare remote and pushed commit.
 */
type GitFixture = {
  readonly commit: string;
  readonly work: string;
};

/**
 Makes a checkout whose configured remote is an HTTPS-shaped URL rewritten to a
 local bare repository, with one pushed commit.
 */
async function gitFixture({
  sandbox,
  withBuildTools = false,
}: {
  readonly sandbox: Sandbox;
  readonly withBuildTools?: boolean;
},): Promise<GitFixture> {
  /**
   Directory holding both the checkout and the bare remote.
   */
  const root = join(
    sandbox.home,
    'fixture',
  );
  /**
   Bare repository path.
   */
  const bare = join(
    root,
    'bare.git',
  );
  /**
   Checkout path.
   */
  const work = join(
    root,
    'work',
  );
  await mkdir(
    bare,
    { recursive: true, },
  );
  await mkdir(
    work,
    { recursive: true, },
  );
  /**
   HTTPS-shaped configured remote, rewritten locally to the bare repository.
   */
  const remoteUrl = 'https://example.invalid/owner/repo.git';
  execFileSync(
    standingGitProgram,
    ['init', '--bare', '--quiet', bare,],
    {
      encoding: 'utf8',
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
    },
  );
  execFileSync(
    standingGitProgram,
    ['init', '--quiet', work,],
    {
      encoding: 'utf8',
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
    },
  );
  gitIn({
    args: ['config', 'user.email', 'test@example.invalid',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['config', 'user.name', 'Test',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['remote', 'add', 'origin', remoteUrl,],
    sandbox,
    work,
  },);
  gitIn({
    args: ['config', `url.${bare}.insteadOf`, remoteUrl,],
    sandbox,
    work,
  },);
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  gitIn({
    args: ['add', 'file.txt',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['commit', '--quiet', '--message', 'first', '--', 'file.txt',],
    sandbox,
    work,
  },);
  if (withBuildTools) {
    await copyFile(
      REPOSITORY_LOCK_PATH,
      join(
        work,
        TOOLCHAIN_LOCK,
      ),
    );
    gitIn({
      args: ['add', TOOLCHAIN_LOCK,],
      sandbox,
      work,
    },);
    gitIn({
      args: ['commit', '--quiet', '--message', 'the pinned tools', '--', TOOLCHAIN_LOCK,],
      sandbox,
      work,
    },);
  }
  gitIn({
    args: ['branch', '--move', 'main',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['push', '--quiet', 'origin', 'main',],
    sandbox,
    work,
  },);
  return {
    commit: gitIn({
      args: ['rev-parse', 'HEAD',],
      sandbox,
      work,
    },),
    work,
  };
}

/**
 The child fixture that runs the virtual provider over the threshold.
 */
const CHILD_PATH = join(
  import.meta.dirname,
  'fixture.run-commit-container-child.ts',
);

/**
 How often a case re-reads the stand-in calls while waiting for an exec.
 */
const CALL_POLL_MS = 50;

/**
 Starts one child run-commit over the threshold, its streams captured.

 @param options - sandbox, Beam stand-in state and fixture worktree

 @returns the child and a promise of its ending
 */
function startChild({
  sandbox,
  state,
  work,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly work: string;
},): {
  readonly child: ReturnType<typeof startProcess>;
  readonly ended: Promise<{
    readonly code?: number;
    readonly signal?: NodeJS.Signals;
    readonly stderr: string;
    readonly stdout: string;
  }>;
} {
  const child = startProcess(
    process.execPath,
    [CHILD_PATH,],
    {
      cwd: work,
      env: checkedSandboxEnvironment({
        env: {
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
          PATH: '/usr/bin:/bin',
          ...beamEnv({ state, }),
        },
        home: sandbox.home,
      },),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Ends the child should it never close.
   */
  const bound = endAtTheLastResort({ child, },);
  const stdout: Buffer[] = [];
  const stderr: Buffer[] = [];
  child.stdout?.on('data', (chunk: Buffer,) => {
    stdout.push(chunk,);
  },);
  child.stderr?.on('data', (chunk: Buffer,) => {
    stderr.push(chunk,);
  },);
  const closed = once(child, 'close',);
  const ended = (async function waitForClose() {
    const result: readonly unknown[] = await closed;
    bound.throwIfEnded();
    return {
      ...(((typeof result[0]) === 'number') ? { code: result[0], } : {}),
      ...(((typeof result[1]) === 'string')
        ? { signal: result[1] as NodeJS.Signals, }
        : {}),
      stderr: Buffer.concat(stderr,).toString('utf8',),
      stdout: Buffer.concat(stdout,).toString('utf8',),
    };
  })();
  return { child, ended, };
}

/**
 Whether one Beam CLI invocation names the given container subcommand.

 @param call - words the stand-in recorded

 @param subcommand - container subcommand to match

 @returns true when the call runs that subcommand
 */
function isContainerSubcommand(call: readonly string[], subcommand: string,): boolean {
  /**
   Where the container subcommand stands.
   */
  if (!call.includes('container',))
    return false;
  const at = call.indexOf('container',);
  return call[at + 1] === subcommand;
}

/**
 Waits until the Beam stand-in recorded one `container exec` call.

 @param child - child whose early end rejects the wait

 @param state - Beam stand-in state directory
 */
async function waitForContainerExec({
  child,
  state,
}: {
  readonly child: ReturnType<typeof startProcess>;
  readonly state: string;
},): Promise<void> {
  /**
   Deadline for the call to appear.
   */
  const deadline = performance.now() + LAST_RESORT_MS;
  for (;;) {
    // oxlint-disable-next-line no-await-in-loop -- the call log is the only event this wait can read
    const calls = await beamCalls({ state, },);
    if (calls.some(function isContainerExec(call,) {
      return isContainerSubcommand(call, 'exec',);
    },))
      return;
    if (child.exitCode !== null)
      throw new Error('the child ended before the stand-in recorded a container exec call',);
    if (performance.now() >= deadline)
      throw new Error('the stand-in recorded no container exec call before the deadline',);
    // oxlint-disable-next-line no-await-in-loop -- the pause between two reads is the wait itself
    await delay(CALL_POLL_MS,);
  }
}

//endregion Git fixture and child

await describe({
  name: 'Beam container run-commit offers',
  concurrency: 1,
  children: [
    it({
      name: 'places the beam-container port in the default map, forwards every offer field and leaves gcloud-run out',
      fn: async () => {
        /**
         Every provider's stand-in.
         */
        const providers = standIns();
        /**
         The default port map built over them.
         */
        const ports = defaultRunCommitPorts({
          aws: providers.aws.backend,
          beam: providers.beam.backend,
          'beam-container': providers['beam-container'].backend,
          gcloud: providers.gcloud.backend,
          'gcloud-run': providers['gcloud-run'].backend,
          libvirt: providers.libvirt.backend,
          podman: providers.podman.backend,
        },);
        expect(ports.get('beam-container')?.kind,).toBe('beam-container',);
        expect(ports.get('gcloud-run'),).toBeUndefined();
        await ports
          .get('beam-container')
          ?.createMachine({
            cpuTier: 'performance',
            location: 'us-central1',
            memoryGiB: 4,
            name: 'dev-01',
            provisioningModel: 'SPOT',
            quotaWaitSeconds: 7,
            serverType: 'n4-highcpu-4',
            templateName: 'wt-fixture',
            templatePresent: false,
            vcpus: 2,
          },);
        /**
         The create request the Beam container port sent its backend.
         */
        const [forwarded,] = providers['beam-container'].creates;
        expect(forwarded,).toMatchObject({
          cpuTier: 'performance',
          location: 'us-central1',
          memoryGiB: 4,
          name: 'dev-01',
          provisioningModel: 'SPOT',
          quotaWaitSeconds: 7,
          serverType: 'n4-highcpu-4',
          vcpus: 2,
        },);
        // The sandbox is made for one command, so it gets the lifetime no command meets.
        expect(forwarded?.forOneCommand,).toBe(true,);
        expect(forwarded?.image,).toBeUndefined();
      },
    },),
    it({
      name: 'does not choose this workstation for a run-commit with a rental kind',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({},);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ prefix: 'rq', rental: 'on-demand', words: ['true',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(world.providers.podman.creates,).toHaveLength(0,);
        expect(world.providers.libvirt.creates,).toHaveLength(0,);
        expect(world.providers['beam-container'].creates,).toHaveLength(1,);
      },
    },),
    it({
      name: 'names the way without a rental kind when no rented run-commit place is left',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({ runCommitPorts: new Map(), },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        let said = '';
        try {
          await world.backend.runCommit?.({ prefix: 'rq', rental: 'on-demand', words: ['true',], },);
        }
        catch (error: unknown) {
          said = caughtValueText(error,);
        }
        expect(said,).toContain('no rented place is left',);
        expect(said,).toContain('--no-spot',);
        expect(said,).toContain('--rental on-demand',);
      },
    },),
    it({
      name: 'runs a container job on beam-container when this workstation is over the limit and never a virtual machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({ probe: OVER_THRESHOLD, },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ prefix: 'rq', words: ['true',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(outcome?.machineGone,).toBe(true,);
        expect(world.providers['beam-container'].creates,).toHaveLength(1,);
        expect(world.providers['beam-container'].execs,).toHaveLength(1,);
        expect(world.providers['beam-container'].destroys,).toHaveLength(1,);
        for (const kind of ['beam', 'gcloud', 'gcloud-run', 'libvirt', 'podman',] as const) {
          expect(world.providers[kind].creates,).toHaveLength(0,);
        }
        expect(world.providers['beam-container'].machines.size,).toBe(0,);
      },
    },),
    it({
      name: 'asks this workstation last when its load passed it over and no other place has room',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({ probe: OVER_THRESHOLD, },);
        world.providers['beam-container'].createError = new ContainerRouteFailureError({
          kind: 'capacity',
          message: 'no spare capacity',
        },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ prefix: 'rq', words: ['true',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(world.providers['beam-container'].creates,).toHaveLength(1,);
        expect(world.providers.podman.creates,).toHaveLength(1,);
      },
    },),
    it({
      name: 'runs here and says so when a cloud refuses for a reason that is not room',
      fn: async (ctx,) => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({ probe: OVER_THRESHOLD, },);
        world.providers['beam-container'].createError = new ContainerRouteFailureError({
          kind: 'request',
          message: 'the token was not accepted',
        },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        /**
         What the run wrote to standard error, where `run-commit` puts its
         progress.
         */
        const said: string[] = [];
        ctx.sinon.stub(process.stderr, 'write',).callsFake(function capture(chunk: unknown,): boolean {
          said.push(String(chunk,),);
          return true;
        },);
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ prefix: 'rq', words: ['true',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(world.providers['beam-container'].creates,).toHaveLength(1,);
        expect(world.providers.podman.creates,).toHaveLength(1,);
        expect(said.join('',),).toContain('a cloud refused for a reason that is not room: beam-container: the token was not accepted',);
      },
    },),
    it({
      name: 'gives a job that needs the build tools to a Beam machine and to no Beam container, whose system is too old for them',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, withBuildTools: true, },);
        /**
         Stand-ins behind the ports of this case.
         */
        const asked = standIns();
        const ports = portsOfStandIns(asked,);
        const container = ports.get('beam-container',);
        if (container === undefined)
          throw new Error('the stand-ins have no Beam container port',);
        /**
         How often a Beam machine was asked for.
         */
        const machine = { creates: 0, };
        await using world = await buildWorld({
          probe: OVER_THRESHOLD,
          runCommitPorts: new Map<ProviderName, RunCommitPort>([
            ...ports,
            [
              'beam',
              {
                ...container,
                createMachine: async function fullBeam(): Promise<CreatedMachine> {
                  machine.creates += 1;
                  throw new Error('no machine in this case',);
                },
                isRecoverableCreateFailure: function neverRecoverable(): boolean {
                  return false;
                },
                kind: 'beam',
              },
            ],
          ],),
        },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ prefix: 'rq', words: ['pants', '--version',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(machine.creates,).toBe(1,);
        expect(asked['beam-container'].creates,).toHaveLength(0,);
        // This workstation stands last for its load and takes what no cloud took.
        expect(asked.podman.creates,).toHaveLength(1,);
      },
    },),
    it({
      name: 'gives a job that needs the desktop to a Google Cloud machine and to no older system',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, withBuildTools: true, },);
        /**
         Stand-ins behind the ports of this case.
         */
        const asked = standIns();
        const ports = portsOfStandIns(asked,);
        const container = ports.get('beam-container',);
        if (container === undefined)
          throw new Error('the stand-ins have no Beam container port',);
        /**
         The Beam container port as a fully typed value for this case's ports.
         */
        const containerPort: RunCommitPort = container;
        /**
         One stand-in port for a named provider.
         */
        function standInPort(kind: 'beam' | 'gcloud',): RunCommitPort {
          return {
            ...containerPort,
            createMachine: async function createFor(request,) {
              return await asked[kind].backend.create({ name: request.name, },);
            },
            destroyMachine: async function destroyFor({ name, },) {
              await asked[kind].backend.destroy({ word: name, },);
            },
            kind,
          };
        }
        await using world = await buildWorld({
          probe: OVER_THRESHOLD,
          runCommitPorts: new Map<ProviderName, RunCommitPort>([
            ...ports,
            ['beam', standInPort('beam',),],
            ['gcloud', standInPort('gcloud',),],
          ],),
        },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ addedNeeds: ['desktop',], prefix: 'rq', words: ['true',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(asked.gcloud.creates,).toHaveLength(1,);
        for (const kind of ['aws', 'beam', 'beam-container', 'gcloud-run', 'libvirt', 'podman',] as const)
          expect(asked[kind].creates,).toHaveLength(0,);
      },
    },),
    it({
      name: 'asks no other place, this workstation included, once a signal interrupted the create at the cheapest',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        /**
         Stand-ins behind the ports of this case.
         */
        const asked = standIns();
        const ports = portsOfStandIns(asked,);
        const container = ports.get('beam-container',);
        if (container === undefined)
          throw new Error('the stand-ins have no Beam container port',);
        /**
         How often Google Cloud was asked for a machine.
         */
        const google = { creates: 0, };
        await using world = await buildWorld({
          probe: OVER_THRESHOLD,
          runCommitPorts: new Map<ProviderName, RunCommitPort>([
            ...ports,
            [
              'gcloud',
              {
                ...container,
                createMachine: async function interruptedCreate(): Promise<CreatedMachine> {
                  google.creates += 1;
                  throw new GcloudRunCommitFailureError({
                    kind: 'interrupted',
                    message: 'the create was interrupted by SIGINT',
                  },);
                },
                isRecoverableCreateFailure: function neverRecoverable(): boolean {
                  return false;
                },
                kind: 'gcloud',
              },
            ],
          ],),
        },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        let caught: unknown;
        try {
          await world.backend.runCommit?.({ prefix: 'rq', words: ['true',], },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('interrupted by SIGINT',);
        expect(google.creates,).toBe(1,);
        expect(asked['beam-container'].creates,).toHaveLength(0,);
        expect(asked.podman.creates,).toHaveLength(0,);
      },
    },),
    it({
      name: 'takes a job on the job line here without asking another place',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({ probe: idleMemoryProbe(), },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ memoryGiB: LXO_JOB_THRESHOLD_PERCENT, prefix: 'rq', words: ['true',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(world.providers['beam-container'].creates,).toHaveLength(0,);
        expect(world.providers.podman.creates,).toHaveLength(1,);
      },
    },),
    it({
      name: 'sends a job past the job line to another place first',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({ probe: idleMemoryProbe(), },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ memoryGiB: LXO_JOB_THRESHOLD_PERCENT + 1, prefix: 'rq', words: ['true',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(world.providers['beam-container'].creates,).toHaveLength(1,);
        expect(world.providers.podman.creates,).toHaveLength(0,);
      },
    },),
    ...([
      {
        share: LXO_THRESHOLD_PERCENT - 1,
        stays: true,
      },
      {
        share: LXO_THRESHOLD_PERCENT,
        stays: false,
      },
    ]).map(function busyDiskCase({ share, stays, },): ReturnType<typeof it> {
      return it({
        name: `${stays ? 'keeps a container job here' : 'sends a container job away'} when processor and memory are idle and the disk is busy ${String(share,)}% of the time`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          const fixture = await gitFixture({ sandbox, },);
          await using world = await buildWorld({ probe: await probeWithOnlyTheDiskBusy(share,), },);
          const previous = process.cwd();
          using _cwd = {
            [Symbol.dispose](): void {
              process.chdir(previous,);
            },
          };
          process.chdir(fixture.work,);
          const outcome = await world.backend.runCommit?.({ prefix: 'rq', words: ['true',], },);
          expect(outcome?.exitCode,).toBe(0,);
          expect(world.providers.podman.creates,).toHaveLength(stays ? 1 : 0,);
          expect(world.providers['beam-container'].creates,).toHaveLength(stays ? 0 : 1,);
        },
      },);
    },),
    it({
      name: 'moves past a local Podman capacity refusal to the beam-container offer',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({ probe: ADMITTED, },);
        world.providers.podman.createError = new ContainerRouteFailureError({
          kind: 'capacity',
          message: 'Podman had no room for the container',
        },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        const outcome = await world.backend.runCommit?.({ prefix: 'rq', words: ['true',], },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(world.providers.podman.creates,).toHaveLength(1,);
        expect(world.providers['beam-container'].creates,).toHaveLength(1,);
        expect(world.providers['beam-container'].destroys,).toHaveLength(1,);
        expect(world.providers['beam-container'].machines.size,).toBe(0,);
        for (const kind of ['beam', 'gcloud', 'gcloud-run', 'libvirt',] as const) {
          expect(world.providers[kind].creates,).toHaveLength(0,);
        }
      },
    },),
    it({
      name: 'prints the command own output and removes the beam container after a successful run',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            containerExecReply: {
              exit_code: 0,
              stderr: 'the stand-in command error\n',
              stdout: 'the stand-in command output\n',
            },
          },
        },);
        const { ended, } = startChild({
          sandbox,
          state,
          work: fixture.work,
        },);
        const ending = await ended;
        expect(ending.code,).toBe(0,);
        expect(ending.stdout,).toContain('the stand-in command output',);
        expect(ending.stderr,).toContain('the stand-in command error',);
        expect(ending.stderr,).toContain('no standing filesystem between executions',);
        expect(Object.keys((await readBeamWorld({ state, },)).containers ?? {},),).toEqual([],);
        expect((await beamCalls({ state, },)).some(function isStop(call,) {
          return isContainerSubcommand(call, 'stop',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'prints the command own output, error and exit code when the beam-container command fails, and removes the container',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            containerExecReply: {
              exit_code: 7,
              stderr: 'the failing command error\n',
              stdout: 'the failing command output\n',
            },
          },
        },);
        const { ended, } = startChild({
          sandbox,
          state,
          work: fixture.work,
        },);
        const ending = await ended;
        expect(ending.code,).toBe(7,);
        expect(ending.stdout,).toContain('the failing command output',);
        expect(ending.stderr,).toContain('the failing command error',);
        expect(Object.keys((await readBeamWorld({ state, },)).containers ?? {},),).toEqual([],);
      },
    },),
    it({
      name: 'removes the beam container when the run fails after its create',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({ probe: OVER_THRESHOLD, },);
        world.providers['beam-container'].execError = new Error('the container exec failed',);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        let caught: unknown;
        try {
          await world.backend.runCommit?.({ prefix: 'rq', words: ['true',], },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect(world.providers['beam-container'].creates,).toHaveLength(1,);
        expect(world.providers['beam-container'].destroys,).toHaveLength(1,);
        expect(world.providers['beam-container'].machines.size,).toBe(0,);
      },
    },),
    it({
      name: 'removes the beam container when SIGTERM interrupts a running run-commit',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { containerExecHeld: true, },
        },);
        const { child, ended, } = startChild({
          sandbox,
          state,
          work: fixture.work,
        },);
        using _killChild = {
          [Symbol.dispose](): void {
            if (child.exitCode === null)
              child.kill('SIGKILL',);
          },
        };
        await waitForContainerExec({ child, state, },);
        child.kill('SIGTERM',);
        /**
         What the interrupted child answered.
         */
        const ending = await ended;
        expect(ending.signal,).toBe('SIGTERM',);
        expect(Object.keys((await readBeamWorld({ state, },)).containers ?? {},),).toEqual([],);
        expect((await beamCalls({ state, },)).some(function isStop(call,) {
          return isContainerSubcommand(call, 'stop',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'gives a container job to a Beam machine when Beam has no room for the container, and keeps no template of it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            containerCreateFails: 'Error: no spare capacity for the sandbox\n',
          },
        },);
        const { ended, } = startChild({
          sandbox,
          state,
          work: fixture.work,
        },);
        const ending = await ended;
        expect(ending.code,).toBe(0,);
        expect(ending.stderr,).toContain('no spare capacity for the sandbox',);
        expect(ending.stderr,).toContain('this workstation',);
        /**
         What the stand-in was asked, each call as one line.
         */
        const asked = (await beamCalls({ state, },)).map(function lineOf(call,) {
          return call.join(' ',);
        },);
        expect(asked.some(function makesAMachine(line,) {
          return line.includes('vm new',);
        },),).toBe(true,);
        expect(asked.some(function savesATemplate(line,) {
          return line.includes('template create',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'names every passed-over offer and --needs-vm when no offer has a run-commit port',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        await using world = await buildWorld({
          probe: OVER_THRESHOLD,
          runCommitPorts: new Map<ProviderName, RunCommitPort>(),
        },);
        const previous = process.cwd();
        using _cwd = {
          [Symbol.dispose](): void {
            process.chdir(previous,);
          },
        };
        process.chdir(fixture.work,);
        let caught: unknown;
        try {
          await world.backend.runCommit?.({ prefix: 'rq', words: ['true',], },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        /**
         The final message a person reads.
         */
        const { message, } = caught as Error;
        expect(message,).toContain('no provider offer can run this job',);
        // Every listing was read,
        // so this is no lack of machines and keeps the ordinary exit status.
        expect((caught as Error).name,).toBe('Error',);
        expect(message,).toContain('this workstation',);
        expect(message,).toContain('memory',);
        expect(message,).toContain('gcloud-run',);
        expect(message,).toContain('no standing filesystem between executions',);
        expect(message,).toContain('--needs-vm',);
        for (const kind of ['beam', 'beam-container', 'gcloud', 'gcloud-run', 'libvirt', 'podman',] as const) {
          expect(world.providers[kind].creates,).toHaveLength(0,);
        }
      },
    },),
  ],
},);
