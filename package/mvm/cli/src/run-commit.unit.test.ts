/**
 Controls for `mvm --backend beam run-commit`: host preflight refusals, the guest
 checkout script and the end-to-end command through the built `mvm` and the
 stand-in Beam command.

 Every repository fixture is a throwaway checkout and bare remote under the test
 sandbox, with a local `insteadOf` rewrite so the configured remote is an
 HTTPS-shaped URL the host preflight can test without network or credentials.

 @module
 */

import { execFileSync, spawn as startProcess, spawnSync, } from 'node:child_process';
import { once, } from 'node:events';
import {
  existsSync,
  watch,
} from 'node:fs';
import {
  appendFile,
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  MS_PER_HOUR,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  acquireRunCommitLock,
  anonymousRemoteUrlOf,
  GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  GCLOUD_PROJECT_ENV,
  GCLOUD_ZONES_ENV,
  GUEST_METRICS_VERSION,
  RUN_COMMIT_METRICS_PATH,
  RUN_RECORDS_DIR_ENV,
  RUN_RECORD_VERSION,
  RUN_COMMIT_SETUP_MARKER,
  createLibvirtRunCommitPort,
  jobKeyOf,
  GCLOUD_GUEST_IO_WEIGHT_AVAILABLE,
  GCLOUD_HYPERDISK_QUOTA_METRIC,
  RUN_COMMIT_KEPT_DISK_LIFETIME_MS,
  gcloudGuestCommandWords,
  isFullCommitHashOf,
  readToolchainPins,
  resultTargetsOf,
  RUN_COMMIT_DISK_WEIGHT,
  RUN_COMMIT_FETCH_BOUNDS,
  RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV,
  RUN_COMMIT_REPOSITORY_DIR,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  RUN_COMMIT_NO_MACHINE_EXIT_STATUS,
  runCommitNeedsOf,
  runCommitPreparationScriptOf,
  runCommitScriptOf,
  worktreeMachineNameOf,
  LXO_THRESHOLD_PERCENT,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  type RunCommitCreateRequest,
  type RunCommitPort,
} from '../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  MVM_UNDER_TEST,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import { prepareStandInGuest, } from './backend/gcloud/fixture.gcloud-guest-files.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  gcloudHostKeyEnv,
} from './backend/gcloud/fixture.gcloud-world.ts';
import {
  ageKeptTypes,
  keptTypesFiles,
} from './backend/gcloud/fixture.gcloud-kept-types.ts';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
} from './backend/price-lists/fixture.price-lists.ts';
import { probeWithOnlyTheDiskBusy, } from './backend/fixture.probe-with-only-the-disk-busy.ts';
import {
  copyGitRepository,
  FIXTURE_REMOTE_URL,
} from './fixture.git-repository.ts';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';
import {
  it,
  LAST_RESORT_MS,
  UNDECIDING_QUOTA_WAIT_SECONDS,
} from './fixture.test-limits.ts';
import { releaseStandIns, } from './fixture.stand-in-hold.ts';
import { endAtTheLastResort, } from './fixture.wait-with-an-end.ts';

//region Helpers

/**
 The directory holding the host's plain `git` for the tests, where no wrapper
 launcher needs Node on the restricted test `PATH`.
 */
const GIT_DIRECTORY = '/usr/bin';

/**
 Deadline of one listing call in the late-listing cases, small so the test does
 not wait a real minute.
 */
const LATE_LISTING_TIMEOUT_MS = 3_000;

/**
 Bounded wait for an answer in the late-listing cases, small so the test does
 not wait two real minutes.
 */
const LATE_LISTING_ANSWER_WAIT_MS = 12_000;

/**
 Deadline of one listing call when no listing ever answers. It only decides how
 long the case lasts: a slower computer changes nothing about its end.
 */
const NEVER_ANSWERED_LISTING_TIMEOUT_MS = 1_000;

/**
 Bounded wait for an answer when no listing ever answers, for the same reason
 shorter than the wait of the case whose second listing has to arrive.
 */
const NEVER_ANSWERED_LISTING_WAIT_MS = 4_000;

/**
 Pause between two listing tries in the late-listing cases.
 */
const LATE_LISTING_ANSWER_PAUSE_MS = 1;

/**
 The account processor quota refusal a real shared-tier create answered on
 2026-12-17, recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
 */
const REAL_ACCOUNT_QUOTA_MESSAGE = 'concurrency_limit_reached: cpu quota exceeded';

/**
 One fixture checkout with its bare remote.
 */
type GitFixture = {
  readonly bare: string;
  readonly commit: string;
  readonly work: string;
};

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
 Copies the process's shared pushed repository into one case's sandbox: a checkout whose configured remote is an
 HTTPS-shaped URL rewritten to a local bare repository, with one pushed commit and, for a case that needs one the
 remote does not hold, a second commit that is not pushed.
 */
async function gitFixture({
  sandbox,
  label = 'fixture',
  pushed = true,
}: {
  readonly sandbox: Sandbox;
  readonly label?: string;
  readonly pushed?: boolean;
},): Promise<GitFixture> {
  /**
   The copied checkout, its bare remote and the pushed commit.
   */
  const copied = await copyGitRepository({
    root: join(
      sandbox.home,
      label,
    ),
  },);
  await appendFile(
    join(
      sandbox.home,
      'global-gitconfig',
    ),
    `[url "${copied.bare}"]\n\tinsteadOf = ${FIXTURE_REMOTE_URL}\n`,
  );
  if (pushed)
    return copied;
  /**
   The copied checkout, which gets the commit its remote does not hold.
   */
  const { work, } = copied;
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'two\n',
  );
  gitIn({
    args: ['add', 'file.txt',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['commit', '--quiet', '--message', 'second', '--', 'file.txt',],
    sandbox,
    work,
  },);
  return {
    ...copied,
    commit: gitIn({
      args: ['rev-parse', 'HEAD',],
      sandbox,
      work,
    },),
  };
}

/**
 The environment a test's CLI needs to find both the stand-in Beam command and
 the host's Git for its preflight.
 */
function cliEnv({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},): Record<string, string> {
  return {
    ...beamEnv({ state, }),
    GIT_CONFIG_GLOBAL: join(
      sandbox.home,
      'global-gitconfig',
    ),
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
  };
}

/**
 The words after `vm` and its subcommand of one recorded stand-in call.

 @param call - recorded call

 @returns the words after `vm <subcommand>`

 @example
 ```ts
 subcommandOf(['--no-input', 'vm', 'exec', 'name']);
 ```
 */
function subcommandOf(call: readonly string[],): string[] {
  /**
   Where `vm` stands.
   */
  const at = call.indexOf('vm',);
  return call.slice(at + 1,);
}

/**
 Writes one made-up successful measured record for the fixture's job under a
 records folder, at the given processor count and memory.

 @param fields - folder to write into and size to record

 @returns the records folder path
 */
async function writeFixtureRunRecord({
  directory,
  memoryGiB,
  vcpus,
}: {
  readonly directory: string;
  readonly memoryGiB: number;
  readonly vcpus: number;
},): Promise<string> {
  await mkdir(directory, { recursive: true, },);
  /**
   Job identity a fixture worktree's `run-commit -- true` records under.
   */
  const job = {
    command: 'true',
    packageFolder: '.',
    repository: 'https://example.invalid/owner/repo.git',
  };
  await writeFile(
    join(directory, `${jobKeyOf(job,)}.json`,),
    JSON.stringify({
      job,
      records: [
        {
          commandSeconds: 10,
          cost: { amount: 0.001, currency: 'USD', },
          date: '2026-12-25T10:00:00.000Z',
          job,
          kind: 'virtual-machine',
          provider: 'beam',
          size: { memoryGiB, vcpus, },
          setupSeconds: 20,
          status: 0,
          usage: {
            averageProcessors: vcpus * 0.6,
            commandSeconds: 10,
            cpuSeconds: 12,
            highestProcessors: vcpus * 0.75,
            machineCreateSeconds: 5,
            memoryKills: 0,
            peakMemoryBytes: 536_870_912,
            setupSeconds: 20,
          },
          version: RUN_RECORD_VERSION,
        },
      ],
      version: RUN_RECORD_VERSION,
    },),
  );
  return directory;
}

/**
 Reads the value after one flag in a recorded argument vector.

 @param args - argument vector

 @param flag - flag whose value follows it

 @returns the value, or empty text when the flag is absent
 */
function flagValueOf({ args, flag }: {
  readonly args: readonly string[];
  readonly flag: string;
},): string {
  /**
   Position of the flag in the argument vector.
   */
  const at = args.indexOf(flag,);
  return (at === (-1)) ? '' : args[at + 1] ?? '';
}

/**
 Whether a machine name is the ephemeral shape under one prefix.

 @param name - full machine name

 @param prefix - expected full prefix, defaulting to `mvm-`

 @returns whether it has the prefix and a 4-or-8 digit lowercase hexadecimal suffix
 */
function isEphemeralMachineName(name: string, prefix?: string,): boolean {
  /**
   Part before the random suffix marker and its hexadecimal digits.
   */
  const markerAt = name.lastIndexOf('-e',);
  if (markerAt <= 0)
    return false;
  /**
   Random hexadecimal suffix after the marker.
   */
  const suffix = name.slice(markerAt + 2,);
  if ((suffix.length !== 4) && (suffix.length !== 8))
    return false;
  if ((prefix !== undefined) && (name.slice(0, markerAt + 2) !== prefix))
    return false;
  for (const character of suffix) {
    if (!'0123456789abcdef'.includes(character,))
      return false;
  }
  return true;
}

/**
 Whether a name is a worktree-derived template shape.

 @param name - template name

 @param prefix - expected prefix, defaulting to `wt-`

 @returns whether it has the prefix and 12 lowercase hexadecimal digits
 */
function isWorktreeTemplateName(name: string, prefix?: string,): boolean {
  /**
   Where the eight hexadecimal digest characters start after a hyphen.
   */
  const markerAt = name.lastIndexOf('-',);
  if ((markerAt <= 0) || (name.length !== (markerAt + 1 + 8)))
    return false;
  if ((prefix !== undefined) && (!name.startsWith(prefix,)))
    return false;
  for (const character of name.slice(markerAt + 1,)) {
    if (!'0123456789abcdef'.includes(character,))
      return false;
  }
  return true;
}

/**
 One minimal lock file with every row the guest preparation reads.

 @returns the lock's JSON text
 */
function toolchainLockTextOf(): string {
  return JSON.stringify({
    tools: {
      'cargo:cargo-nextest': {
        artifacts: {
          'linux-arm64': {
            sha256: '1'.repeat(64,),
            url: 'https://example.invalid/cargo-nextest-arm64.tar.gz',
          },
          'linux-x64': {
            sha256: '2'.repeat(64,),
            url: 'https://example.invalid/cargo-nextest-x64.tar.gz',
          },
        },
        version: '9.9.9',
      },
      'cargo:cargo-ndk': {
        artifacts: {},
        version: '4.1.2',
      },
      'age': {
        artifacts: {
          'linux-x64': {
            sha256: '9c'.repeat(32,),
            url: 'https://example.invalid/age.tar.gz',
          },
        },
        version: '1.4.0',
      },
      'cargo-binstall': {
        artifacts: {
          'linux-x64': {
            sha256: '9d'.repeat(32,),
            url: 'https://example.invalid/cargo-binstall.tgz',
          },
        },
        version: '1.31.0',
      },
      'cargo:monochromatic-cargo-shadow': {
        artifacts: {
          'linux-x64': {
            sha256: '9'.repeat(64,),
            url: 'https://example.invalid/cargo-shadow.tar.gz',
          },
        },
        version: '0.1.5-alpha.66',
      },
      'cargo:monochromatic-file-enforcer-cli': {
        artifacts: {
          'linux-x64': {
            sha256: '9e'.repeat(32,),
            url: 'https://example.invalid/file-enforcer.tar.gz',
          },
        },
        version: '0.1.4-alpha.14',
      },
      'cargo:monochromatic-git-policy-cli': {
        artifacts: {
          'linux-x64': {
            sha256: 'c'.repeat(64,),
            url: 'https://example.invalid/git-policy-cli.tar.gz',
          },
        },
        version: '0.6.1-alpha.100',
      },
      'cargo:monochromatic-lint': {
        artifacts: {
          'linux-x64': {
            sha256: 'b'.repeat(64,),
            url: 'https://example.invalid/linter.tar.gz',
          },
        },
        version: '1.2.3',
      },
      'cargo:slint-viewer': {
        artifacts: {},
        version: '1.19.1',
      },
      'cargo:dylint-link': {
        artifacts: {},
        version: '6.8.0',
      },
      'ripgrep': {
        artifacts: {
          'linux-x64': {
            sha256: '9f'.repeat(32,),
            url: 'https://example.invalid/ripgrep.tar.gz',
          },
        },
        version: '16.0.0',
      },
      'sops': {
        artifacts: {
          'linux-x64': {
            sha256: 'a1'.repeat(32,),
            url: 'https://example.invalid/sops-amd64',
          },
        },
        version: '3.13.3',
      },
      'android-sdk': {
        artifacts: {
          'linux-x64': {
            sha256: 'e'.repeat(64,),
            url: 'https://example.invalid/android-commandlinetools.zip',
          },
        },
        env: {
          ANDROID_HOME: 'android-sdk/24.0',
          ANDROID_SDK_ROOT: 'android-sdk/24.0',
        },
        options: {
          androidPackages: ['platforms/android-37.2', 'build-tools/37.0.0', 'build-tools/36.0.0', 'platform-tools',],
        },
        version: '24.0',
      },
      java: {
        artifacts: {
          'linux-x64': {
            sha256: 'd'.repeat(64,),
            url: 'https://example.invalid/java.tar.gz',
          },
        },
        env: {
          JAVA_HOME: 'java/temurin-21.0.13.1+2.0.LTS',
        },
        version: 'temurin-21.0.13.1+2.0.LTS',
      },
      node: {
        artifacts: {
          'linux-x64': {
            sha256: 'a'.repeat(64,),
            url: 'https://example.invalid/node.tar.gz',
          },
        },
        version: '99.0.0',
      },
      pants: {
        artifacts: {
          'linux-x64': {
            sha256: 'f'.repeat(64,),
            url: 'https://example.invalid/pants',
          },
        },
        version: '2.33.2',
      },
      pnpm: {
        artifacts: {
          'linux-x64': {
            sha256: 'c'.repeat(64,),
            url: 'https://example.invalid/pnpm.tar.gz',
          },
        },
        version: '12.0.0',
      },
      pwsh: {
        artifacts: {
          'linux-arm64': {
            sha256: '4'.repeat(64,),
            url: 'https://example.invalid/powershell-arm64.tar.gz',
          },
          'linux-x64': {
            sha256: '3'.repeat(64,),
            url: 'https://example.invalid/powershell-x64.tar.gz',
          },
        },
        version: '7.7.1',
      },
      rust: {
        options: {
          rustComponents: ['clippy', 'rustfmt',],
        },
        version: 'nightly-2099-01-01',
      },
    },
  },);
}

/**
 Starts one CLI child from a fixture worktree and answers its streams and exit.

 @param args - words after the backend words
 @param sandbox - sandbox whose home and PATH the child gets
 @param state - Beam stand-in state directory
 @param work - fixture worktree folder
 @returns the child and a promise of its ending

 @example
 ```ts
 const { child, ended } = await startRunCommitChild({ args: ['run-commit', '--', 'true'], sandbox, state, work });
 ```
 */
async function startRunCommitChild({
  args,
  sandbox,
  state,
  work,
}: {
  readonly args: readonly string[];
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly work: string;
},): Promise<{
  readonly child: ReturnType<typeof startProcess>;
  readonly ended: Promise<{
    readonly code: number;
    readonly stderr: string;
    readonly stdout: string;
  }>;
}> {
  const child = startProcess(
    MVM_UNDER_TEST.program,
    [
      ...MVM_UNDER_TEST.words,
      '--backend',
      'beam',
      ...args,
    ],
    {
      cwd: work,
      env: checkedSandboxEnvironment({
        env: {
          MVM_QEMU_IMG_COMMAND: '',
          MVM_VIRSH_COMMAND: '',
          ...cliEnv({ sandbox, state, }),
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
      code: ((typeof result[0]) === 'number') ? result[0] : 1,
      stderr: Buffer.concat(stderr,).toString('utf8',),
      stdout: Buffer.concat(stdout,).toString('utf8',),
    };
  })();
  return { child, ended, };
}

/**
 Waits until a condition holds, woken by a change in the stand-in state folder
 rather than by a poll interval; the enclosing test timeout bounds a failure.

 @param state - stand-in state directory

 @param condition - whether the event this wait expects has happened

 @param child - child process whose early ending rejects the wait

 @param what - text for the error when the child ends first
 */
async function waitForStateEvent({
  child,
  condition,
  state,
  what,
}: {
  readonly child: ReturnType<typeof startProcess>;
  readonly condition: () => Promise<boolean>;
  readonly state: string;
  readonly what: string;
},): Promise<void> {
  if (await condition())
    return;
  await new Promise<void>(function waitForEvent(resolve, reject,) {
    /**
     Whether this wait already finished and whether one condition check is running.
     */
    const stateObject = {
      checking: false,
      finished: false,
    };
    /**
     Directory watcher for the stand-in state folder.
     */
    const watcher = watch(state,);
    watcher.unref();
    /**
     Closes the watcher and child listener once the outcome is known.
     */
    const cleanup = (): void => {
      watcher.close();
      child.off('close', onClose,);
    };
    const finish = (): void => {
      if (stateObject.finished)
        return;
      stateObject.finished = true;
      cleanup();
      resolve();
    };
    const fail = (error: Error,): void => {
      if (stateObject.finished)
        return;
      stateObject.finished = true;
      cleanup();
      reject(error,);
    };
    const check = async (): Promise<void> => {
      if ((stateObject.finished || stateObject.checking))
        return;
      stateObject.checking = true;
      try {
        if (await condition())
          finish();
      }
      catch (error: unknown) {
        fail(Error.isError(error,) ? error : new Error(String(error,),),);
      }
      stateObject.checking = false;
    };
    const onClose = (): void => {
      fail(new Error(what,),);
    };
    watcher.on('error', fail,);
    watcher.on('change', function checkChanged(): void {
      void check();
    },);
    watcher.on('rename', function checkRenamed(): void {
      void check();
    },);
    child.once('close', onClose,);
    void check();
  },);
}

/**
 Waits until the stand-in recorded one `vm exec` call.

 @param child - child process recording the calls

 @param state - Beam stand-in state directory
 */
async function waitForAnExecCall({
  child,
  state,
}: {
  readonly child: ReturnType<typeof startProcess>;
  readonly state: string;
},): Promise<void> {
  await waitForStateEvent({
    child,
    condition: async function hasExecCall(): Promise<boolean> {
      const calls = await beamCalls({ state, },);
      return calls.some(function isExec(call,) {
        /**
         Where `vm` stands.
         */
        const at = call.indexOf('vm',);
        return call[at + 1] === 'exec';
      },);
    },
    state,
    what: 'the stand-in never recorded a vm exec call before the child ended',
  },);
}

/**
 Waits until the stand-in reports that a hanging create has recorded its machine.

 @param child - child process running the create

 @param state - Beam stand-in state directory
 */
async function waitForNewStarted({
  child,
  state,
}: {
  readonly child: ReturnType<typeof startProcess>;
  readonly state: string;
},): Promise<void> {
  await waitForStateEvent({
    child,
    condition: async function hasMarker(): Promise<boolean> {
      return existsSync(join(
        state,
        'new-started',
      ),);
    },
    state,
    what: 'the stand-in never reported a create started before the child ended',
  },);
}

/**
 The environment a Google Cloud run-commit child needs: stand-in commands, a
 host keypair, disposable records and the host's Git.

 @param sandbox - sandbox supplying the home

 @param state - Google Cloud stand-in state directory

 @returns environment variables for the child
 */
async function gcloudCliEnv({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},): Promise<Record<string, string>> {
  /**
   Folder the provider records and the sweep stamp live in.
   */
  const records = join(
    sandbox.home,
    'provider-records',
  );
  await mkdir(records, { recursive: true, },);
  // A fresh sweep stamp keeps the detached once-in-ten-minutes gone-run sweep
  // worker from starting beside these run-commit cases, which do not test it.
  await writeFile(
    join(
      records,
      GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
    ),
    '',
  );
  /**
   Zones the stand-in world offers, in its order.
   */
  const zones = ((await readGcloudWorld({ state, })).zones ?? [])
    .map(function zoneName(zone,) {
      return zone.name;
    },);
  return {
    ...gcloudEnv({ state, }),
    ...await gcloudHostKeyEnv({ sandbox, }),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    // Name the stand-in's project and zones so no gcloud call has to read them.
    [GCLOUD_PROJECT_ENV]: 'stand-in-project',
    ...(zones.length === 0 ? {} : { [GCLOUD_ZONES_ENV]: zones.join(',',), }),
    MVM_PROVIDER_RECORDS_DIR: records,
    PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
  };
}

/**
 The standard zones a Google Cloud run-commit stand-in offers, Montreal first.
 */
function gcloudStandardZones() {
  return [
    { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
    { name: 'northamerica-northeast1-b', region: 'northamerica-northeast1', status: 'UP', },
  ] as const;
}

/**
 The machine types the Google Cloud run-commit stand-in offers.
 */
function gcloudStandardMachineTypes() {
  return [
    { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
    { guestCpus: 4, memoryMb: 16_384, name: 'n4-standard-4', zone: 'northamerica-northeast1-a', },
    { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-b', },
  ] as const;
}

/**
 Starts one Google Cloud run-commit CLI child from a fixture worktree.

 @param args - words after the backend words

 @param sandbox - sandbox whose home and PATH the child gets

 @param state - Google Cloud stand-in state directory

 @param work - fixture worktree folder

 @returns the child and a promise of its ending
 */
async function startGcloudRunCommitChild({
  args,
  sandbox,
  state,
  work,
}: {
  readonly args: readonly string[];
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly work: string;
},): Promise<{
  readonly child: ReturnType<typeof startProcess>;
  readonly ended: Promise<{
    readonly code: number;
    readonly stderr: string;
    readonly stdout: string;
  }>;
}> {
  const child = startProcess(
    MVM_UNDER_TEST.program,
    [
      ...MVM_UNDER_TEST.words,
      '--backend',
      'gcloud',
      ...args,
    ],
    {
      cwd: work,
      env: checkedSandboxEnvironment({
        env: {
          MVM_QEMU_IMG_COMMAND: '',
          MVM_VIRSH_COMMAND: '',
          ...await gcloudCliEnv({ sandbox, state, }),
        },
        home: sandbox.home,
      },),
      stdio: ['ignore', 'pipe', 'pipe',],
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
      code: ((typeof result[0]) === 'number') ? result[0] : 1,
      stderr: Buffer.concat(stderr,).toString('utf8',),
      stdout: Buffer.concat(stdout,).toString('utf8',),
    };
  })();
  return { child, ended, };
}

/**
 Waits until the Google Cloud stand-in recorded one `compute ssh` call.

 @param child - child process recording the calls

 @param state - stand-in state directory
 */
async function waitForGcloudSshCall({
  child,
  state,
}: {
  readonly child: ReturnType<typeof startProcess>;
  readonly state: string;
},): Promise<void> {
  await waitForStateEvent({
    child,
    condition: async function hasSshCall(): Promise<boolean> {
      const calls = await gcloudCalls({ state, },);
      return calls.some(function isSsh(call,) {
        return (call[0] === 'compute') && (call[1] === 'ssh');
      },);
    },
    state,
    what: 'the stand-in never recorded a compute ssh call before the child ended',
  },);
}

/**
 Poll interval of the background disk removal waits, in milliseconds.
 */
const BACKGROUND_DISK_POLL_MS = 10;

/**
 Waits until the Google Cloud stand-in world no longer holds one named disk.

 @param state - stand-in state directory

 @param name - disk name that should go

 @throws Error when the disk still stands at the wait's bound
 */
async function waitForWorldDiskGone({
  name,
  state,
}: {
  readonly name: string;
  readonly state: string;
},): Promise<void> {
  /**
   Time this wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one bounded poll of the stand-in world per interval
    const world = await readGcloudWorld({ state, },);
    if (!(world.disks ?? []).some(function same(disk,) {
      return disk.name === name;
    },))
      return;
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between reads
    await wait(BACKGROUND_DISK_POLL_MS,);
  }
  throw new Error(`the disk ${name} still stood after ${String(LAST_RESORT_MS,)}ms`,);
}

/**
 Waits until the detached kept-disk sweep worker leaves its failure line.

 @param sandbox - test sandbox holding this home's provider records

 @throws Error when no failure line appears at the wait's bound
 */
async function waitForKeptDiskFailureLine({
  sandbox,
}: {
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   Folder lines of failed kept-disk removals live in.
   */
  const dir = join(sandbox.home, 'provider-records', 'gcloud-kept-disk-messages',);
  /**
   Time this wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one bounded poll of the message folder per interval
    const entries = await (async function entriesOrNone(): Promise<readonly string[]> {
      try {
        return await readdir(dir,);
      }
      catch (error: unknown) {
        if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
          return [];
        throw error;
      }
    })();
    if (entries.some(function isLine(name,) {
      return name.startsWith('gcloud-kept-disk.',) && name.endsWith('.txt',);
    },))
      return;
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between reads
    await wait(BACKGROUND_DISK_POLL_MS,);
  }
  throw new Error(`no kept-disk failure line appeared within ${String(LAST_RESORT_MS,)}ms`,);
}

/**
 Waits until the Google Cloud stand-in records a `compute disks delete` call
 naming one disk.

 @param state - stand-in state directory

 @param name - disk name the call should name

 @throws Error when no such call was recorded at the wait's bound
 */
async function waitForGcloudDiskDeleteCall({
  name,
  state,
}: {
  readonly name: string;
  readonly state: string;
},): Promise<void> {
  /**
   Time this wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one bounded poll of the stand-in calls per interval
    const calls = await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'delete', },);
    if (calls.some(function namesDisk(call,) {
      return call.includes(name,);
    },))
      return;
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between reads
    await wait(BACKGROUND_DISK_POLL_MS,);
  }
  throw new Error(`no compute disks delete call named ${name} was recorded within ${String(LAST_RESORT_MS,)}ms`,);
}

/**
 Calls of the Google Cloud stand-in with one subcommand pair.

 @param state - stand-in state directory

 @param first - first word, such as `compute`

 @param second - second word, such as `instances`

 @param third - third word, such as `create`

 @returns matching argument vectors
 */
async function gcloudCallsOf({
  first,
  second,
  state,
  third,
}: {
  readonly first: string;
  readonly second?: string;
  readonly state: string;
  readonly third?: string;
},): Promise<readonly (readonly string[])[]> {
  return (await gcloudCalls({ state, },)).filter(function matches(call,) {
    return (call[0] === first)
      && ((second === undefined) || (call[1] === second))
      && ((third === undefined) || (call[2] === third));
  },);
}

/**
 Builds one fake `run-commit` port a virtual order case can place in the chain.

 @param kind - provider word the port stands for

 @param calls - call log every operation appends to

 @param records - provider record store the create reads

 @param options - answers this port's create and recoverability give

 @returns the fake port
 */
function fakeVirtualRunCommitPort({
  calls,
  kind,
  options = {},
  recordedProviders,
  records,
}: {
  readonly calls: string[];
  readonly kind: 'beam' | 'gcloud' | 'libvirt' | 'podman';
  readonly options?: {
    readonly createError?: Error;
    readonly recoverable?: boolean;
    readonly templates?: readonly string[];
  };
  readonly recordedProviders: string[];
  readonly records: ReturnType<typeof createProviderRecordStore>;
},): RunCommitPort {
  return {
    kind,
    fullNameOf: (name) => (kind === 'libvirt') ? name : `mvm-${name}`,
    validateName: (name) => { calls.push(`${kind}:validate:${name}`,); },
    listTemplates: () => Promise.resolve(options.templates ?? [],),
    createTemplate: async () => { calls.push(`${kind}:createTemplate`,); },
    removeTemplate: async () => { calls.push(`${kind}:removeTemplate`,); },
    createMachine: async (request: RunCommitCreateRequest,) => {
      calls.push(`${kind}:createMachine`,);
      const held = await records.read(request.name,);
      recordedProviders.push(((typeof held) === 'symbol') ? 'none' : held.provider,);
      if (options.createError !== undefined)
        throw options.createError;
      return { provider: kind, providerName: `mvm-${request.name}`, sizeLine: `${kind} size`, };
    },
    streamCommand: async () => {
      calls.push(`${kind}:stream`,);
      return 0;
    },
    pullFile: () => Promise.resolve(Buffer.from('',),),
    destroyMachine: async () => { calls.push(`${kind}:destroy`,); },
    mayStillStandSentence: (name) => `may still stand: ${name}`,
    isRecoverableCreateFailure: () => options.recoverable ?? false,
    templateIsReplacedAtomically: kind === 'libvirt',
  };
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: anonymousRemoteUrlOf.name,
      children: [
        it({
          name: 'strips credentials, query and fragment from HTTPS and rewrites SSH and scp forms',
          fn: async () => {
            expect(
              anonymousRemoteUrlOf('https://user:token@example.invalid/owner/repo.git?x=1#frag',),
            ).toEqual({
              kind: 'anonymous',
              url: 'https://example.invalid/owner/repo.git',
            },);
            expect(anonymousRemoteUrlOf('git@example.invalid:owner/repo.git',),)
              .toEqual({
                kind: 'anonymous',
                url: 'https://example.invalid/owner/repo.git',
              },);
            expect(anonymousRemoteUrlOf('ssh://git@example.invalid:2222/owner/repo.git',),)
              .toEqual({
                kind: 'anonymous',
                url: 'https://example.invalid/owner/repo.git',
              },);
          },
        },),
        it({
          name: 'refuses local paths, file URLs and empty text',
          fn: async () => {
            await using homeDirectory = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-commit-home-',),);
            const repository = join(homeDirectory.path, 'repo',);
            expect(anonymousRemoteUrlOf(repository,),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf(`file://${repository}`,),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf('   ',),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf('https://example.invalid/',),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf('example.invalid:owner/repo.git',),)
              .toEqual({
                kind: 'anonymous',
                url: 'https://example.invalid/owner/repo.git',
              },);
            expect(anonymousRemoteUrlOf('not a remote',),).toEqual({ kind: 'refused', },);
          },
        },),
      ],
    },),
    describe({
      name: isFullCommitHashOf.name,
      children: [
        it({
          name: 'accepts only 40 or 64 lowercase hexadecimal characters',
          fn: async () => {
            expect(
              isFullCommitHashOf('a'.repeat(40,),),
            ).toBe(true,);
            expect(
              isFullCommitHashOf('0'.repeat(64,),),
            ).toBe(true,);
            expect(
              isFullCommitHashOf('a'.repeat(39,),),
            ).toBe(false,);
            expect(
              isFullCommitHashOf('A'.repeat(40,),),
            ).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: runCommitScriptOf.name,
      children: [
        it({
          name: 'checks out the exact commit anonymously, keeps ignored files and runs the quoted command',
          fn: async () => {
            /**
             Commit hash the script checks.
             */
            const commit = 'a'.repeat(40,);
            /**
             The generated guest script.
             */
            const script = runCommitScriptOf({
              source: {
                commit,
                remoteUrl: 'https://example.invalid/owner/repo.git',
              },
              words: ['sh', '-c', 'echo "it\'s here"',],
            },);
            expect(script,).toContain(`git -C '${RUN_COMMIT_REPOSITORY_DIR}' fetch --quiet --depth=1 origin '${commit}'`,);
            expect(script,).toContain(`if GIT_HTTP_LOW_SPEED_LIMIT=${String(RUN_COMMIT_FETCH_BOUNDS.rentedLowSpeedLimitBytesPerSecond,)} `,);
            expect(script,).toContain(`fetch_low_speed_time="\${${RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV}:-${String(RUN_COMMIT_FETCH_BOUNDS.lowSpeedTimeSeconds,)}}"`,);
            expect(script,).toContain('/.git/shallow.lock',);
            expect(script,).toContain('mvm run-commit: fetch attempt',);
            expect(script,).toContain(`git -C '${RUN_COMMIT_REPOSITORY_DIR}' clean --force -d --quiet`,);
            expect(script,).not.toContain(' clean --force -x',);
            expect(script,).toContain(`cd '${RUN_COMMIT_REPOSITORY_DIR}'`,);
            expect(script,).toContain(`'sh' '-c' 'echo "it'\\''s here"'`,);
            expect(script,).toContain('export GIT_TERMINAL_PROMPT=0',);
            expect(script,).toContain(`exec 9>'${RUN_COMMIT_REPOSITORY_DIR}.lock'`,);
            expect(script,).toContain('if ! flock --nonblock 9; then',);
            expect(script,).toContain('exit 75',);
            expect(script,).toContain('wait for it to finish, or run this command with another --name',);
          },
        },),
        it({
          name: 'treats one word as a whole shell line and refuses no words',
          fn: async () => {
            expect(runCommitScriptOf({
              source: {
                commit: 'b'.repeat(40,),
                remoteUrl: 'https://example.invalid/owner/repo.git',
              },
              words: ['printf "one; two"',],
            },),).toContain('\nprintf "one; two"\n',);
            let caught: unknown;
            try {
              runCommitScriptOf({
                source: {
                  commit: 'b'.repeat(40,),
                  remoteUrl: 'https://example.invalid/owner/repo.git',
                },
                words: [],
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('needs a command line after --',);
          },
        },),
        it({
          name: 'goes on after a failing step of the command line and answers with the status of its last one',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Checkout and bare remote the script fetches from.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             Stand-in `sync` under the sandbox home.
             */
            const standIn = await installGuestSyncStandIn({ home: sandbox.home, });
            /**
             Status the last step of the line ends with.
             */
            const lastStatus = 3;
            /**
             The script as a machine runs it, with its checkout inside the sandbox.
             */
            const script = runCommitScriptOf({
              home: sandbox.home,
              repositoryDir: join(sandbox.home, 'machine', 'repository',),
              source: {
                commit: fixture.commit,
                remoteUrl: fixture.bare,
              },
              words: [`false; echo "went on with $a_name_nobody_set"; exit ${String(lastStatus,)}`,],
            },);
            const ran = spawnSync(
              'sh',
              ['-c', script,],
              {
                encoding: 'utf8',
                env: {
                  ...gitEnvOf(sandbox,),
                  // A rented machine has the plain Git, and a wrapper first on this PATH refuses the script's own reset.
                  PATH: `${standIn.directory}:${GIT_DIRECTORY}:${process.env.PATH ?? ''}`,
                },
              },
            );
            expect(ran.stdout,).toBe('went on with \n',);
            expect(ran.status,).toBe(lastStatus,);
          },
        },),
        it({
          name: 'prepares the toolchain before the command',
          fn: async () => {
            /**
             The generated guest script.
             */
            const script = runCommitScriptOf({
              preparation: ['echo prepared',],
              source: {
                commit: 'c'.repeat(40,),
                remoteUrl: 'https://example.invalid/owner/repo.git',
              },
              words: ['true',],
            },);
            expect(script,).toContain('echo prepared',);
            expect(script.indexOf('echo prepared',),).toBeLessThan(script.indexOf('\ntrue\n',),);
          },
        },),
      ],
    },),
    describe({
      name: 'run-commit toolchain pins and needs',
      children: [
        it({
          name: 'reads pins from the lock and prepares only what the command needs',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const root = join(sandbox.home, 'lock-root',);
            await mkdir(join(root, 'package', 'rust-crate'), { recursive: true, },);
            await mkdir(join(root, 'package', 'js-package'), { recursive: true, },);
            await mkdir(join(root, 'package', 'plain-package'), { recursive: true, },);
            await writeFile(join(root, 'chromapm.lock.json',), toolchainLockTextOf(),);
            await writeFile(join(root, 'package', 'rust-crate', 'Cargo.toml',), '',);
            await writeFile(join(root, 'package', 'js-package', 'package.json',), '{}',);
            const rustNeeds = await runCommitNeedsOf({
              root,
              words: ['pants', '--no-pantsd', 'export-codegen', '//package/rust-crate:test',],
            },);
            expect(rustNeeds,).toEqual({
              lockRoot: root,
              needsAndroidSdk: false,
              needsCCompiler: true,
              needsDesktop: false,
              needsJava: false,
              needsQmlRuntime: false,
              needsToolchain: true,
              needsWindowsTarget: false,
              needsWorkspace: false,
              needsAndroidNdk: false,
              reasons: { android: [], androidNdk: [], desktop: [], java: [], npm: [], pinnedTools: ['pants',], qml: [], rust: ['package/rust-crate',], windowsTarget: [], },
            },);
            const jsNeeds = await runCommitNeedsOf({
              root,
              words: ['pants', '--no-pantsd', 'export-codegen', '//package/js-package:build',],
            },);
            expect(jsNeeds,).toEqual({
              lockRoot: root,
              needsAndroidSdk: false,
              needsCCompiler: false,
              needsDesktop: false,
              needsJava: false,
              needsQmlRuntime: false,
              needsToolchain: true,
              needsWindowsTarget: false,
              needsWorkspace: true,
              needsAndroidNdk: false,
              reasons: { android: [], androidNdk: [], desktop: [], java: [], npm: ['package/js-package',], pinnedTools: ['pants',], qml: [], rust: [], windowsTarget: [], },
            },);
            await mkdir(join(root, 'package', 'rust-crate-with-typescript'), { recursive: true, },);
            await writeFile(join(root, 'package', 'rust-crate-with-typescript', 'Cargo.toml',), '',);
            await writeFile(
              join(root, 'package', 'rust-crate-with-typescript', 'BUILD',),
              'adhoc_tool(\n    name="lint.types",\n    runnable="//:tsrs",\n)\n',
            );
            const mixedNeeds = await runCommitNeedsOf({
              root,
              words: ['pants', '--no-pantsd', 'export-codegen', '//package/rust-crate-with-typescript:lint.types',],
            },);
            expect(mixedNeeds,).toEqual({
              lockRoot: root,
              needsAndroidSdk: false,
              needsCCompiler: true,
              needsDesktop: false,
              needsJava: false,
              needsQmlRuntime: false,
              needsToolchain: true,
              needsWindowsTarget: false,
              needsWorkspace: true,
              needsAndroidNdk: false,
              reasons: { android: [], androidNdk: [], desktop: [], java: [], npm: ['package/rust-crate-with-typescript',], pinnedTools: ['pants',], qml: [], rust: ['package/rust-crate-with-typescript',], windowsTarget: [], },
            },);
            const plainPackageNeeds = await runCommitNeedsOf({
              root,
              words: ['pants', '--no-pantsd', 'export-codegen', '//package/plain-package:build',],
            },);
            expect(plainPackageNeeds,).toEqual({
              lockRoot: root,
              needsAndroidSdk: false,
              needsCCompiler: false,
              needsDesktop: false,
              needsJava: false,
              needsQmlRuntime: false,
              needsToolchain: true,
              needsWindowsTarget: false,
              needsWorkspace: false,
              needsAndroidNdk: false,
              reasons: { android: [], androidNdk: [], desktop: [], java: [], npm: [], pinnedTools: ['pants',], qml: [], rust: [], windowsTarget: [], },
            },);
            const plain = await runCommitNeedsOf({
              root,
              words: ['uname', '-a',],
            },);
            expect(plain,).toEqual({
              lockRoot: root,
              needsAndroidSdk: false,
              needsCCompiler: false,
              needsDesktop: false,
              needsJava: false,
              needsQmlRuntime: false,
              needsToolchain: false,
              needsWindowsTarget: false,
              needsWorkspace: false,
              needsAndroidNdk: false,
              reasons: { android: [], androidNdk: [], desktop: [], java: [], npm: [], pinnedTools: [], qml: [], rust: [], windowsTarget: [], },
            },);
            const tsrsNeeds = await runCommitNeedsOf({
              root,
              words: ['tsrs', '--noEmit',],
            },);
            expect(tsrsNeeds,).toEqual({
              lockRoot: root,
              needsAndroidSdk: false,
              needsCCompiler: false,
              needsDesktop: false,
              needsJava: false,
              needsQmlRuntime: false,
              needsToolchain: true,
              needsWindowsTarget: false,
              needsWorkspace: true,
              needsAndroidNdk: false,
              reasons: { android: [], androidNdk: [], desktop: [], java: [], npm: ['tsrs',], pinnedTools: [], qml: [], rust: [], windowsTarget: [], },
            },);
            const noLock = await runCommitNeedsOf({
              root: sandbox.home,
              words: ['cargo', 'test',],
            },);
            expect(noLock,).toEqual({
              needsAndroidSdk: false,
              needsCCompiler: false,
              needsDesktop: false,
              needsJava: false,
              needsQmlRuntime: false,
              needsToolchain: false,
              needsWindowsTarget: false,
              needsWorkspace: false,
              needsAndroidNdk: false,
              reasons: { android: [], androidNdk: [], desktop: [], java: [], npm: [], pinnedTools: [], qml: [], rust: [], windowsTarget: [], },
            },);
          },
        },),
        it({
          name: 'finds the Android SDK needed by Gradle packages and Android tool commands',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const root = join(sandbox.home, 'lock-root',);
            await mkdir(join(root, 'package', 'linter', 'kotlin'), { recursive: true, },);
            await mkdir(join(root, 'package', 'music-player', 'android-app'), { recursive: true, },);
            await writeFile(join(root, 'chromapm.lock.json',), toolchainLockTextOf(),);
            await writeFile(join(root, 'package', 'linter', 'kotlin', 'gradlew',), '#!/bin/sh\n',);
            await writeFile(
              join(root, 'package', 'music-player', 'android-app', 'BUILD',),
              'extra_env_vars=["ANDROID_HOME", "ANDROID_NDK_HOME"]\n',
            );
            const gradleNeeds = await runCommitNeedsOf({
              root,
              words: ['pants', '--no-pantsd', 'export-codegen', '//package/linter/kotlin:test',],
            },);
            expect(gradleNeeds.needsAndroidSdk,).toBe(true,);
            expect(gradleNeeds.needsAndroidNdk,).toBe(false,);
            const androidAppNeeds = await runCommitNeedsOf({
              root,
              words: ['pants', '--no-pantsd', 'export-codegen', '//package/music-player/android-app:test.unit',],
            },);
            expect(androidAppNeeds.needsAndroidSdk,).toBe(true,);
            expect(androidAppNeeds.needsAndroidNdk,).toBe(true,);
            const toolNeeds = await runCommitNeedsOf({
              root,
              words: ['adb', 'devices',],
            },);
            expect(toolNeeds.needsAndroidSdk,).toBe(true,);
            expect(toolNeeds.needsAndroidNdk,).toBe(false,);
            const plainNeeds = await runCommitNeedsOf({
              root,
              words: ['uname', '-a',],
            },);
            expect(plainNeeds.needsAndroidSdk,).toBe(false,);
            expect(plainNeeds.needsAndroidNdk,).toBe(false,);
          },
        },),
        it({
          name: 'reads the locked releases and builds the preparation script from them',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const root = join(sandbox.home, 'lock-root',);
            await mkdir(root, { recursive: true, },);
            await writeFile(join(root, 'chromapm.lock.json',), toolchainLockTextOf(),);
            const { digest, pins, } = await readToolchainPins({ root, },);
            expect(pins.node.release,).toBe('99.0.0',);
            expect(pins.pnpm.release,).toBe('12.0.0',);
            expect(pins.rust.release,).toBe('nightly-2099-01-01',);
            expect(pins.rust.components,).toEqual(['clippy', 'rustfmt',],);
            expect(pins.nextest.url,).toBe('https://get.nexte.st/9.9.9/linux',);
            expect(pins.pants.release,).toBe('2.33.2',);
            expect(pins.pants.url,).toBe('https://example.invalid/pants',);
            expect(pins.pants.sha256,).toBe('f'.repeat(64,),);
            expect(digest,).toHaveLength(32,);
            const rustText = (await runCommitPreparationScriptOf({
              needsAndroidSdk: false,
              needsWorkspace: false,
              pins,
              root,
            },)).join('\n',);
            expect(rustText,).toContain('https://example.invalid/node.tar.gz',);
            expect(rustText,).toContain('https://example.invalid/pnpm.tar.gz',);
            expect(rustText,).toContain('--profile minimal --component \'clippy\' --component \'rustfmt\'',);
            expect(rustText,).toContain('apt-get --option Acquire::Retries=2 --yes --no-install-recommends install $missing_packages',);
            expect(rustText,).toContain('https://example.invalid/linter.tar.gz',);
            expect(rustText,).not.toContain('pnpm install --frozen-lockfile',);
            expect(rustText,).toContain('https://example.invalid/pants',);
            expect(rustText,).toContain(`printf '%s  %s\\n' ${'f'.repeat(64,)} /root/mvm-dev-tools-download`,);
            expect(rustText,).toContain('install --mode=0755 /root/mvm-dev-tools-download /opt/mvm-dev-tools/pants/pants',);
            expect(rustText,).toContain('link_tool /opt/mvm-dev-tools/pants/pants /usr/local/bin/pants',);
            expect(rustText,).toContain('/root/mvm-run-commit/repository/node_modules/.bin',);
            expect(rustText,).toContain('/usr/local/lib/podman/$(basename "$helper")',);
            expect(rustText,).toContain('/opt/mvm-dev-tools/podman/podman-linux-amd64/usr/local/bin/*',);
            expect(rustText,).toContain('MVM_DEV_TOOLS_RECIPE_END',);
            const jsText = (await runCommitPreparationScriptOf({
              needsAndroidSdk: false,
              needsWorkspace: true,
              pins,
              root,
            },)).join('\n',);
            expect(jsText,).toContain('for package in ');
            expect(jsText,).toContain('g++');
            expect(jsText,).toContain('pnpm install --frozen-lockfile',);
            expect(jsText,).toContain('prepared-workspace',);
            // Without the Android part, nothing else makes the folder the marker is written to.
            const lines = jsText.split('\n',);
            const writtenAt = lines.findIndex((line,) => line.endsWith('/prepared-workspace',),);
            const marker = lines[writtenAt]?.split(' ',).at(-1,) ?? '';
            const madeAt = lines.indexOf(`  mkdir --parents ${dirname(marker,)}`,);
            expect(madeAt,).toBeGreaterThan(-1,);
            expect(writtenAt,).toBeGreaterThan(madeAt,);
          },
        },),
        it({
          name: 'installs the locked Android SDK and Java with digest checks only when the command needs them',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const root = join(sandbox.home, 'lock-root',);
            await mkdir(root, { recursive: true, },);
            await writeFile(join(root, 'chromapm.lock.json',), toolchainLockTextOf(),);
            const { androidDigest, digest, pins, } = await readToolchainPins({ root, },);
            expect(pins.java.release,).toBe('temurin-21.0.13.1+2.0.LTS',);
            expect(pins.java.home,).toBe('java/temurin-21.0.13.1+2.0.LTS',);
            expect(pins.java.url,).toBe('https://example.invalid/java.tar.gz',);
            expect(pins.java.sha256,).toBe('d'.repeat(64,),);
            expect(pins.androidSdk.release,).toBe('24.0',);
            expect(pins.androidSdk.home,).toBe('android-sdk/24.0',);
            expect(pins.androidSdk.sdkRoot,).toBe('android-sdk/24.0',);
            expect(pins.androidSdk.url,).toBe('https://example.invalid/android-commandlinetools.zip',);
            expect(pins.androidSdk.sha256,).toBe('e'.repeat(64,),);
            expect(pins.androidSdk.packages,).toEqual([
              'platforms/android-37.2',
              'build-tools/37.0.0',
              'build-tools/36.0.0',
              'platform-tools',
            ],);
            expect(androidDigest,).toHaveLength(32,);
            const androidText = (await runCommitPreparationScriptOf({
              needsAndroidSdk: true,
              needsWorkspace: false,
              pins,
              root,
            },)).join('\n',);
            expect(androidText,).toContain('https://example.invalid/java.tar.gz',);
            expect(androidText,).toContain('https://example.invalid/android-commandlinetools.zip',);
            expect(androidText,).toContain(`printf '%s  %s\\n' ${'d'.repeat(64,)} /root/mvm-dev-tools-download`,);
            expect(androidText,).toContain(`printf '%s  %s\\n' ${'e'.repeat(64,)} /root/mvm-dev-tools-download`,);
            expect(androidText,).toContain("sdk install 'platforms/android-37.2' 'build-tools/37.0.0' 'build-tools/36.0.0' 'platform-tools'",);
            expect(androidText,).toContain("chmod 0755 '/opt/mvm-dev-tools/android-sdk/24.0/cmdline-tools/24.0/bin'/*",);
            expect(androidText,).toContain("export ANDROID_HOME='/opt/mvm-dev-tools/android-sdk/24.0'",);
            expect(androidText,).toContain("export ANDROID_SDK_ROOT='/opt/mvm-dev-tools/android-sdk/24.0'",);
            expect(androidText,).toContain("export JAVA_HOME='/opt/mvm-dev-tools/java/temurin-21.0.13.1+2.0.LTS'",);
            expect(androidText,).not.toContain('/root/.mvm/toolchain',);
            const withoutAndroid = (await runCommitPreparationScriptOf({
              needsAndroidSdk: false,
              needsWorkspace: false,
              pins,
              root,
            },)).join('\n',);
            expect(withoutAndroid,).not.toContain('https://example.invalid/android-commandlinetools.zip',);
            expect(withoutAndroid,).not.toContain('https://example.invalid/java.tar.gz',);
            expect(withoutAndroid,).not.toContain('sdk install');
            const ndkText = (await runCommitPreparationScriptOf({
              needsAndroidNdk: true,
              needsAndroidSdk: true,
              needsWorkspace: false,
              pins,
              root,
            },)).join('\n',);
            expect(ndkText,).toContain('actions/runner-images/releases?per_page=50',);
            expect(ndkText,).toContain('sdk install "ndk/$ndk_version"',);
          },
        },),
        it({
          name: 'maps result paths to host file names and refuses a path that names no file',
          fn: async () => {
            expect(resultTargetsOf(['log.txt', '/root/report.json',],),).toEqual([
              { guestPath: 'log.txt', hostPath: 'log.txt', },
              { guestPath: '/root/report.json', hostPath: 'report.json', },
            ],);
            let caught: unknown;
            try {
              resultTargetsOf(['/root/out/',],);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('names no file',);
          },
        },),
      ],
    },),
    describe({
      name: 'run-commit through the built command',
      concurrency: 8,
      children: [
        it({
          name: 'refuses a worktree with uncommitted changes before making a machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             Fixture whose pushed commit is then modified in the worktree.
             */
            const fixture = await gitFixture({ sandbox, },);
            await writeFile(
              join(
                fixture.work,
                'file.txt',
              ),
              'dirty\n',
            );
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('changes that are not committed',);
            expect(await beamCalls({ state, }),).toEqual([],);
          },
        },),
        it({
          name: 'says on standard error what the machine carries and names an added need',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 0,
                  stderr: '',
                  stdout: 'ok\n',
                },
              },
            },);
            const fixture = await gitFixture({ sandbox, },);
            await writeFile(join(fixture.work, 'chromapm.lock.json',), toolchainLockTextOf(),);
            gitIn({ args: ['add', 'chromapm.lock.json',], sandbox, work: fixture.work, },);
            gitIn({ args: ['commit', '--quiet', '--message', 'lock', '--', 'chromapm.lock.json',], sandbox, work: fixture.work, },);
            gitIn({ args: ['push', '--quiet', 'origin', 'main',], sandbox, work: fixture.work, },);
            const result = await runCli({
              args: [
                'run-commit',
                '--name',
                'needs-cli-test',
                '--needs',
                'android',
                '--',
                'printf %s Y2FyZ28gdGVzdA== | base64 --decode | bash',
              ],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toBe('ok',);
            expect(result.stderr,).toContain('the Android SDK and Java',);
            expect(result.stderr,).toContain('--needs android',);
            expect(result.stderr,).not.toContain('no tool name in the command was recognized',);
          },
        },),
        it({
          name: 'refuses an unknown named need before asking any provider',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareBeamWorld({ machines: {}, sandbox, },);
            const fixture = await gitFixture({ sandbox, },);
            await writeFile(join(fixture.work, 'chromapm.lock.json',), toolchainLockTextOf(),);
            gitIn({ args: ['add', 'chromapm.lock.json',], sandbox, work: fixture.work, },);
            gitIn({ args: ['commit', '--quiet', '--message', 'lock', '--', 'chromapm.lock.json',], sandbox, work: fixture.work, },);
            gitIn({ args: ['push', '--quiet', 'origin', 'main',], sandbox, work: fixture.work, },);
            const result = await runCli({
              args: ['run-commit', '--needs', 'not-a-need', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('not-a-need',);
            expect(result.stderr,).toContain('rust',);
            expect(result.stderr,).toContain('npm',);
            expect(result.stderr,).toContain('android',);
            expect(result.stderr,).toContain('pinned-tools',);
            expect(await beamCalls({ state, }),).toEqual([],);
          },
        },),
        it({
          name: 'does not refuse a worktree whose stale untracked cache names an empty folder',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareBeamWorld({ machines: {}, sandbox, },);
            const fixture = await gitFixture({ sandbox, },);
            gitIn({ args: ['config', 'core.untrackedCache', 'true',], sandbox, work: fixture.work, },);
            await writeFile(join(fixture.work, '.git', 'info', 'exclude',), 'target/\n',);
            await mkdir(join(fixture.work, 'pkg', 'b', 'target',), { recursive: true, },);
            await writeFile(join(fixture.work, 'pkg', 'b', 'target', 'out',), 'x\n',);
            await writeFile(join(fixture.work, 'pkg', 'b', 'settings.ini',), 's\n',);
            await wait(1_100,);
            gitIn({ args: ['status', '--short',], sandbox, work: fixture.work, },);
            await wait(1_100,);
            await unlink(join(fixture.work, 'pkg', 'b', 'settings.ini',),);
            await wait(1_100,);
            const stale = gitIn({ args: ['status', '--short',], sandbox, work: fixture.work, },);
            expect(stale,).toContain('?? pkg/',);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.stderr,).not.toContain('changes that are not committed',);
            await writeFile(join(fixture.work, 'pkg', 'b', 'new-work.txt',), 'n\n',);
            const real = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(real.exitCode,).toBe(1,);
            expect(real.stderr,).toContain('changes that are not committed',);
          },
        },),
        it({
          name: 'refuses an unpushed commit and names the push command',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             Fixture whose HEAD is ahead of its remote.
             */
            const fixture = await gitFixture({
              pushed: false,
              sandbox,
            },);
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain(`the commit ${fixture.commit} is not pushed to 'origin'`,);
            expect(result.stderr,).toContain('git push origin main',);
            expect(await beamCalls({ state, }),).toEqual([],);
          },
        },),
        it({
          name: 'takes an older commit another checkout pushed past without moving any ref',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             Fixture whose checkout stays on the older commit of `main`.
             */
            const fixture = await gitFixture({ sandbox, },);
            gitIn({
              args: ['config', 'uploadpack.allowReachableSHA1InWant', 'true',],
              sandbox,
              work: fixture.bare,
            },);
            /**
             Second checkout that pushes one more commit to the bare remote.
             */
            const other = join(
              sandbox.home,
              'other-checkout',
            );
            execFileSync(
              standingGitProgram,
              [
                'clone',
                '--quiet',
                '--branch',
                'main',
                fixture.bare,
                other,
              ],
              {
                encoding: 'utf8',
                env: gitEnvOf(sandbox,),
              },
            );
            gitIn({
              args: ['config', 'user.email', 'test@example.invalid',],
              sandbox,
              work: other,
            },);
            gitIn({
              args: ['config', 'user.name', 'Test',],
              sandbox,
              work: other,
            },);
            await writeFile(
              join(
                other,
                'file.txt',
              ),
              'two\n',
            );
            gitIn({
              args: ['add', 'file.txt',],
              sandbox,
              work: other,
            },);
            gitIn({
              args: ['commit', '--quiet', '--message', 'second', '--', 'file.txt',],
              sandbox,
              work: other,
            },);
            gitIn({
              args: ['push', '--quiet', 'origin', 'main',],
              sandbox,
              work: other,
            },);
            /**
             Every branch, remote-tracking and tag name before the run.
             */
            const refsBefore = gitIn({
              args: ['for-each-ref', '--format=%(refname) %(objectname)', 'refs/heads', 'refs/remotes', 'refs/tags',],
              sandbox,
              work: fixture.work,
            },);
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(gitIn({
              args: ['for-each-ref', '--format=%(refname) %(objectname)', 'refs/heads', 'refs/remotes', 'refs/tags',],
              sandbox,
              work: fixture.work,
            },),).toBe(refsBefore,);
            expect(await beamCalls({ state, }),).not.toEqual([],);
          },
        },),
        it({
          name: 'takes a commit whose branch was deleted from the remote while the remote still serves it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             Fixture whose `main` is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            gitIn({
              args: ['switch', '--create', 'topic', '--no-track',],
              sandbox,
              work: fixture.work,
            },);
            await writeFile(
              join(
                fixture.work,
                'file.txt',
              ),
              'topic\n',
            );
            gitIn({
              args: ['add', 'file.txt',],
              sandbox,
              work: fixture.work,
            },);
            gitIn({
              args: ['commit', '--quiet', '--message', 'topic', '--', 'file.txt',],
              sandbox,
              work: fixture.work,
            },);
            gitIn({
              args: ['push', '--quiet', 'origin', 'topic',],
              sandbox,
              work: fixture.work,
            },);
            gitIn({
              args: ['update-ref', '-d', 'refs/heads/topic',],
              sandbox,
              work: fixture.bare,
            },);
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(await beamCalls({ state, }),).not.toEqual([],);
          },
        },),
        it({
          name: 'streams the command output, returns its exit code, keeps the worktree template and destroys each machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 7,
                  stderr: 'hello err\n',
                  stdout: 'hello out\n',
                },
              },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             First run's answer.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'echo', 'hi',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(7,);
            expect(result.stdout,).toBe('hello out',);
            expect(result.stderr,).toContain('hello err',);
            /**
             World after the first run: no machine stays and one template remains.
             */
            const firstWorld = await readBeamWorld({ state, },);
            expect(Object.keys(firstWorld.machines,),).toEqual([],);
            const templateNames = Object.keys(firstWorld.templates ?? {},);
            expect(templateNames,).toHaveLength(1,);
            expect(isWorktreeTemplateName(templateNames[0] ?? ''),).toBe(true,);
            /**
             Every recorded stand-in call after the first run.
             */
            const firstCalls = await beamCalls({ state, },);
            expect(firstCalls.some(function isTemplateCreate(call,) {
              return call.includes('vm',)
                && call.includes('template',)
                && (call[call.indexOf('template',) + 1] === 'create');
            },),).toBe(true,);
            const newCalls = firstCalls.filter(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },);
            expect(newCalls,).toHaveLength(1,);
            const machineName = newCalls[0]?.at(-1,) ?? '';
            expect(isEphemeralMachineName(machineName,),).toBe(true,);
            expect(machineName,).not.toContain('fixture',);
            expect(machineName,).not.toContain(sandbox.home,);
            expect(newCalls[0]?.join(' ',),).not.toContain('--template',);
            expect(firstCalls.some(function isRm(call,) {
              return subcommandOf(call,)[0] === 'rm';
            },),).toBe(true,);
            /**
             The exec call's guest words.
             */
            const execCall = firstCalls.find(function isExec(call,) {
              return subcommandOf(call,)[0] === 'exec';
            },);
            expect(execCall,).toBeDefined();
            expect(execCall?.join(' ',),).toContain(fixture.commit,);
            expect(execCall?.join(' ',),).toContain('https://example.invalid/owner/repo.git',);
            expect(execCall?.join(' ',),).toContain('mount --bind',);
            // The script stands quoted once more in the call, so its own quotes are not looked for.
            expect(execCall?.join(' ',),).toContain('/root/mvm-run-commit/tmp',);
            /**
             Second run in the same worktree boots from the template and destroys its machine.
             */
            const second = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(second.exitCode,).toBe(7,);
            const secondCalls = await beamCalls({ state, },);
            const allNewCalls = secondCalls.filter(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },);
            expect(allNewCalls,).toHaveLength(2,);
            expect(allNewCalls[1]?.join(' ',),).toContain(`--template ${templateNames[0] ?? ''}`,);
            expect(secondCalls.filter(function isRm(call,) {
              return subcommandOf(call,)[0] === 'rm';
            },),).toHaveLength(2,);
            const secondWorld = await readBeamWorld({ state, },);
            expect(Object.keys(secondWorld.machines,),).toEqual([],);
            expect(Object.keys(secondWorld.templates ?? {},),).toEqual(templateNames,);
          },
        },),
        it({
          name: 'keeps no template when a run with --keep-no-disk ends, and leaves an existing template untouched',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 0,
                  stderr: '',
                  stdout: 'ok\n',
                },
              },
            },);
            const fresh = await runCli({
              args: ['run-commit', '--keep-no-disk', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(fresh.exitCode === 0 ? '' : fresh.stderr,).toBe('',);
            expect(fresh.exitCode,).toBe(0,);
            expect(Object.keys((await readBeamWorld({ state, },)).templates ?? {},),).toEqual([],);
            expect((await beamCalls({ state, },)).some(function isTemplateCreate(call,) {
              return call.includes('template',) && (call[call.indexOf('template',) + 1] === 'create');
            },),).toBe(false,);
            const first = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(first.exitCode,).toBe(0,);
            const templateNames = Object.keys((await readBeamWorld({ state, },)).templates ?? {},);
            expect(templateNames,).toHaveLength(1,);
            const before = await beamCalls({ state, },);
            const second = await runCli({
              args: ['run-commit', '--keep-no-disk', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(second.exitCode === 0 ? '' : second.stderr,).toBe('',);
            expect(second.exitCode,).toBe(0,);
            const after = await beamCalls({ state, },);
            expect(Object.keys((await readBeamWorld({ state, },)).templates ?? {},),).toEqual(templateNames,);
            expect(after.filter(function isTemplateCreate(call,) {
              return call.includes('template',) && (call[call.indexOf('template',) + 1] === 'create');
            },),).toHaveLength(1,);
            const keptNew = (await readBeamWorld({ state, },)).machines;
            expect(Object.keys(keptNew,),).toEqual([],);
            const secondNew = after.slice(before.length,).filter(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },);
            expect(secondNew,).toHaveLength(1,);
            expect(secondNew[0]?.join(' ',),).not.toContain('--template',);
          },
        },),
        it({
          name: 'gives another worktree another template name and honours a two-letter prefix on machines and templates',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             Two separate fixture worktrees with their own remotes.
             */
            const first = await gitFixture({ label: 'first', sandbox, },);
            const second = await gitFixture({ label: 'second', sandbox, },);
            /**
             First worktree run.
             */
            const firstRun = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: first.work,
            },);
            expect(firstRun.exitCode,).toBe(0,);
            /**
             Second worktree run.
             */
            const secondRun = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: second.work,
            },);
            expect(secondRun.exitCode,).toBe(0,);
            /**
             Prefixed run of the first worktree.
             */
            const prefixedRun = await runCli({
              args: ['run-commit', '--prefix', 'qk', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: first.work,
            },);
            expect(prefixedRun.exitCode,).toBe(0,);
            /**
             World after the three runs: no machine stays and three templates exist.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
            const templates = Object.keys(world.templates ?? {},);
            expect(templates,).toHaveLength(3,);
            expect(templates.filter(function isDefaultTemplate(template: string,): boolean {
              return isWorktreeTemplateName(template,) && (!template.startsWith('qk-',));
            },),).toHaveLength(2,);
            expect(templates.filter(function isPrefixed(template: string,): boolean {
              return isWorktreeTemplateName(template, 'qk-',);
            },),).toHaveLength(1,);
            /**
             The machine names of the three runs.
             */
            const calls = await beamCalls({ state, },);
            const machineNames = calls
              .filter(function isNew(call,) {
                return subcommandOf(call,)[0] === 'new';
              },)
              .map(function nameOf(call,) {
                return call.at(-1,) ?? '';
              },);
            expect(machineNames,).toHaveLength(3,);
            expect(machineNames.filter(function isDefaultMachine(name: string,): boolean {
              return isEphemeralMachineName(name,) && (!name.startsWith('mvm-qk-',));
            },),).toHaveLength(2,);
            expect(machineNames.filter(function isPrefixed(name: string,): boolean {
              return isEphemeralMachineName(name, 'mvm-qk-e',);
            },),).toHaveLength(1,);
            // An invalid prefix refuses before a machine is made. The cleanup the runs started asks Beam in the background
            // too, so only the calls that make a machine are counted.
            const invalid = await runCli({
              args: ['run-commit', '--prefix', '!!', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: first.work,
            },);
            expect(invalid.exitCode,).toBe(1,);
            expect(invalid.stderr,).toContain('needs words of lowercase letters and digits',);
            expect((await beamCalls({ state, },)).filter(function isNewMachine(call,) {
              return subcommandOf(call,)[0] === 'new';
            },),).toHaveLength(machineNames.length,);
          },
        },),
        it({
          name: 'refuses a second caller on one busy template and lets the next call after it finishes run',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Name of the one template the callers share.
             */
            const name = 'qk-lock';
            /**
             State directory with a slow exec.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { execHeld: true, },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             First caller, holding the lock while the stand-in delays its exec.
             */
            const first = await startRunCommitChild({
              args: ['run-commit', '--name', name, '--', 'true',],
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForAnExecCall({ child: first.child, state, },);
            /**
             Second caller sees the machine busy.
             */
            const second = await runCli({
              args: ['run-commit', '--name', name, '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(second.exitCode,).toBe(1,);
            expect(second.stderr,).toContain('already running another command',);
            expect(second.stderr,).toContain('wait for that command to finish',);
            expect(second.stderr,).toContain('another `--name`',);
            await releaseStandIns(state,);
            /**
             First caller finishes and the next call runs.
             */
            const firstEnding = await first.ended;
            expect(firstEnding.code,).toBe(0,);
            const third = await runCli({
              args: ['run-commit', '--name', name, '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(third.exitCode,).toBe(0,);
          },
        },),
        it({
          name: 'a caller killed while holding the lock does not block the next call',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Name of the one template the callers share.
             */
            const name = 'qk-killed';
            /**
             State directory with a delayed exec.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { execHeld: true, },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             First caller, killed while it holds the lock.
             */
            const first = await startRunCommitChild({
              args: ['run-commit', '--name', name, '--', 'true',],
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForAnExecCall({ child: first.child, state, },);
            first.child.kill('SIGKILL',);
            // The killed caller's stand-in outlives it and holds the caller's output open, so it is let go before the
            // caller's end is waited for: that end comes only once the output closes.
            await releaseStandIns(state,);
            await first.ended;
            /**
             Next caller clears the dead owner's lock and runs.
             */
            const next = await runCli({
              args: ['run-commit', '--name', name, '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(next.exitCode,).toBe(0,);
          },
        },),
        it({
          name: 'reuses a named template and destroys each run machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Name the runs reuse for their template.
             */
            const name = 'qk-dev';
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             Run the same command twice on the named template.
             */
            for (const expected of [0, 0,]) {
              // oxlint-disable-next-line no-await-in-loop -- two sequential runs of one template
              const result = await runCli({
                args: ['run-commit', '--name', name, '--', 'true',],
                backendWords: ['--backend', 'beam',],
                env: cliEnv({
                  sandbox,
                  state,
                },),
                sandbox: {
                  ...sandbox,
                },
                cwd: fixture.work,
              },);
              expect(result.exitCode,).toBe(expected,);
            }
            /**
             Every recorded stand-in call: two machines made and destroyed, one template.
             */
            const calls = await beamCalls({ state, },);
            expect(calls.filter(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },),).toHaveLength(2,);
            expect(calls.filter(function isRm(call,) {
              return subcommandOf(call,)[0] === 'rm';
            },),).toHaveLength(2,);
            /**
             World after the runs: no machine stays and the named template remains.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
            expect(Object.keys(world.templates ?? {},),).toEqual([name,],);
          },
        },),
        it({
          name: 'brings back named files through vm exec and keeps the command status',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            /**
             The guest path the named result file has in the checkout.
             */
            const guestResultPath = `${RUN_COMMIT_REPOSITORY_DIR}/report.txt`;
            const stateWithFile = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 0,
                  stderr: '',
                  stdout: 'ok\n',
                },
                fileContents: {
                  [guestResultPath]: 'the report\n',
                },
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--pull', 'report.txt', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state: stateWithFile, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(await readFile(join(fixture.work, 'report.txt',), 'utf8',),).toBe('the report\n',);
            const calls = await beamCalls({ state: stateWithFile, },);
            expect(calls.some(function isStat(call,) {
              return subcommandOf(call,).includes('stat',);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'asks what the run used while its machine still stands, and prints and keeps the answer',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            /**
             Folder this case's run records go to.
             */
            const recordsFolder = join(
              sandbox.state,
              'run-records',
            );
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 0,
                  stderr: '',
                  stdout: 'ok\n',
                },
                // Made up for this case: thirty seconds of a command on two of four processors.
                fileContents: {
                  [RUN_COMMIT_METRICS_PATH]: [
                    `version=${String(GUEST_METRICS_VERSION,)}`,
                    'start_uptime=100.00',
                    'mark_uptime=105.00',
                    'end_uptime=135.00',
                    'cpu_usage_usec_start=1000000',
                    'cpu_usage_usec_end=61000000',
                    'proc_busy_start=1000',
                    'proc_busy_end=7000',
                    'proc_total_start=2000',
                    'proc_total_end=14000',
                    'proc_cpus=4',
                    'highest_processors_centi=350',
                    'peak_memory_bytes=536870912',
                  ].join('\n',),
                },
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: {
                ...cliEnv({ sandbox, state, },),
                [RUN_RECORDS_DIR_ENV]: recordsFolder,
              },
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('mvm: ran on beam: ',);
            expect((await readdir(recordsFolder,)).length,).toBeGreaterThan(0,);
            const calls = await beamCalls({ state, },);
            /**
             Last call that asked for the metrics, and first one that removed a machine.
             */
            const asked = calls.findLastIndex(function namesTheMetrics(call,) {
              return call.includes(RUN_COMMIT_METRICS_PATH,);
            },);
            const removed = calls.findIndex(function removesAMachine(call,) {
              return subcommandOf(call,)[0] === 'rm';
            },);
            expect(asked,).toBeGreaterThan(-1,);
            expect(removed,).toBeGreaterThan(asked,);
          },
        },),
        it({
          name: 'asks the recorded cheap size without caller numbers, keeps the default with no record, and leaves a named size untouched',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareBeamWorld({ machines: {}, sandbox, },);
            /**
             Folder holding one made-up record at two processors and four gibibytes.
             */
            const withRecords = await writeFixtureRunRecord({
              directory: join(sandbox.state, 'run-records-choice',),
              memoryGiB: 4,
              vcpus: 2,
            },);
            /**
             Empty records folder for the run with no history.
             */
            const withoutRecords = join(sandbox.state, 'run-records-empty',);
            await mkdir(withoutRecords, { recursive: true, },);
            /**
             Runs the command on Beam with one records folder.
             */
            async function runWithRecords(recordsDir: string, extra: readonly string[],) {
              return await runCli({
                args: ['run-commit', ...extra, '--', 'true',],
                backendWords: ['--backend', 'beam',],
                env: {
                  ...cliEnv({ sandbox, state, },),
                  [RUN_RECORDS_DIR_ENV]: recordsDir,
                },
                sandbox: { ...sandbox, },
                cwd: fixture.work,
              },);
            }
            /**
             Last `beam vm new` argument vector recorded so far.
             */
            async function lastNewArgs(): Promise<readonly string[]> {
              const calls = await beamCalls({ state, },);
              return calls.filter(function isNew(call,) {
                return subcommandOf(call,)[0] === 'new';
              },).at(-1,) ?? [];
            }
            const noHistory = await runWithRecords(withoutRecords, [],);
            expect(noHistory.exitCode,).toBe(0,);
            expect(noHistory.stderr,).toContain('no successful measured run of this job',);
            const defaultArgs = await lastNewArgs();
            expect(flagValueOf({ args: defaultArgs, flag: '--cpu', }),).toBe('4',);
            expect(flagValueOf({ args: defaultArgs, flag: '--memory', }),).toBe('8192',);
            const withHistory = await runWithRecords(withRecords, [],);
            expect(withHistory.exitCode,).toBe(0,);
            expect(withHistory.stderr,).toContain('mvm: taking 2 vCPUs and 4 GiB because',);
            const recordedArgs = await lastNewArgs();
            expect(flagValueOf({ args: recordedArgs, flag: '--cpu', }),).toBe('2',);
            expect(flagValueOf({ args: recordedArgs, flag: '--memory', }),).toBe('4096',);
            const named = await runWithRecords(withRecords, ['--vcpus', '8', '--memory', '16',],);
            expect(named.exitCode,).toBe(0,);
            const namedArgs = await lastNewArgs();
            expect(flagValueOf({ args: namedArgs, flag: '--cpu', }),).toBe('8',);
            expect(flagValueOf({ args: namedArgs, flag: '--memory', }),).toBe('16384',);
          },
        },),
        it({
          name: 'asks nothing about its use under --no-run-report',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 0,
                  stderr: '',
                  stdout: 'ok\n',
                },
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--no-run-report', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).not.toContain('mvm: ran on beam: ',);
            expect((await beamCalls({ state, },)).some(function namesTheMetrics(call,) {
              return call.includes(RUN_COMMIT_METRICS_PATH,);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'keeps the command status and reports a destroy that could not confirm the machine gone',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 0,
                  stderr: '',
                  stdout: '',
                },
                rmFails: true,
              },
            },);
            const fixture = await gitFixture({ sandbox, },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(3,);
            expect(result.stderr,).toContain('did not confirm it gone',);
          },
        },),
        it({
          name: 'removes the error-state machine a refused run-commit create left',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory whose create records an error-state machine before
             answering the real account processor quota refusal.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                newEndsInError: { message: REAL_ACCOUNT_QUOTA_MESSAGE, },
              },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             What the refused run-commit printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_NO_MACHINE_EXIT_STATUS,);
            expect(result.stderr,).toContain('the account\'s processors are all in use',);
            /**
             Calls the stand-in recorded.
             */
            const calls = await beamCalls({ state, },);
            /**
             Machine name the create asked for.
             */
            const machineName = calls
              .filter(function isNew(call,) {
                return subcommandOf(call,)[0] === 'new';
              },)
              .map(function nameOf(call,) {
                return call.at(-1,) ?? '';
              },)[0] ?? '';
            expect(isEphemeralMachineName(machineName,),).toBe(true,);
            /**
             World after the refused create.
             */
            const world = await readBeamWorld({ state, },);
            expect(world.machines[machineName],).toBeUndefined();
            expect(calls.some(function removed(call,) {
              return (subcommandOf(call,)[0] === 'rm')
                && (subcommandOf(call,)[1] === machineName);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'ends with the no-machine status when a Beam create is refused for capacity',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory whose create answers the capacity refusal Beam's
             own client words use (`beam-failure.ts` names `beta9/channel.py`).
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                newEndsInError: { message: 'Error: code="CAPACITY"', },
              },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             What the refused run-commit printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_NO_MACHINE_EXIT_STATUS,);
            expect(result.stderr,).toContain('CAPACITY',);
          },
        },),
        it({
          name: 'passes --quota-wait-seconds through to a Beam create that waits for room',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory whose first create answers the quota refusal and
             whose next has room.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 0,
                  stderr: '',
                  stdout: '',
                },
                quotaRefusalsBeforeRoom: 1,
              },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             What the waiting run-commit printed.
             */
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS, '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('waiting for room on Beam',);
            expect(result.stderr,).toContain('Beam accepted mvm-',);
            /**
             Creates tried: the refusal then the retry that got room.
             */
            const calls = await beamCalls({ state, },);
            expect(calls.filter(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },),).toHaveLength(2,);
            /**
             World after the run: the machine was destroyed and no error-state
             machine remains.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
          },
        },),
        it({
          name: 'names the destroy command when a refused run-commit create cannot remove its error-state machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory whose create records an error-state machine and
             whose rm refuses.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                newEndsInError: { message: REAL_ACCOUNT_QUOTA_MESSAGE, },
                rmFails: true,
              },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             What the refused run-commit printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).not.toBe(0,);
            /**
             Calls the stand-in recorded.
             */
            const calls = await beamCalls({ state, },);
            const machineName = calls
              .filter(function isNew(call,) {
                return subcommandOf(call,)[0] === 'new';
              },)
              .map(function nameOf(call,) {
                return call.at(-1,) ?? '';
              },)[0] ?? '';
            expect(isEphemeralMachineName(machineName,),).toBe(true,);
            /**
             Unprefixed name the destroy command takes.
             */
            const unprefixed = machineName.slice('mvm-'.length,);
            expect(result.stderr,).toContain(`Removing ${machineName} also failed`,);
            expect(result.stderr,).toContain('mvm --backend beam list',);
            expect(result.stderr,).toContain(`mvm --backend beam destroy ${unprefixed}`,);
            /**
             World after the refused create whose removal failed.
             */
            const world = await readBeamWorld({ state, },);
            expect(world.machines[machineName]?.status,).toBe('error',);
          },
        },),
        it({
          name: 'removes the machine it made when SIGTERM ends a run-commit create midway',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory whose create records its machine and hangs.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { newHangs: true, },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            const { child, ended, } = await startRunCommitChild({
              args: ['run-commit', '--', 'true',],
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForNewStarted({ child, state, },);
            child.kill('SIGTERM',);
            /**
             How the child ended.
             */
            const ending = await ended;
            expect(ending.code,).not.toBe(0,);
            /**
             Calls the stand-in recorded.
             */
            const calls = await beamCalls({ state, },);
            const machineName = calls
              .filter(function isNew(call,) {
                return subcommandOf(call,)[0] === 'new';
              },)
              .map(function nameOf(call,) {
                return call.at(-1,) ?? '';
              },)[0] ?? '';
            expect(isEphemeralMachineName(machineName,),).toBe(true,);
            /**
             World after the interrupted create.
             */
            const world = await readBeamWorld({ state, },);
            expect(world.machines[machineName],).toBeUndefined();
            expect(calls.some(function removed(call,) {
              return (subcommandOf(call,)[0] === 'rm')
                && (subcommandOf(call,)[1] === machineName);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'removes the machine it made when SIGTERM ends a running run-commit',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory with a slow guest command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { execHeld: true, },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            const { child, ended, } = await startRunCommitChild({
              args: ['run-commit', '--', 'true',],
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForAnExecCall({ child, state, },);
            child.kill('SIGTERM',);
            /**
             How the child ended.
             */
            const ending = await ended;
            expect(ending.code,).not.toBe(0,);
            /**
             World after the interrupted run.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
            /**
             Calls the stand-in recorded.
             */
            const calls = await beamCalls({ state, },);
            expect(calls.some(function removed(call,) {
              return subcommandOf(call,)[0] === 'rm';
            },),).toBe(true,);
          },
        },),
        it({
          name: 'refuses run-commit on a backend without a port and names the backends that have one',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'podman',],
              env: {
                PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
              },
              sandbox: {
                ...sandbox,
              },
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('runs on the aws, beam, gcloud, hyper-v, libvirt, utm and auto backends',);
          },
        },),
      ],
    },),
    describe({
      name: 'gcloud run-commit through the built command',
      concurrency: 8,
      children: [
        it({
          name: 'wraps the guest command in the root-started disk-weight scope when io.weight is offered and omits it with one note when not',
          fn: async () => {
            expect(GCLOUD_GUEST_IO_WEIGHT_AVAILABLE,).toBe(true,);
            expect(RUN_COMMIT_DISK_WEIGHT,).toBe(10,);
            /**
             Stderr chunks the absent branch wrote.
             */
            const notes: string[] = [];
            const omitted = gcloudGuestCommandWords({
              ioWeightAvailable: false,
              stderr: {
                write(chunk: string,) {
                  notes.push(chunk,);
                  return true;
                },
              },
              words: ['sh', '-c', 'true',],
            },);
            expect(omitted,).toEqual(['sh', '-c', 'true',],);
            expect(notes.join('',),).toContain('offer no io.weight disk weight',);
            const weighted = gcloudGuestCommandWords({ words: ['sh', '-c', 'true',], },);
            expect(weighted.slice(0, 3,),).toEqual(['sudo', '--non-interactive', '--',],);
            expect(weighted,).toContain('systemd-run',);
            expect(weighted,).toContain('--scope',);
            expect(weighted,).toContain('--expand-environment=no',);
            expect(weighted,).toContain('--slice=workload.slice',);
            expect(weighted,).toContain('--property=IOWeight=10',);
            expect(weighted.at(-4,),).toBe('--',);
          },
        },),
        it({
          name: 'asks the recorded cheap machine type without caller numbers, keeps the default with no record, and leaves a named size untouched',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: [
                  { guestCpus: 2, memoryMb: 4_096, name: 'n4-highcpu-2', zone: 'northamerica-northeast1-a', },
                  { guestCpus: 2, memoryMb: 4_096, name: 'n4-highcpu-2', zone: 'northamerica-northeast1-b', },
                  { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
                  { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-b', },
                ],
                zones: gcloudStandardZones(),
              },
            },);
            /**
             Folder holding one made-up record at two processors and four gibibytes.
             */
            const withRecords = await writeFixtureRunRecord({
              directory: join(sandbox.state, 'run-records-choice',),
              memoryGiB: 4,
              vcpus: 2,
            },);
            /**
             Empty records folder for the run with no history.
             */
            const withoutRecords = join(sandbox.state, 'run-records-empty',);
            await mkdir(withoutRecords, { recursive: true, },);
            /**
             Runs the command on Google Cloud with one records folder.
             */
            async function runWithRecords(recordsDir: string, extra: readonly string[],) {
              return await runCli({
                args: ['run-commit', ...extra, '--', 'true',],
                backendWords: ['--backend', 'gcloud',],
                env: {
                  ...await gcloudCliEnv({ sandbox, state, },),
                  [RUN_RECORDS_DIR_ENV]: recordsDir,
                },
                sandbox: { ...sandbox, },
                cwd: fixture.work,
              },);
            }
            /**
             Machine type the last `gcloud compute instances create` call asked for.
             */
            async function lastMachineType(): Promise<string> {
              const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
              const args = creates.at(-1,) ?? [];
              return args.find(function isType(arg,) {
                return arg.startsWith('--machine-type=',);
              },) ?? '';
            }
            const noHistory = await runWithRecords(withoutRecords, [],);
            expect(noHistory.exitCode,).toBe(0,);
            expect(noHistory.stderr,).toContain('no successful measured run of this job',);
            expect(await lastMachineType(),).toBe('--machine-type=n4-highcpu-4',);
            const withHistory = await runWithRecords(withRecords, [],);
            expect(withHistory.exitCode,).toBe(0,);
            expect(withHistory.stderr,).toContain('mvm: taking 2 vCPUs and 4 GiB because',);
            expect(await lastMachineType(),).toBe('--machine-type=n4-highcpu-2',);
            const named = await runWithRecords(withRecords, ['--vcpus', '4', '--memory', '8',],);
            expect(named.exitCode,).toBe(0,);
            expect(await lastMachineType(),).toBe('--machine-type=n4-highcpu-4',);
          },
        },),
        it({
          name: 'makes a first run from a candidate Ubuntu boot disk and keeps the labelled template disk after destroying the instance',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                sshStderr: 'warning for stand-in-project\n',
                sshTransientFailures: 1,
                zones: gcloudStandardZones(),
              },
            },);
            const fixture = await gitFixture({ sandbox, },);
            /**
             Environment naming the stand-in, host key and disposable records.
             */
            const env = await gcloudCliEnv({ sandbox, state, },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env,
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('waiting for Google Cloud machine mvm-work-',);
            expect(result.stderr,).toContain('warning for st...',);
            expect(result.stderr,).not.toContain('stand-in-project',);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toHaveLength(1,);
            const [disk] = world.disks ?? [];
            const templateName = disk?.labels?.['mvm-template'] ?? '';
            expect(isWorktreeTemplateName(templateName),).toBe(true,);
            expect(disk?.name,).toBe(`mvm-${templateName}`,);
            expect(disk?.labels?.mvm,).toBe('true',);
            const diskCreates = await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'create', },);
            expect(diskCreates,).toHaveLength(1,);
            const diskCreateText = diskCreates[0]?.join(' ',) ?? '';
            expect(diskCreateText,).toContain('--image-family=ubuntu-2604-lts-amd64',);
            expect(diskCreateText,).toContain('--image-project=ubuntu-os-cloud',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(1,);
            const createText = creates[0]?.join(' ',) ?? '';
            expect(createText,).toContain(`--disk=name=${disk?.name ?? ''},boot=yes,auto-delete=no`,);
            expect(createText,).toContain('--no-service-account',);
            expect(createText,).toContain('--no-scopes',);
            const sshCalls = await gcloudCallsOf({ first: 'compute', second: 'ssh', state, },);
            expect(sshCalls.filter(function isReadiness(call,) {
              return call.includes('--command=true',);
            },).length,).toBeGreaterThanOrEqual(2,);
            const scriptCall = sshCalls.find(function isScript(call,) {
              return call.some(function isWeighted(arg,) {
                return arg.startsWith('--command=',) && arg.includes('systemd-run',);
              },);
            },);
            const command = scriptCall?.find(function isCommand(arg,) {
              return arg.startsWith('--command=',);
            },) ?? '';
            expect(command,).toContain('sudo',);
            expect(command,).toContain('systemd-run',);
            expect(command,).toContain('--expand-environment=no',);
            expect(command,).toContain('--property=IOWeight=10',);
            expect(command,).not.toContain('mount --bind',);
            expect(command,).not.toContain('/root/mvm-run-commit/tmp',);
            expect(await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'delete', },),)
              .toHaveLength(1,);
            const leftovers = await runCli({
              args: ['leftovers',],
              backendWords: ['--backend', 'gcloud',],
              env,
              sandbox: { ...sandbox, },
            },);
            expect(leftovers.exitCode,).toBe(0,);
            expect(leftovers.stdout,).toContain(`run-commit template disk ${disk?.name ?? ''}`,);
          },
        },),
        it({
          name: 'later run attaches the kept template disk without creating another and keeps it after destroy',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const templateName = await worktreeMachineNameOf({ root: fixture.work, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [
                  {
                    labels: { 'mvm-template': templateName, mvm: 'true', },
                    name: `mvm-${templateName}`,
                    zone: 'northamerica-northeast1-a',
                  },
                ],
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'create', },),)
              .toEqual([],);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(1,);
            expect(creates[0]?.join(' ',),).toContain(`--disk=name=mvm-${templateName},boot=yes,auto-delete=no`,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toHaveLength(1,);
            expect((world.disks ?? [])[0]?.labels?.['mvm-template'],).toBe(templateName,);
          },
        },),
        it({
          name: 'keeps no disk when a run with --keep-no-disk succeeds and asks Google to delete the boot disk with its machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--keep-no-disk', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode === 0 ? '' : result.stderr,).toBe('',);
            expect(result.exitCode,).toBe(0,);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'update', },),).toEqual([],);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(1,);
            expect(creates[0]?.join(' ',),).toContain(',boot=yes,auto-delete=yes',);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'starts a --keep-no-disk run from a fresh disk and leaves an existing kept template disk untouched',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const templateName = await worktreeMachineNameOf({ root: fixture.work, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [
                  {
                    labels: { 'mvm-template': templateName, mvm: 'true', },
                    name: `mvm-${templateName}`,
                    zone: 'northamerica-northeast1-a',
                  },
                ],
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--keep-no-disk', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode === 0 ? '' : result.stderr,).toBe('',);
            expect(result.exitCode,).toBe(0,);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'create', },),)
              .toHaveLength(1,);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(1,);
            expect(creates[0]?.join(' ',),).toContain(',boot=yes,auto-delete=yes',);
            expect(creates[0]?.join(' ',),).not.toContain(`--disk=name=mvm-${templateName},`);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toHaveLength(1,);
            expect(world.disks?.[0]?.name,).toBe(`mvm-${templateName}`,);
            expect(world.disks?.[0]?.labels?.['mvm-template'],).toBe(templateName,);
          },
        },),
        it({
          name: 'leaves no disk when SIGTERM ends a running --keep-no-disk run',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                sshHeld: true,
                zones: gcloudStandardZones(),
              },
            },);
            const { child, ended, } = await startGcloudRunCommitChild({
              args: ['run-commit', '--keep-no-disk', '--', 'true',],
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForGcloudSshCall({ child, state, },);
            child.kill('SIGTERM',);
            const ending = await ended;
            expect(ending.code,).not.toBe(0,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'leaves no disk when setup of a --keep-no-disk run fails',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                sshContainsReplies: [{
                  contains: RUN_COMMIT_SETUP_MARKER,
                  exit_code: 125,
                  stderr: 'apt failed\n',
                  stdout: '',
                },],
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--keep-no-disk', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(125,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'leaves no disk when a pull fails on a --keep-no-disk run',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            await using guest = await prepareStandInGuest({
              files: { 'small.bin': Buffer.from('data',), },
              folder: join(sandbox.state, 'guest',),
              repository: RUN_COMMIT_REPOSITORY_DIR,
            },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                guestFolder: guest.folder,
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--keep-no-disk', '--pull', 'never-written.bin', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('failed in both ways',);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'leaves no disk of any machine lost under --again-when-taken-away with --keep-no-disk',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                machineVanishesAfterReadinessProbe: true,
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--keep-no-disk', '--again-when-taken-away', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'asks for no machine type while the kept ones are young, and once when they are not',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const run = {
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            } as const;
            async function typeQuestions(): Promise<number> {
              return (await gcloudCallsOf({ first: 'compute', second: 'machine-types', state, },)).length;
            }
            await runCli({ ...run, args: ['sizes',], },);
            const afterSizes = await typeQuestions();
            expect((await runCli({ ...run, args: ['run-commit', '--', 'true',], },)).exitCode,).toBe(0,);
            expect(await typeQuestions(),).toBe(afterSizes,);
            await ageKeptTypes({ sandbox, },);
            expect((await runCli({ ...run, args: ['run-commit', '--', 'true',], },)).exitCode,).toBe(0,);
            expect(await typeQuestions(),).toBe(afterSizes + 1,);
          },
        },),
        it({
          name: 'throws the kept machine types away when Google Cloud does not know a type, and tries the next option',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                unknownTypes: ['n4-highcpu-4',],
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('Google Cloud does not know n4-highcpu-4',);
            expect(await keptTypesFiles({ sandbox, },),).toEqual([],);
          },
        },),
        it({
          name: 'orders a first run by price across the selected zones instead of the zone listing order',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'us-central1-a', },
                  { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
                ],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(1,);
            expect(creates[0]?.join(' ',),).toContain('--zone=northamerica-northeast1-a',);
          },
        },),
        it({
          name: 'on the route through Cloud NAT takes a slightly dearer option in a region whose NAT pair stands',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                  { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
                ],
                routers: [{
                  name: 'mvm-iap-router-northamerica-northeast1',
                  nats: [{
                    autoNetworkTier: 'PREMIUM',
                    enableEndpointIndependentMapping: false,
                    endpointTypes: ['ENDPOINT_TYPE_VM',],
                    name: 'mvm-iap-nat-northamerica-northeast1',
                    natIpAllocateOption: 'AUTO_ONLY',
                    sourceSubnetworkIpRangesToNat: 'ALL_SUBNETWORKS_ALL_IP_RANGES',
                    type: 'PUBLIC',
                  },],
                  network: 'default',
                  region: 'northamerica-northeast1',
                },],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: {
                ...await gcloudCliEnv({ sandbox, state, },),
                MVM_GCLOUD_NETWORK: 'iap-nat',
              },
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(1,);
            expect(creates[0]?.join(' ',),).toContain('--machine-type=e2-standard-4',);
            expect(creates[0]?.join(' ',),).toContain('--zone=northamerica-northeast1-a',);
            const world = await readGcloudWorld({ state, },);
            expect(world.routers,).toHaveLength(1,);
            expect(await gcloudCallsOf({ first: 'compute', second: 'routers', state, third: 'create', },),).toEqual([],);
          },
        },),
        it({
          name: 'tries the next priced option when one family and region quota is full in run-commit',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                  { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
                ],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain("Quota 'C3_CPUS' is full in region us-central1",);
            expect(result.stderr,).not.toContain('waiting for room on Google Cloud',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(2,);
            expect(creates.at(0,)?.join(' ',),).toContain('--machine-type=c3-highcpu-4',);
            expect(creates.at(0,)?.join(' ',),).toContain('--zone=us-central1-a',);
            expect(creates.at(1,)?.join(' ',),).toContain('--machine-type=e2-standard-4',);
            expect(creates.at(1,)?.join(' ',),).toContain('--zone=northamerica-northeast1-a',);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toHaveLength(1,);
            expect(world.disks?.at(0,)?.zone,).toBe('northamerica-northeast1-a',);
          },
        },),
        it({
          name: 'offers a kept disk to no machine type that cannot boot from it, and makes a disk in another zone instead',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const templateName = await worktreeMachineNameOf({ root: fixture.work, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [
                  {
                    labels: { 'mvm-template': templateName, mvm: 'true', },
                    name: `mvm-${templateName}`,
                    type: 'hyperdisk-balanced',
                    zone: 'us-central1-a',
                  },
                ],
                familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                  { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'us-central1-a', },
                  { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
                ],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            const creates = (await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },))
              .map(function oneLine(call,) {
                return call.join(' ',);
              },);
            expect(creates,).toHaveLength(2,);
            expect(creates.at(0,),).toContain('--machine-type=c3-highcpu-4',);
            expect(creates.at(0,),).toContain('--zone=us-central1-a',);
            expect(creates.at(1,),).toContain('--machine-type=e2-standard-4',);
            expect(creates.at(1,),).toContain('--zone=northamerica-northeast1-a',);
          },
        },),
        it({
          name: 'boots a kept disk in its own zone from the disk type gcloud prints as a resource URL',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const templateName = await worktreeMachineNameOf({ root: fixture.work, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [
                  {
                    labels: { 'mvm-template': templateName, mvm: 'true', },
                    name: `mvm-${templateName}`,
                    type: 'pd-balanced',
                    zone: 'northamerica-northeast1-a',
                  },
                ],
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                  { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
                ],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--vcpus', '4', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            const creates = (await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },))
              .map(function oneLine(call,) {
                return call.join(' ',);
              },);
            expect(creates,).toHaveLength(1,);
            expect(creates.at(0,),).toContain('--machine-type=e2-standard-4',);
            expect(creates.at(0,),).toContain('--zone=northamerica-northeast1-a',);
            expect(creates.at(0,),).toContain(`--disk=name=mvm-${templateName},boot=yes`,);
          },
        },),
        it({
          name: 'says in one line why a run leaves the kept disk behind when its zone has no capacity',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const templateName = await worktreeMachineNameOf({ root: fixture.work, },);
            const keptZone = 'northamerica-northeast1-a';
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [
                  {
                    labels: { 'mvm-template': templateName, mvm: 'true', },
                    name: `mvm-${templateName}`,
                    type: 'pd-balanced',
                    zone: keptZone,
                  },
                ],
                machineTypes: [
                  { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: keptZone, },
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                ],
                spotCapacityZones: [keptZone,],
                standardCapacityZones: [keptZone,],
                zones: [
                  { name: keptZone, region: 'northamerica-northeast1', status: 'UP', },
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--vcpus', '4', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain(`leaving the kept template disk mvm-${templateName} in ${keptZone} behind:`,);
            expect(result.stderr,).toContain('zone capacity refused',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates.at(-1,)?.join(' ',),).toContain('--zone=us-central1-a',);
          },
        },),
        it({
          name: 'asks one full family-and-region quota once in a run-commit pass and names the option in the other region it asks next',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
                machineTypes: [
                  { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-a', },
                  { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-b', },
                  { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-c', },
                  { guestCpus: 22, memoryMb: 90_112, name: 'c3-standard-22', zone: 'us-central1-a', },
                  { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'europe-west1-a', },
                ],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'us-central1-b', region: 'us-central1', status: 'UP', },
                  { name: 'us-central1-c', region: 'us-central1', status: 'UP', },
                  { name: 'europe-west1-a', region: 'europe-west1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('left out 3 other options',);
            expect(result.stderr,).toContain('trying the next priced option c3-highcpu-22 in europe-west1-a on SPOT',);
            expect(result.stderr,).not.toContain('trying the next priced option c3-highcpu-22 in us-central1',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(2,);
            expect(creates.at(0,)?.join(' ',),).toContain('--zone=us-central1-',);
            expect(creates.at(1,)?.join(' ',),).toContain('--zone=europe-west1-a',);
            expect(creates.at(1,)?.join(' ',),).toContain('--machine-type=c3-highcpu-22',);
          },
        },),
        it({
          name: 'says no priced option is left in the run-commit pass when every later option of the refused family and region is left out',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                ],
                zones: [{ name: 'us-central1-a', region: 'us-central1', status: 'UP', },],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--vcpus', '4', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_NO_MACHINE_EXIT_STATUS,);
            expect(result.stderr,).toContain('no priced option is left in this pass',);
            expect(result.stderr,).not.toContain('trying the next priced option',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(1,);
          },
        },),
        it({
          name: 'asks a smaller size of the refused family in the same region in run-commit',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
                machineTypes: [
                  { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-a', },
                  { guestCpus: 8, memoryMb: 262_144, name: 'c3-highcpu-8', zone: 'us-central1-a', },
                ],
                zones: [{ name: 'us-central1-a', region: 'us-central1', status: 'UP', },],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--vcpus', '8', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_NO_MACHINE_EXIT_STATUS,);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(2,);
            expect(creates.at(0,)?.join(' ',),).toContain('--machine-type=c3-highcpu-22',);
            expect(creates.at(1,)?.join(' ',),).toContain('--machine-type=c3-highcpu-8',);
          },
        },),
        it({
          name: 'takes the next zone in run-commit when one has no room for the boot disk, and asks that zone once',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const fullZone = 'us-central1-a';
            const roomyZone = 'us-central1-b';
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                diskCapacityZones: [fullZone,],
                machineTypes: [fullZone, roomyZone,].map(function inZone(zone,) {
                  return { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone, };
                },),
                zones: [fullZone, roomyZone,].map(function named(name,) {
                  return { name, region: 'us-central1', status: 'UP', };
                },),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain(`${fullZone} has no room for the boot disk; trying the next zone`,);
            const disks = (await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'create', },))
              .filter(function initial(call,) {
                return !call.join(' ',).includes('--source-snapshot=',);
              },);
            expect(disks.map(function zoneOf(words,) {
              return words.find(function isZone(word,) {
                return word.startsWith('--zone=',);
              },);
            },),).toEqual([`--zone=${fullZone}`, `--zone=${roomyZone}`,],);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(1,);
            expect(creates.at(0,)?.join(' ',),).toContain(`--zone=${roomyZone}`,);
          },
        },),
        it({
          name: 'takes the next region in run-commit when the disk quota of one is full, and asks that region once',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const fullRegion = 'us-central1';
            const roomyRegion = 'asia-south2';
            const zones = [`${fullRegion}-a`, `${fullRegion}-b`, `${roomyRegion}-a`,];
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                diskQuotaRegions: [fullRegion,],
                machineTypes: zones.map(function inZone(zone,) {
                  return { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone, };
                },),
                zones: zones.map(function named(name,) {
                  return { name, region: name.startsWith(fullRegion,) ? fullRegion : roomyRegion, status: 'UP', };
                },),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            const disks = (await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'create', },))
              .filter(function initial(call,) {
                return !call.join(' ',).includes('--source-snapshot=',);
              },);
            // The full region is the cheaper of the two in the fixture's price list, so it is asked first, and its second zone never.
            expect(disks.map(function zoneOf(words,) {
              return words.find(function isZone(word,) {
                return word.startsWith('--zone=',);
              },);
            },),).toEqual([`--zone=${fullRegion}-a`, `--zone=${roomyRegion}-a`,],);
            expect(result.stderr,).toContain(`${fullRegion} has no room for the boot disk; trying the next region`,);
          },
        },),
        it({
          name: 'ends an expired kept disk of another name in the background and goes on when its removal is refused',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            /**
             A time more than one day before this test.
             */
            const oldTime = new Date(Date.now() - RUN_COMMIT_KEPT_DISK_LIFETIME_MS - MS_PER_MINUTE,).toISOString();
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  creationTimestamp: oldTime,
                  labels: { 'mvm-template': 'another-worktree', mvm: 'true', },
                  lastDetachTimestamp: oldTime,
                  name: 'mvm-another-worktree',
                  zone: 'northamerica-northeast1-a',
                },],
                disksDeleteFails: 'permission denied',
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('ending the expired kept run-commit disk mvm-another-worktree in northamerica-northeast1-a (template another-worktree) in the background',);
            await waitForGcloudDiskDeleteCall({ name: 'mvm-another-worktree', state, },);
            await waitForKeptDiskFailureLine({ sandbox, },);
            /**
             Next command that lists disks, which tells the refusal once.
             */
            const next = await runCli({
              args: ['leftovers',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(next.exitCode,).toBe(0,);
            expect(next.stderr,).toContain('could not end the expired kept run-commit disk mvm-another-worktree in northamerica-northeast1-a: gcloud compute disks delete exited 1: ',);
            expect(next.stderr,).toContain('permission denied',);
          },
        },),
        it({
          name: 'ends only expired unused kept disks with mvm labels, leaving fresh, used and unlabelled disks',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            /**
             A time more than one day before this test.
             */
            const oldTime = new Date(Date.now() - RUN_COMMIT_KEPT_DISK_LIFETIME_MS - MS_PER_MINUTE,).toISOString();
            /**
             A time just before this test.
             */
            const freshTime = new Date(Date.now(),).toISOString();
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [
                  {
                    creationTimestamp: oldTime,
                    labels: { 'mvm-template': 'expired-template', mvm: 'true', },
                    lastDetachTimestamp: oldTime,
                    name: 'mvm-expired-template',
                    zone: 'northamerica-northeast1-a',
                  },
                  {
                    creationTimestamp: freshTime,
                    labels: { 'mvm-template': 'fresh-template', mvm: 'true', },
                    lastDetachTimestamp: freshTime,
                    name: 'mvm-fresh-template',
                    zone: 'northamerica-northeast1-a',
                  },
                  {
                    creationTimestamp: oldTime,
                    labels: { 'mvm-template': 'used-template', mvm: 'true', },
                    lastDetachTimestamp: oldTime,
                    name: 'mvm-used-template',
                    zone: 'northamerica-northeast1-a',
                  },
                  {
                    creationTimestamp: oldTime,
                    labels: { mvm: 'true', },
                    lastDetachTimestamp: oldTime,
                    name: 'mvm-candidate-only',
                    zone: 'northamerica-northeast1-a',
                  },
                  {
                    creationTimestamp: oldTime,
                    labels: { 'mvm-template': 'unlabelled-template', },
                    lastDetachTimestamp: oldTime,
                    name: 'mvm-unlabelled-template',
                    zone: 'northamerica-northeast1-a',
                  },
                ],
                holdBefore: 'disks delete',
                instances: [{
                  disks: ['mvm-used-template',],
                  labels: { mvm: 'true', },
                  name: 'mvm-holder',
                  status: 'RUNNING',
                  zone: 'northamerica-northeast1-a',
                },],
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            // The command returned while the background removal was still held.
            await releaseStandIns(state,);
            await waitForWorldDiskGone({ name: 'mvm-expired-template', state, },);
            const world = await readGcloudWorld({ state, },);
            const names = (world.disks ?? []).map(function nameOf(disk,) {
              return disk.name;
            },);
            expect(names,).not.toContain('mvm-expired-template',);
            expect(names,).toContain('mvm-fresh-template',);
            expect(names,).toContain('mvm-used-template',);
            expect(names,).toContain('mvm-candidate-only',);
            expect(names,).toContain('mvm-unlabelled-template',);
            const deletes = await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'delete', },);
            expect(deletes.flatMap(function deletedNames(call,) {
              return call.filter(function isExpiredName(word,) {
                return (word === 'mvm-expired-template') || (word === 'mvm-fresh-template')
                  || (word === 'mvm-used-template') || (word === 'mvm-candidate-only')
                  || (word === 'mvm-unlabelled-template');
              },);
            },),).toEqual(['mvm-expired-template',],);
          },
        },),
        it({
          name: 'removes an expired kept disk of the worktree template before creating a fresh one',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const templateName = await worktreeMachineNameOf({ root: fixture.work, },);
            /**
             A time more than one day before this test.
             */
            const oldTime = new Date(Date.now() - RUN_COMMIT_KEPT_DISK_LIFETIME_MS - MS_PER_MINUTE,).toISOString();
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  creationTimestamp: oldTime,
                  labels: { 'mvm-template': templateName, mvm: 'true', },
                  lastDetachTimestamp: oldTime,
                  name: `mvm-${templateName}`,
                  zone: 'northamerica-northeast1-a',
                },],
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain(`removing the expired kept run-commit template disk mvm-${templateName} in northamerica-northeast1-a`);
            const world = await readGcloudWorld({ state, },);
            expect(world.disks ?? [],).toHaveLength(1,);
            expect(world.disks?.[0]?.creationTimestamp,).not.toBe(oldTime,);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'delete', },),)
              .toEqual([['compute', 'disks', 'delete', `mvm-${templateName}`, '--zone=northamerica-northeast1-a', '--quiet', `--project=stand-in-project`, '--format=json',],],);
          },
        },),
        it({
          name: 'leftovers names each kept disk with its age and removes nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             A time more than one day before this test.
             */
            const oldTime = new Date(Date.now() - RUN_COMMIT_KEPT_DISK_LIFETIME_MS - MS_PER_MINUTE,).toISOString();
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  creationTimestamp: oldTime,
                  labels: { 'mvm-template': 'old-template', mvm: 'true', },
                  lastDetachTimestamp: oldTime,
                  name: 'mvm-old-template',
                  zone: 'northamerica-northeast1-a',
                },],
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['leftovers',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toContain('run-commit template disk mvm-old-template in northamerica-northeast1-a (mvm-template=old-template, 1 day old)',);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'delete', },),).toEqual([],);
            const world = await readGcloudWorld({ state, },);
            expect(world.disks ?? [],).toHaveLength(1,);
          },
        },),
        it({
          name: 'goes on without keeping a new template disk when the region disk limit is near',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            /**
             A disk limit leaving only ten gibibytes, less than one run-commit disk.
             */
            const NEAR_LIMIT_GB = 500;
            const NEAR_USAGE_GB = 490;
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                regionDiskQuotas: {
                  'northamerica-northeast1': {
                    [GCLOUD_HYPERDISK_QUOTA_METRIC]: { limit: NEAR_LIMIT_GB, usage: NEAR_USAGE_GB, },
                  },
                },
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('not keeping the new run-commit disk mvm-work-');
            expect(result.stderr,).toContain('so this run goes on without keeping one and its disk is removed with its machine',);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'removes the oldest unused kept disk in a region whose disk quota refused and keeps the new one there',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const region = 'us-central1';
            const zone = `${region}-a`;
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                diskQuotaRefusalsLeft: { [region]: 1, },
                disks: [
                  {
                    creationTimestamp: new Date(Date.now() - (2 * MS_PER_HOUR),).toISOString(),
                    labels: { 'mvm-template': 'old-store', mvm: 'true', },
                    lastDetachTimestamp: new Date(Date.now() - (2 * MS_PER_HOUR),).toISOString(),
                    name: 'mvm-old-store',
                    zone,
                  },
                  {
                    creationTimestamp: new Date(Date.now() - MS_PER_HOUR).toISOString(),
                    labels: { 'mvm-template': 'new-store', mvm: 'true', },
                    lastDetachTimestamp: new Date(Date.now() - MS_PER_HOUR,).toISOString(),
                    name: 'mvm-new-store',
                    zone,
                  },
                  {
                    labels: { 'mvm-template': 'unknown-age', mvm: 'true', },
                    name: 'mvm-unknown-age',
                    zone,
                  },
                ],
                machineTypes: [{ guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone, },],
                zones: [{ name: zone, region, status: 'UP', },],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain(`removing the oldest unused kept run-commit disk mvm-old-store in ${zone} (template old-store) to keep the new one within the disk quota of ${region}`,);
            const disks = await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'create', },);
            expect(disks,).toHaveLength(2,);
            const world = await readGcloudWorld({ state, },);
            const names = (world.disks ?? []).map(function nameOf(disk,) {
              return disk.name;
            },);
            expect(names,).not.toContain('mvm-old-store',);
            expect(names,).toContain('mvm-new-store',);
            expect(names,).toContain('mvm-unknown-age',);
            expect(names,).toHaveLength(3,);
          },
        },),
        it({
          name: 'asks run-commit options left out of the previous pass again after the wait',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', times: 1, },],
                machineTypes: [
                  { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-a', },
                  { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-b', },
                ],
                spotCapacityZones: ['us-central1-a',],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'us-central1-b', region: 'us-central1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--vcpus', '22', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS, '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('waiting for room on Google Cloud',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(3,);
            expect(creates.at(0,)?.join(' ',),).toContain('--zone=us-central1-a',);
            expect(creates.at(1,)?.join(' ',),).toContain('--zone=us-central1-a',);
            expect(creates.at(2,)?.join(' ',),).toContain('--zone=us-central1-b',);
          },
        },),
        it({
          name: 'waits after a family quota refusal and a capacity refusal and takes the machine the second pass offers in run-commit',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', times: 2, },],
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                  { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
                ],
                spotCapacityZones: ['northamerica-northeast1-a',],
                standardCapacityZones: ['northamerica-northeast1-a',],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS, '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('waiting for room on Google Cloud',);
            expect(result.stderr,).toContain("Quota 'C3_CPUS'",);
            expect(result.stderr,).toContain('other options had no place',);
            expect(result.stderr,).toContain('Google Cloud accepted mvm-',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates.length,).toBeGreaterThan(4,);
            expect(creates.at(-1,)?.join(' ',),).toContain('--machine-type=c3-highcpu-4',);
            expect(creates.at(-1,)?.join(' ',),).toContain('--zone=us-central1-a',);
            expect(creates.at(-1,)?.join(' ',),).toContain('--provisioning-model=SPOT',);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toHaveLength(1,);
            expect(world.disks?.at(0,)?.zone,).toBe('us-central1-a',);
          },
        },),
        it({
          name: 'ends at once at zero when run-commit options are refused by a family quota and by capacity',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', times: 2, },],
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                  { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
                ],
                spotCapacityZones: ['northamerica-northeast1-a',],
                standardCapacityZones: ['northamerica-northeast1-a',],
                zones: [
                  { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
                  { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
                ],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_NO_MACHINE_EXIT_STATUS,);
            expect(result.stderr,).toContain("Google Cloud's project quota refused the request",);
            expect(result.stderr,).toContain("Quota 'C3_CPUS' exceeded",);
            expect(result.stderr,).toContain('The wait was zero seconds',);
            expect(result.stderr,).not.toContain('waiting for room on Google Cloud',);
            expect(result.stderr,).toContain('left out 1 other option',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(3,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'stops without waiting when every run-commit option is refused for capacity alone',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
                ],
                spotCapacityZones: ['us-central1-a',],
                standardCapacityZones: ['us-central1-a',],
                zones: [{ name: 'us-central1-a', region: 'us-central1', status: 'UP', },],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS, '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_NO_MACHINE_EXIT_STATUS,);
            expect(result.stderr,).not.toContain('waiting for room on Google Cloud',);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates,).toHaveLength(2,);
          },
        },),
        it({
          name: 'keeps the command status, pulls a named result, and saves the template disk after a failed command',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            /**
             Pretend guest holding the report where only its `sudo` may read.
             */
            await using guest = await prepareStandInGuest({
              files: { 'report.txt': Buffer.from('the report\n',), },
              folder: join(sandbox.state, 'guest',),
              repository: RUN_COMMIT_REPOSITORY_DIR,
            },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                guestFolder: guest.folder,
                machineTypes: gcloudStandardMachineTypes(),
                sshExitCode: 0,
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--pull', 'report.txt', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode === 0 ? '' : result.stderr,).toBe('',);
            expect(result.exitCode,).toBe(0,);
            expect(await readFile(join(fixture.work, 'report.txt',), 'utf8',),).toBe('the report\n',);
            /**
             What comes back while the machine stands: the named result, and what the guest measured.
             */
            const broughtBack = [`${RUN_COMMIT_REPOSITORY_DIR}/report.txt`, RUN_COMMIT_METRICS_PATH,];
            const scpCalls = await gcloudCallsOf({ first: 'compute', second: 'scp', state, },);
            expect(scpCalls).toHaveLength(broughtBack.length,);
            for (const call of scpCalls) {
              expect(call.join(' ',),).toContain('ubuntu@mvm-',);
              expect(call.at(-2,)?.endsWith('/pulled',),).toBe(true,);
            }
            const staged = await gcloudCallsOf({ first: 'compute', second: 'ssh', state, },);
            for (const guestPath of broughtBack) {
              expect(staged.some(function copiesItByRoot(call,) {
                return call.join(' ',)
                  .includes(`'${guestPath}'`,);
              },),).toBe(true,);
            }
            const failedFixture = await gitFixture({ label: 'gcloud-failed', sandbox, },);
            const failedState = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                sshExitCode: 7,
                zones: gcloudStandardZones(),
              },
            },);
            const failed = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state: failedState, },),
              sandbox: { ...sandbox, },
              cwd: failedFixture.work,
            },);
            expect(failed.exitCode === 7 ? '' : failed.stderr,).toBe('',);
            expect(failed.exitCode,).toBe(7,);
            const failedWorld = await readGcloudWorld({ state: failedState, },);
            expect(failedWorld.instances ?? [],).toEqual([],);
            expect(failedWorld.disks ?? [],).toHaveLength(1,);
            const [failedDisk] = failedWorld.disks ?? [];
            expect(isWorktreeTemplateName(failedDisk?.labels?.['mvm-template'] ?? ''),).toBe(true,);
          },
        },),
        it({
          name: 'returns the command\'s own status 120 as it is',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                sshExitCode: RUN_COMMIT_NO_MACHINE_EXIT_STATUS,
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_NO_MACHINE_EXIT_STATUS,);
            expect(result.stderr,).not.toContain('could not create',);
          },
        },),
        it({
          name: 'removes the instance and the unclaimed first-run disk when SIGTERM ends a running run-commit',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                sshHeld: true,
                zones: gcloudStandardZones(),
              },
            },);
            const env = await gcloudCliEnv({ sandbox, state, },);
            const { child, ended, } = await startGcloudRunCommitChild({
              args: ['run-commit', '--', 'true',],
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForGcloudSshCall({ child, state, },);
            child.kill('SIGTERM',);
            const ending = await ended;
            expect(ending.code,).not.toBe(0,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
            expect(await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'delete', },),)
              .toHaveLength(1,);
            expect(env.MVM_GCLOUD_COMMAND,).toContain('fixture.gcloud-cli-stand-in',);
          },
        },),
        it({
          name: 'refuses a busy template lock before asking Google Cloud anything',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            await using _lock = await acquireRunCommitLock({
              lockDirectory: join(sandbox.home, '.local', 'share', 'mvm', 'run-commit-locks',),
              name: 'gq-lock',
            },);
            const result = await runCli({
              args: ['run-commit', '--name', 'gq-lock', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('already running another command',);
            expect(await gcloudCalls({ state, },),).toEqual([],);
          },
        },),
        it({
          name: 'refuses a full Google Cloud quota at once at zero, removes its candidate disk, and names the quota',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                createQuotaRefusals: 1,
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--quota-wait-seconds', '0', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_NO_MACHINE_EXIT_STATUS,);
            expect(result.stderr,).toContain('Google Cloud\'s project quota refused the request',);
            expect(result.stderr,).toContain('The wait was zero seconds',);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'delete', },),)
              .toHaveLength(1,);
          },
        },),
        it({
          name: 'falls back from a spot capacity refusal to the standard model in the same zone on the same candidate disk',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: [
                  { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
                ],
                spotCapacityZones: ['northamerica-northeast1-a',],
                zones: [{ name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },],
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            const creates = await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },);
            expect(creates.length,).toBeGreaterThanOrEqual(2,);
            expect(creates[0]?.join(' ',),).toContain('--provisioning-model=SPOT',);
            expect(creates[1]?.join(' ',),).toContain('--provisioning-model=STANDARD',);
            expect(creates[0]?.join(' ',),).toContain('--disk=name=mvm-work-',);
            expect(creates[1]?.join(' ',),).toContain('--disk=name=mvm-work-',);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'create', },),)
              .toHaveLength(1,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toHaveLength(1,);
          },
        },),
        it({
          name: 'cleans up its candidate disk when the create fails',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                createFails: 'boom',
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).not.toBe(0,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'delete', },),)
              .toHaveLength(1,);
          },
        },),
        it({
          name: 'refuses a non-transient SSH readiness failure at once and removes the unclaimed machine and disk',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                sshFails: 'Permission denied (publickey).',
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('refused the SSH readiness probe',);
            expect(result.stderr,).toContain('Permission denied',);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'reports a busy template disk as busy without deleting it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const templateName = await worktreeMachineNameOf({ root: fixture.work, },);
            const diskName = `mvm-${templateName}`;
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                attachedDiskNames: [diskName,],
                disks: [
                  {
                    labels: { 'mvm-template': templateName, mvm: 'true', },
                    name: diskName,
                    zone: 'northamerica-northeast1-a',
                  },
                ],
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('busy',);
            const world = await readGcloudWorld({ state, },);
            expect(world.disks ?? [],).toHaveLength(1,);
            expect((world.disks ?? [])[0]?.name,).toBe(diskName,);
            expect(await gcloudCallsOf({ first: 'compute', second: 'disks', state, third: 'delete', },),)
              .toEqual([],);
          },
        },),
        it({
          name: 'asks a late instances listing again until it answers and ends the run with the command\'s status',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                instanceListHangsTimes: 1,
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: {
                ...await gcloudCliEnv({ sandbox, state, },),
                MVM_GCLOUD_ANSWER_PAUSE_MS: String(LATE_LISTING_ANSWER_PAUSE_MS,),
                MVM_GCLOUD_ANSWER_WAIT_MS: String(LATE_LISTING_ANSWER_WAIT_MS,),
                MVM_GCLOUD_LIST_TIMEOUT_MS: String(LATE_LISTING_TIMEOUT_MS,),
              },
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode === 0 ? '' : result.stderr,).toBe('',);
            expect(result.exitCode,).toBe(0,);
            expect(await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'create', },),)
              .toHaveLength(1,);
            expect(await gcloudCallsOf({ first: 'compute', second: 'instances', state, third: 'delete', },),)
              .toHaveLength(1,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toHaveLength(1,);
          },
        },),
        it({
          name: 'says the machine is gone when a listing answers without it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                machineVanishesAfterReadinessProbe: true,
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
            expect(result.stderr,).toContain('is gone',);
            expect(result.stderr,).not.toContain('no Google Cloud machine is named',);
          },
        },),
        it({
          name: 'ends with a bounded honest message saying this computer got no answer from gcloud when a listing never answers',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                instanceListNeverAnswers: true,
                machineTypes: gcloudStandardMachineTypes(),
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: {
                ...await gcloudCliEnv({ sandbox, state, },),
                MVM_GCLOUD_ANSWER_PAUSE_MS: String(LATE_LISTING_ANSWER_PAUSE_MS,),
                MVM_GCLOUD_ANSWER_WAIT_MS: String(NEVER_ANSWERED_LISTING_WAIT_MS,),
                MVM_GCLOUD_LIST_TIMEOUT_MS: String(NEVER_ANSWERED_LISTING_TIMEOUT_MS,),
              },
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).not.toBe(0,);
            expect(result.stderr,).toContain('this computer got no answer from gcloud',);
            expect(result.stderr,).toContain(`within ${String(NEVER_ANSWERED_LISTING_WAIT_MS,)}ms`,);
            expect(result.stderr,).not.toContain('is gone',);
          },
        },),
        it({
          name: 'tries an SSH readiness probe ended by a signal again and runs the command',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                machineTypes: gcloudStandardMachineTypes(),
                signalledOnce: '--command=true',
                zones: gcloudStandardZones(),
              },
            },);
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'gcloud',],
              env: await gcloudCliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(result.exitCode === 0 ? '' : result.stderr,).toBe('',);
            expect(result.exitCode,).toBe(0,);
            const sweeps = await gcloudCallsOf({ first: 'compute', second: 'ssh', state, },);
            expect(sweeps.filter(function isReadiness(call,) {
              return call.includes('--command=true',);
            },).length,).toBeGreaterThanOrEqual(2,);
          },
        },),
      ],
    },),
    describe({
      name: 'virtual run-commit order records the provider that ran',
      concurrency: 1,
      children: [
        it({
          name: 'runs a container job on this workstation Podman first, records podman, and destroys it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            /**
             Provider records the virtual run writes.
             */
            const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
            /**
             Calls the fake ports recorded.
             */
            const calls: string[] = [];
            /**
             Provider each fake create observed in the record written before it.
             */
            const recordedProviders: string[] = [];
            const fakePort = (kind: 'beam' | 'gcloud' | 'podman',): RunCommitPort => (
              {
                kind,
                fullNameOf: (name) => `mvm-${name}`,
                validateName: (name) => { calls.push(`${kind}:validate:${name}`,); },
                listTemplates: () => Promise.resolve([],),
                createTemplate: async () => { calls.push(`${kind}:createTemplate`,); },
                removeTemplate: async () => { calls.push(`${kind}:removeTemplate`,); },
                createMachine: async (request: RunCommitCreateRequest,) => {
                  calls.push(`${kind}:createMachine`,);
                  const held = await records.read(request.name,);
                  recordedProviders.push(((typeof held) === 'symbol') ? 'none' : held.provider,);
                  return { provider: kind, providerName: `mvm-${request.name}`, sizeLine: `${kind} size`, };
                },
                streamCommand: async () => {
                  calls.push(`${kind}:stream`,);
                  return 0;
                },
                pullFile: () => Promise.resolve(Buffer.from('',),),
                destroyMachine: async () => { calls.push(`${kind}:destroy`,); },
                mayStillStandSentence: (name) => `may still stand: ${name}`,
                isRecoverableCreateFailure: () => false,
              }
            );
            const backend = createAsksEachPlaceInTurnBackend({
              containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
              logReadings: () => {},
              probeResources: () => Promise.resolve({ atOrAboveThreshold: false, readings: [], }),
              readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
              readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
              records,
              runCommitPorts: new Map([
                ['beam', fakePort('beam',),],
                ['gcloud', fakePort('gcloud',),],
                ['podman', fakePort('podman',),],
              ],),
              spotProviderVerdicts: () => Promise.resolve(new Map(),),
              toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
            },);
            const previous = process.cwd();
            using _cwd = {
              [Symbol.dispose](): void {
                process.chdir(previous,);
              },
            };
            process.chdir(fixture.work,);
            const outcome = await backend.runCommit?.({ prefix: 'qt', words: ['true',], },);
            expect(outcome?.exitCode,).toBe(0,);
            expect(outcome?.machineGone,).toBe(true,);
            expect(recordedProviders,).toEqual(['podman',],);
            expect(calls,).toContain('podman:createMachine',);
            expect(calls,).toContain('podman:stream',);
            expect(calls,).toContain('podman:destroy',);
            expect(calls.some(function isBeamOrCloud(call,) {
              return call.startsWith('beam:',) || call.startsWith('gcloud:',);
            },),).toBe(false,);
            expect(await records.list(),).toEqual([],);
          },
        },),
        it({
          name: 'runs a virtual-machine job on a cloud virtual-machine offer and never on Podman',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
            const calls: string[] = [];
            const recordedProviders: string[] = [];
            const fakePort = (kind: 'beam' | 'gcloud' | 'podman',): RunCommitPort => (
              {
                kind,
                fullNameOf: (name) => `mvm-${name}`,
                validateName: (name) => { calls.push(`${kind}:validate:${name}`,); },
                listTemplates: () => Promise.resolve([],),
                createTemplate: async () => { calls.push(`${kind}:createTemplate`,); },
                removeTemplate: async () => { calls.push(`${kind}:removeTemplate`,); },
                createMachine: async (request: RunCommitCreateRequest,) => {
                  calls.push(`${kind}:createMachine`,);
                  const held = await records.read(request.name,);
                  recordedProviders.push(((typeof held) === 'symbol') ? 'none' : held.provider,);
                  return { provider: kind, providerName: `mvm-${request.name}`, sizeLine: `${kind} size`, };
                },
                streamCommand: async () => {
                  calls.push(`${kind}:stream`,);
                  return 0;
                },
                pullFile: () => Promise.resolve(Buffer.from('',),),
                destroyMachine: async () => { calls.push(`${kind}:destroy`,); },
                mayStillStandSentence: (name) => `may still stand: ${name}`,
                isRecoverableCreateFailure: () => false,
              }
            );
            const backend = createAsksEachPlaceInTurnBackend({
              containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
              listGcloudOffers: () => Promise.resolve([],),
              logReadings: () => {},
              probeResources: () => Promise.resolve({ atOrAboveThreshold: false, readings: [], }),
              readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
              readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
              readGcloudPriceList: () => Promise.resolve({ readOn: '2026-12-19', status: 'current', }),
              records,
              runCommitPorts: new Map([
                ['beam', fakePort('beam',),],
                ['gcloud', fakePort('gcloud',),],
                ['podman', fakePort('podman',),],
              ],),
              spotProviderVerdicts: () => Promise.resolve(new Map(),),
              toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
            },);
            const previous = process.cwd();
            using _cwd = {
              [Symbol.dispose](): void {
                process.chdir(previous,);
              },
            };
            process.chdir(fixture.work,);
            const outcome = await backend.runCommit?.({ needs: ['own-kernel',], prefix: 'qt', words: ['true',], },);
            expect(outcome?.exitCode,).toBe(0,);
            expect(outcome?.machineGone,).toBe(true,);
            expect(recordedProviders,).toEqual(['beam',],);
            expect(calls.some(function isPodman(call,) {
              return call.startsWith('podman:',);
            },),).toBe(false,);
            expect(await records.list(),).toEqual([],);
          },
        },),
        it({
          name: 'runs a virtual-machine job on this workstation libvirt first when the probe admits it, never removing the template it replaces atomically',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
            const calls: string[] = [];
            const recordedProviders: string[] = [];
            const backend = createAsksEachPlaceInTurnBackend({
              containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
              listGcloudOffers: () => Promise.resolve([],),
              logReadings: () => {},
              probeResources: () => Promise.resolve({ atOrAboveThreshold: false, readings: [], }),
              readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
              readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
              readGcloudPriceList: () => Promise.resolve({ readOn: '2026-12-19', status: 'current', }),
              records,
              runCommitPorts: new Map([
                ['beam', fakeVirtualRunCommitPort({ calls, kind: 'beam', recordedProviders, records, }),],
                ['gcloud', fakeVirtualRunCommitPort({ calls, kind: 'gcloud', recordedProviders, records, }),],
                ['libvirt', fakeVirtualRunCommitPort({ calls, kind: 'libvirt', options: { templates: ['qt-local',], }, recordedProviders, records, }),],
                ['podman', fakeVirtualRunCommitPort({ calls, kind: 'podman', recordedProviders, records, }),],
              ],),
              spotProviderVerdicts: () => Promise.resolve(new Map(),),
              toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
            },);
            const previous = process.cwd();
            using _cwd = {
              [Symbol.dispose](): void {
                process.chdir(previous,);
              },
            };
            process.chdir(fixture.work,);
            const outcome = await backend.runCommit?.({ name: 'qt-local', needs: ['own-kernel',], words: ['true',], },);
            expect(outcome?.exitCode,).toBe(0,);
            expect(outcome?.machineGone,).toBe(true,);
            expect(recordedProviders,).toEqual(['libvirt',],);
            expect(calls,).toContain('libvirt:createMachine',);
            expect(calls,).toContain('libvirt:stream',);
            expect(calls,).toContain('libvirt:destroy',);
            expect(calls,).toContain('libvirt:createTemplate',);
            expect(calls,).not.toContain('libvirt:removeTemplate',);
            expect(calls.some(function isOther(call,) {
              return call.startsWith('beam:',) || call.startsWith('gcloud:',) || call.startsWith('podman:',);
            },),).toBe(false,);
            expect(await records.list(),).toEqual([],);
          },
        },),
        it({
          name: 'hands --keep-no-disk to the provider that runs and saves no template',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
            const calls: string[] = [];
            const requests: RunCommitCreateRequest[] = [];
            const recordedProviders: string[] = [];
            const fakePort: RunCommitPort = {
              ...fakeVirtualRunCommitPort({ calls, kind: 'beam', options: { templates: ['qt-old',], }, recordedProviders, records, }),
              createMachine: async (request: RunCommitCreateRequest,) => {
                requests.push(request,);
                calls.push('beam:createMachine',);
                /**
                 Provider the record written before the create names.
                 */
                const held = await records.read(request.name,);
                recordedProviders.push(((typeof held) === 'symbol') ? 'none' : held.provider,);
                return { provider: 'beam', providerName: `mvm-${request.name}`, sizeLine: 'beam size', };
              },
            };
            const backend = createAsksEachPlaceInTurnBackend({
              containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
              listGcloudOffers: () => Promise.resolve([],),
              logReadings: () => {},
              probeResources: () => Promise.resolve({ atOrAboveThreshold: false, readings: [], }),
              readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
              readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
              readGcloudPriceList: () => Promise.resolve({ readOn: '2026-12-19', status: 'current', }),
              records,
              runCommitPorts: new Map([['beam', fakePort,],],),
              spotProviderVerdicts: () => Promise.resolve(new Map(),),
              toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
            },);
            const previous = process.cwd();
            using _cwd = {
              [Symbol.dispose](): void {
                process.chdir(previous,);
              },
            };
            process.chdir(fixture.work,);
            const outcome = await backend.runCommit?.({ keepNoDisk: true, needs: ['own-kernel',], prefix: 'qt', words: ['true',], },);
            expect(outcome?.exitCode,).toBe(0,);
            expect(outcome?.machineGone,).toBe(true,);
            expect(recordedProviders,).toEqual(['beam',],);
            expect(requests,).toHaveLength(1,);
            expect(requests[0]?.keepNoDisk,).toBe(true,);
            expect(requests[0]?.templatePresent,).toBe(false,);
            expect(calls,).toContain('beam:createMachine',);
            expect(calls,).toContain('beam:destroy',);
            expect(calls,).not.toContain('beam:createTemplate',);
          },
        },),
        it({
          name: 'leaves no template when auto runs a --keep-no-disk job on this workstation libvirt port',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
            const templatesDirectory = join(sandbox.state, 'templates',);
            await mkdir(templatesDirectory, { recursive: true, },);
            let qemuCalls = 0;
            const creations: { readonly backingTemplatePath?: string; readonly image?: string; readonly name: string; }[] = [];
            const machineDisk = join(sandbox.state, 'machine-disk',);
            await writeFile(machineDisk, 'disk',);
            const backend = createAsksEachPlaceInTurnBackend({
              containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
              listGcloudOffers: () => Promise.resolve([],),
              logReadings: () => {},
              probeResources: () => Promise.resolve({ atOrAboveThreshold: false, readings: [], }),
              readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
              readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
              readGcloudPriceList: () => Promise.resolve({ readOn: '2026-12-19', status: 'current', }),
              records,
              runCommitPorts: new Map([['libvirt', createLibvirtRunCommitPort({
                operations: {
                  async create(args,) {
                    creations.push(args,);
                    return { provider: 'libvirt', providerName: args.name, sizeLine: 'local size', };
                  },
                  destroy: () => Promise.resolve(),
                  exec: () => Promise.resolve({ exitCode: 0, stderr: '', stdout: '', }),
                  pullFile: () => Promise.resolve(Buffer.from('',),),
                },
                diskPathOf: () => machineDisk,
                qemuImg: async (args: readonly string[],) => {
                  qemuCalls += 1;
                  await writeFile(args[4] ?? machineDisk, 'template',);
                  return '';
                },
                stopMachine: () => Promise.resolve(),
                templatesDirectory,
              },),],],),
              spotProviderVerdicts: () => Promise.resolve(new Map(),),
              toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
            },);
            const previous = process.cwd();
            using _cwd = {
              [Symbol.dispose](): void {
                process.chdir(previous,);
              },
            };
            process.chdir(fixture.work,);
            const outcome = await backend.runCommit?.({ keepNoDisk: true, needs: ['own-kernel',], prefix: 'qt', words: ['true',], },);
            expect(outcome?.exitCode,).toBe(0,);
            expect(outcome?.machineGone,).toBe(true,);
            expect(creations,).toHaveLength(1,);
            expect(creations[0]?.image,).toBe('ubuntu',);
            expect('backingTemplatePath' in (creations[0] ?? {}),).toBe(false,);
            expect(qemuCalls,).toBe(0,);
            expect(await readdir(templatesDirectory,),).toEqual([],);
          },
        },),
        it({
          name: 'moves a virtual-machine job past this workstation libvirt when the LXO probe is at or above its threshold',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
            const calls: string[] = [];
            const recordedProviders: string[] = [];
            const backend = createAsksEachPlaceInTurnBackend({
              containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
              listGcloudOffers: () => Promise.resolve([],),
              logReadings: () => {},
              probeResources: () => Promise.resolve({
                atOrAboveThreshold: true,
                readings: [],
                thresholdResource: { atOrAboveThreshold: true, fraction: (LXO_THRESHOLD_PERCENT + 1) / 100, resource: 'memory', source: '/proc/meminfo', status: 'measured', total: 100, used: LXO_THRESHOLD_PERCENT + 1, },
              },),
              readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
              readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
              readGcloudPriceList: () => Promise.resolve({ readOn: '2026-12-19', status: 'current', }),
              records,
              runCommitPorts: new Map([
                ['beam', fakeVirtualRunCommitPort({ calls, kind: 'beam', recordedProviders, records, }),],
                ['gcloud', fakeVirtualRunCommitPort({ calls, kind: 'gcloud', recordedProviders, records, }),],
                ['libvirt', fakeVirtualRunCommitPort({ calls, kind: 'libvirt', recordedProviders, records, }),],
                ['podman', fakeVirtualRunCommitPort({ calls, kind: 'podman', recordedProviders, records, }),],
              ],),
              spotProviderVerdicts: () => Promise.resolve(new Map(),),
              toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
            },);
            const previous = process.cwd();
            using _cwd = {
              [Symbol.dispose](): void {
                process.chdir(previous,);
              },
            };
            process.chdir(fixture.work,);
            const outcome = await backend.runCommit?.({ needs: ['own-kernel',], prefix: 'qt', words: ['true',], },);
            expect(outcome?.exitCode,).toBe(0,);
            expect(recordedProviders,).toEqual(['beam',],);
            expect(calls.some(function isLibvirt(call,) {
              return call.startsWith('libvirt:',);
            },),).toBe(false,);
            expect(await records.list(),).toEqual([],);
          },
        },),
        ...([
          {
            share: LXO_THRESHOLD_PERCENT - 1,
            takenBy: 'libvirt',
          },
          {
            share: LXO_THRESHOLD_PERCENT,
            takenBy: 'beam',
          },
        ]).map(function busyDiskCase({ share, takenBy, },): ReturnType<typeof it> {
          return it({
            name: `gives a virtual-machine job to ${takenBy} when processor and memory are idle and the disk is busy ${String(share,)}% of the time`,
            fn: async () => {
              await using sandbox = await createSandbox({},);
              const fixture = await gitFixture({ sandbox, },);
              const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
              const calls: string[] = [];
              const recordedProviders: string[] = [];
              const backend = createAsksEachPlaceInTurnBackend({
                containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
                listGcloudOffers: () => Promise.resolve([],),
                logReadings: () => {},
                probeResources: () => probeWithOnlyTheDiskBusy(share,),
                readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
                readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
                readGcloudPriceList: () => Promise.resolve({ readOn: '2026-12-19', status: 'current', }),
                records,
                runCommitPorts: new Map([
                  ['beam', fakeVirtualRunCommitPort({ calls, kind: 'beam', recordedProviders, records, }),],
                  ['gcloud', fakeVirtualRunCommitPort({ calls, kind: 'gcloud', recordedProviders, records, }),],
                  ['libvirt', fakeVirtualRunCommitPort({ calls, kind: 'libvirt', recordedProviders, records, }),],
                  ['podman', fakeVirtualRunCommitPort({ calls, kind: 'podman', recordedProviders, records, }),],
                ],),
                spotProviderVerdicts: () => Promise.resolve(new Map(),),
                toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
              },);
              const previous = process.cwd();
              using _cwd = {
                [Symbol.dispose](): void {
                  process.chdir(previous,);
                },
              };
              process.chdir(fixture.work,);
              const outcome = await backend.runCommit?.({ needs: ['own-kernel',], prefix: 'qt', words: ['true',], },);
              expect(outcome?.exitCode,).toBe(0,);
              expect(recordedProviders,).toEqual([takenBy,],);
              expect(calls.some(function isLibvirt(call,) {
                return call.startsWith('libvirt:',);
              },),).toBe(takenBy === 'libvirt',);
              expect(await records.list(),).toEqual([],);
            },
          },);
        },),
        it({
          name: 'moves a virtual-machine job to the next priced offer when this workstation libvirt refuses for capacity',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
            const calls: string[] = [];
            const recordedProviders: string[] = [];
            const backend = createAsksEachPlaceInTurnBackend({
              containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
              listGcloudOffers: () => Promise.resolve([],),
              logReadings: () => {},
              probeResources: () => Promise.resolve({ atOrAboveThreshold: false, readings: [], }),
              readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
              readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
              readGcloudPriceList: () => Promise.resolve({ readOn: '2026-12-19', status: 'current', }),
              records,
              runCommitPorts: new Map([
                ['beam', fakeVirtualRunCommitPort({ calls, kind: 'beam', recordedProviders, records, }),],
                ['gcloud', fakeVirtualRunCommitPort({ calls, kind: 'gcloud', recordedProviders, records, }),],
                ['libvirt', fakeVirtualRunCommitPort({
                  calls,
                  kind: 'libvirt',
                  options: { createError: new Error('no space left on device',), recoverable: true, },
                  recordedProviders,
                  records,
                },),],
                ['podman', fakeVirtualRunCommitPort({ calls, kind: 'podman', recordedProviders, records, }),],
              ],),
              spotProviderVerdicts: () => Promise.resolve(new Map(),),
              toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
            },);
            const previous = process.cwd();
            using _cwd = {
              [Symbol.dispose](): void {
                process.chdir(previous,);
              },
            };
            process.chdir(fixture.work,);
            const outcome = await backend.runCommit?.({ needs: ['own-kernel',], prefix: 'qt', words: ['true',], },);
            expect(outcome?.exitCode,).toBe(0,);
            expect(recordedProviders,).toEqual(['libvirt', 'beam',],);
            expect(calls,).toContain('libvirt:createMachine',);
            expect(calls,).toContain('beam:createMachine',);
            /**
             Records left after the run: the failed provider keeps its creating
             record for a sweep, and the provider that ran removed its own.
             */
            const leftRecords = await records.list();
            expect(leftRecords,).toHaveLength(1,);
            expect(leftRecords[0]?.provider,).toBe('libvirt',);
            expect(leftRecords[0]?.state,).toBe('creating',);
          },
        },),
        it({
          name: 'keeps a container job on this workstation Podman even when a libvirt port stands in the chain',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await gitFixture({ sandbox, },);
            const records = createProviderRecordStore({ dir: join(sandbox.home, 'provider-records',), },);
            const calls: string[] = [];
            const recordedProviders: string[] = [];
            const backend = createAsksEachPlaceInTurnBackend({
              containerToolchain: () => Promise.resolve({ platform: 'linux', podman: true, reason: '', usable: true, }),
              logReadings: () => {},
              probeResources: () => Promise.resolve({ atOrAboveThreshold: false, readings: [], }),
              readBeamPriceList: () => Promise.resolve(fixtureBeamPriceListRead(),),
              readCloudRunPriceList: () => Promise.resolve(fixtureCloudRunPriceListRead(),),
              records,
              runCommitPorts: new Map([
                ['beam', fakeVirtualRunCommitPort({ calls, kind: 'beam', recordedProviders, records, }),],
                ['gcloud', fakeVirtualRunCommitPort({ calls, kind: 'gcloud', recordedProviders, records, }),],
                ['libvirt', fakeVirtualRunCommitPort({ calls, kind: 'libvirt', recordedProviders, records, }),],
                ['podman', fakeVirtualRunCommitPort({ calls, kind: 'podman', recordedProviders, records, }),],
              ],),
              spotProviderVerdicts: () => Promise.resolve(new Map(),),
              toolchain: () => Promise.resolve({ kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, }),
            },);
            const previous = process.cwd();
            using _cwd = {
              [Symbol.dispose](): void {
                process.chdir(previous,);
              },
            };
            process.chdir(fixture.work,);
            const outcome = await backend.runCommit?.({ prefix: 'qt', words: ['true',], },);
            expect(outcome?.exitCode,).toBe(0,);
            expect(recordedProviders,).toEqual(['podman',],);
            expect(calls.some(function isLibvirt(call,) {
              return call.startsWith('libvirt:',);
            },),).toBe(false,);
            expect(await records.list(),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
