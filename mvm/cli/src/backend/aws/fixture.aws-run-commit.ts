/**
 A checkout with a pushed commit and a `mvm --backend aws run-commit` case: the
 AWS stand-in, the `ssh` and `scp` stand-ins, and a pretend guest whose `/root`
 only its stand-in `sudo` opens.

 Every provider answer comes from the stand-ins; nothing here is a claim about
 what Amazon or its guest do.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';
import {
  findRootCached,
  PNPM_WORKSPACE,
} from '@monochromatic-dev/fs-path-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { RUN_COMMIT_REPOSITORY_DIR, } from '../../../dist/final/node/index.mjs';
import {
  runCli,
  type CliResult,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { prepareStandInGuest, } from '../gcloud/fixture.gcloud-guest-files.ts';
import {
  startAwsDirectServer,
  writeAwsDirectCommand,
  type DirectServer,
  type DirectServerOverride,
} from './fixture.aws-direct-server.ts';
import {
  awsCalls,
  awsEnv,
  prepareAwsWorld,
  type AwsWorld,
  type MachineWorld,
  type WorldRegion,
} from './fixture.aws-world.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 Directory of the host's plain `git`.
 */
const GIT_DIRECTORY = '/usr/bin';

/**
 Repository root holding the lock file the dev-tools recipe reads.
 */
const REPOSITORY_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Remote URL the post-checkout script fetches, rewritten to the fixture's bare
 repository.
 */
const REMOTE_URL = 'https://example.invalid/owner/repo.git';

/**
 Sentinel meaning this case uses the stand-in aws program instead of a local
 Amazon server.
 */
const NO_DIRECT_SERVER: unique symbol = Symbol('run-commit case has no local Amazon server');

/**
 Sentinel meaning this case records no direct-path aws programs.
 */
const NO_PROGRAMS_RECORDER: unique symbol = Symbol('run-commit case has no direct program recorder');

//region World

/**
 One region where the account may run 32 processors of either market, with a
 small spot type and a KVM-capable one.

 @param kvmPrice - hourly spot price of the KVM-capable four-processor type

 @param smallPrice - hourly spot price of the two-processor type

 @returns the region

 @example
 ```ts
 const region = awsRegionOf();
 ```
 */
export function awsRegionOf({
  kvmPrice = '0.0900',
  smallPrice = '0.0400',
}: {
  readonly kvmPrice?: string;
  readonly smallPrice?: string;
} = {},): WorldRegion {
  return {
    onDemand: {
      'c8i.xlarge': '0.4032000000',
      'm7i.2xlarge': '0.4032000000',
      'm7i.large': '0.1008000000',
      'm7i.xlarge': '0.2016000000',
    },
    quotas: {
      'L-1216C47A': 32,
      'L-34B43A08': 32,
    },
    spot: [
      {
        type: 'm7i.large',
        usd: smallPrice,
        zone: 'us-east-1a',
      },
      {
        type: 'm7i.xlarge',
        usd: '0.0800',
        zone: 'us-east-1a',
      },
      {
        type: 'c8i.xlarge',
        usd: kvmPrice,
        zone: 'us-east-1a',
      },
      {
        type: 'm7i.2xlarge',
        usd: '0.1600',
        zone: 'us-east-1a',
      },
    ],
    types: [
      {
        memoryMiB: 4_096,
        name: 'm7i.large',
        vcpus: 2,
      },
      {
        memoryMiB: 16_384,
        name: 'm7i.xlarge',
        vcpus: 4,
      },
      {
        memoryMiB: 16_384,
        name: 'c8i.xlarge',
        vcpus: 4,
      },
      {
        memoryMiB: 32_768,
        name: 'm7i.2xlarge',
        vcpus: 8,
      },
    ],
  };
}

/**
 One case's world: one region in `us-east-1`, its spot prices and machines.

 @param machines - what goes on with machines

 @param region - what the region answers, defaulting to {@link awsRegionOf}

 @returns the world

 @example
 ```ts
 const world = awsWorldOf({ machines: {} });
 ```
 */
export function awsWorldOf({
  machines = {},
  region = awsRegionOf(),
}: {
  readonly machines?: MachineWorld;
  readonly region?: WorldRegion;
} = {},): AwsWorld {
  return {
    machines,
    regions: {
      'us-east-1': region,
    },
  };
}

//endregion World

//region Git and guest

/**
 Quotes one word for a POSIX shell.

 @param word - word to quote

 @returns the quoted word

 @example
 ```ts
 shellQuoted(`it's`); // `'it'\\''s'`
 ```
 */
function shellQuoted(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 The ssh or scp stand-in command, as one JSON array.

 @param tool - which program it stands for

 @returns the command words

 @example
 ```ts
 sshStandIn('ssh');
 ```
 */
function sshStandIn(tool: string,): string {
  return JSON.stringify([
    STAND_IN_RUNTIME,
    join(
      import.meta.dirname,
      'fixture.aws-ssh-stand-in.ts',
    ),
    tool,
  ],);
}

/**
 Makes a checkout whose remote is rewritten to a local bare repository, with one
 pushed commit.

 @param sandbox - sandbox holding it

 @returns the checkout folder and its commit

 @example
 ```ts
 const fixture = await prepareWorktree(sandbox);
 ```
 */
async function prepareWorktree(sandbox: Sandbox,): Promise<{
  readonly bare: string;
  readonly commit: string;
  readonly work: string;
}> {
  /**
   Bare remote.
   */
  const bare = join(
    sandbox.home,
    'bare.git',
  );
  /**
   Checkout the run starts in.
   */
  const work = join(
    sandbox.home,
    'work',
  );
  /**
   Git environment isolated from this computer.
   */
  const gitEnv = {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: sandbox.home,
  };
  /**
   Runs Git commands one after another.

   @param commands - words after `git` of each
   */
  async function git(commands: readonly (readonly string[])[]): Promise<void> {
    for (const args of commands) {
      // oxlint-disable-next-line no-await-in-loop -- each command builds on the one before
      await spawn(
        standingGitProgram,
        args,
        { env: gitEnv, },
      );
    }
  }
  await git([
    [
      'init',
      '--bare',
      '--quiet',
      bare,
    ],
    [
      'init',
      '--quiet',
      '--initial-branch=main',
      work,
    ],
    [
      '-C',
      work,
      'config',
      'user.email',
      'test@example.invalid',
    ],
    [
      '-C',
      work,
      'config',
      'user.name',
      'Test',
    ],
    [
      '-C',
      work,
      'remote',
      'add',
      'origin',
      REMOTE_URL,
    ],
    [
      '-C',
      work,
      'config',
      `url.${bare}.insteadOf`,
      REMOTE_URL,
    ],
  ],);
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  await git([
    [
      '-C',
      work,
      'add',
      'file.txt',
    ],
    [
      '-C',
      work,
      'commit',
      '--quiet',
      '--message',
      'first',
    ],
    [
      '-C',
      work,
      'push',
      '--quiet',
      'origin',
      'main',
    ],
  ],);
  /**
   What the rev-parse command printed.
   */
  const commitAnswer = await spawn(
    standingGitProgram,
    [
      '-C',
      work,
      'rev-parse',
      'HEAD',
    ],
    { env: gitEnv, },
  );
  /**
   Text the rev-parse command printed.
   */
  const commitText = commitAnswer.stdout;
  return {
    bare,
    commit: commitText.trim(),
    work,
  };
}

/**
 The stand-in `git` the pretend guest runs: the host's Git with the remote URL
 rewritten to the fixture's bare repository, since the guest checkout runs with
 no global config.

 @param bare - bare repository

 @returns the script text

 @example
 ```ts
 guestGitScript('/tmp/bare.git');
 ```
 */
function guestGitScript(bare: string,): string {
  return [
    '#!/bin/sh',
    `exec ${shellQuoted(standingGitProgram,)} -c ${shellQuoted(`url.${bare}.insteadOf=${REMOTE_URL}`,)} "$@"`,
    '',
  ].join('\n',);
}

//endregion Git and guest

//region Case

/**
 One prepared case.

 @example
 ```ts
 await using made = await awsRunCommitCase({ sandbox, world: awsWorldOf() });
 ```
 */
export type AwsRunCommitCase = {
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly work: string;
  readonly commit: string;
  /**
   Calls the stand-in `aws` command recorded.
   */
  readonly calls: () => Promise<readonly (readonly string[])[]>;
  /**
   Every `aws` program started, when the case runs the direct path.
   */
  readonly programs: () => Promise<readonly (readonly string[])[]>;
  /**
   Local Amazon server of the direct path, when the case uses it.
   */
  readonly server?: DirectServer;
  /**
   Runs the built `mvm` in the fixture worktree.
   */
  readonly mvm: (
    args: readonly string[],
    more?: Readonly<Record<string, string>>,
  ) => Promise<CliResult>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Prepares one AWS `run-commit` case: stand-in world, keypair, worktree and
 pretend guest.

 @param sandbox - disposable home and programs

 @param files - files the pretend guest's checkout holds

 @param world - scenario of the stand-in

 @returns the prepared case

 @example
 ```ts
 const made = await awsRunCommitCase({ sandbox, world: awsWorldOf() });
 ```
 */
export async function awsRunCommitCase({
  sandbox,
  world = awsWorldOf(),
  files = {},
  direct = false,
  directOverride,
}: {
  readonly sandbox: Sandbox;
  readonly world?: AwsWorld;
  readonly files?: Readonly<Record<string, Uint8Array>>;
  readonly direct?: boolean;
  readonly directOverride?: DirectServerOverride;
},): Promise<AwsRunCommitCase> {
  /**
   Pretend guest holding the checkout files.
   */
  // The setup phase initializes the checkout itself, so the stand-in makes no
  // empty `.git` folder that would read as an already initialized repository.
  const guest = await prepareStandInGuest({
    files,
    folder: join(
      sandbox.state,
      'guest',
    ),
    gitDirectory: false,
    repository: RUN_COMMIT_REPOSITORY_DIR,
  },);
  /**
   Worktree and pushed commit.
   */
  const {
    bare,
    commit,
    work,
  } = await prepareWorktree(sandbox,);
  /**
   Folder of the stand-in `git` the guest's checkout phase finds on its PATH.
   */
  const guestGitFolder = join(
    guest.folder,
    'bin',
  );
  await mkdir(
    guestGitFolder,
    { recursive: true, },
  );
  await writeFile(
    join(
      guestGitFolder,
      'git',
    ),
    guestGitScript(bare,),
    { mode: 0o755, },
  );
  await writeFile(
    join(
      sandbox.home,
      'chromapm.lock.json',
    ),
    await readFile(
      join(
        REPOSITORY_ROOT,
        'chromapm.lock.json',
      ),
      'utf8',
    ),
  );
  /**
   State directory of the stand-in `aws` command.
   */
  const state = await prepareAwsWorld({
    sandbox,
    world: {
      ...world,
      guestFolder: guest.folder,
    },
  },);
  /**
   Folder of this backend's keypair.
   */
  const data = join(
    sandbox.state,
    'aws-data',
  );
  await mkdir(
    data,
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        data,
        'id_ed25519',
      ),
      'a stand-in private key',
    ),
    writeFile(
      join(
        data,
        'id_ed25519.pub',
      ),
      'ssh-ed25519 AAAAstandin mvm\n',
    ),
  ],);
  /**
   Local Amazon server of the direct path, when this case uses it.
   */
  const server: DirectServer | typeof NO_DIRECT_SERVER = direct
    ? await startAwsDirectServer({
      ...((directOverride === undefined) ? {} : { override: directOverride, }),
      state,
      world: {
        ...world,
        guestFolder: guest.folder,
      },
    },)
    : NO_DIRECT_SERVER;
  /**
   Programs recorded by the direct path's `aws` executable.
   */
  const programs = direct
    ? await writeAwsDirectCommand({
      sandbox,
      state,
    },)
    : NO_PROGRAMS_RECORDER;
  /**
   What every call of `mvm` in this case gets.
   */
  const env: Readonly<Record<string, string>> = {
    ...(direct
      ? {
        MVM_AWS_API_URL: (server === NO_DIRECT_SERVER) ? '' : server.apiUrl,
        MVM_FAKE_AWS_DIR: state,
      }
      : awsEnv({ state, },)),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    MVM_AWS_BAKE_START: '0',
    MVM_AWS_DATA_DIR: data,
    MVM_AWS_RETRY_MS: '10',
    MVM_AWS_SCP_COMMAND: sshStandIn('scp',),
    MVM_AWS_SESSION_PLUGIN: JSON.stringify([
      process.execPath,
      '--eval',
      '0',
    ],),
    MVM_AWS_SSH_COMMAND: sshStandIn('ssh',),
    MVM_PROVIDER_RECORDS_DIR: join(
      sandbox.home,
      'provider-records',
    ),
    PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
  };
  return {
    calls: async function calls(): Promise<readonly (readonly string[])[]> {
      return await awsCalls({ state, },);
    },
    programs: async function recorded(): Promise<readonly (readonly string[])[]> {
      return (programs === NO_PROGRAMS_RECORDER) ? [] : await programs();
    },
    ...((server === NO_DIRECT_SERVER) ? {} : { server, }),
    commit,
    env,
    async mvm(
      args: readonly string[],
      more: Readonly<Record<string, string>> = {},
    ): Promise<CliResult> {
      return await runCli({
        args,
        backendWords: [
          '--backend',
          'aws',
        ],
        cwd: work,
        env: {
          ...env,
          ...more,
        },
        sandbox,
      },);
    },
    sandbox,
    state,
    work,
    async [Symbol.asyncDispose](): Promise<void> {
      if (server !== NO_DIRECT_SERVER)
        await server[Symbol.asyncDispose]();
      await guest[Symbol.asyncDispose]();
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

//endregion Case
