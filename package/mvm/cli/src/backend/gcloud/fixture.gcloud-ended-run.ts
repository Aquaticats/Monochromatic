/**
 A checkout with a pushed commit and a `mvm --backend gcloud run-commit` child
 in a process group of its own, so a case can signal it the way a terminal or a
 service manager does: every process of the group at once.

 Every provider answer comes from the `gcloud` stand-in.

 @module
 */

import {
  type ChildProcess,
  spawn as startProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import spawn from 'nano-spawn';

import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  checkedSandboxEnvironment,
  CLI_PATH,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';
import {
  LAST_RESORT_MS,
} from '../../fixture.test-limits-values.ts';
import { endAtTheLastResort, } from '../../fixture.wait-with-an-end.ts';

/**
 Directory of the host's plain `git`.
 */
const GIT_DIRECTORY = '/usr/bin';

/**
 Delay between two reads of the stand-in's record.
 */
const SEEN_POLL_MS = 20;

/**
 The one zone most cases offer.
 */
export const ENDED_RUN_ZONE = 'northamerica-northeast1-a';

/**
 The run name every case uses.
 */
export const ENDED_RUN_NAME = 'wt-ended';

/**
 One prepared case.
 */
export type EndedRunCase = {
  readonly env: Readonly<Record<string, string>>;
  readonly state: string;
  readonly work: string;
};

/**
 A world offering one machine type in each of the given zones.

 @param zones - zones offered

 @returns the machine types and zones

 @example
 ```ts
 endedRunOffers(['northamerica-northeast1-a',],);
 ```
 */
export function endedRunOffers(zones: readonly string[] = [ENDED_RUN_ZONE,],): GcloudWorld {
  return {
    machineTypes: zones.map(function typeIn(zone,) {
      return {
        guestCpus: 4,
        memoryMb: 8_192,
        name: 'n4-highcpu-4',
        zone,
      };
    },),
    zones: zones.map(function zoneRecord(name,) {
      return {
        name,
        region: name.slice(
          0,
          -2,
        ),
      };
    },),
  };
}

/**
 Writes the world, a host key pair and a checkout whose one commit is pushed.

 @param sandbox - sandbox holding everything

 @param world - scenario of the stand-in

 @returns the prepared case

 @example
 ```ts
 const prepared = await prepareEndedRun({ sandbox, world: endedRunOffers(), });
 ```
 */
export async function prepareEndedRun({
  sandbox,
  world,
}: {
  readonly sandbox: Sandbox;
  readonly world: GcloudWorld;
},): Promise<EndedRunCase> {
  /**
   State directory of the stand-in.
   */
  const state = await prepareGcloudWorld({
    sandbox,
    world,
  },);
  /**
   Folder of the host key pair.
   */
  const keys = join(
    sandbox.state,
    'gcloud-host',
  );
  await mkdir(
    keys,
    { recursive: true, },
  );
  await writeFile(
    join(
      keys,
      'id_ed25519',
    ),
    'stand-in private key; no ssh reads it\n',
    { mode: 0o600, },
  );
  await writeFile(
    join(
      keys,
      'id_ed25519.pub',
    ),
    'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in\n',
  );
  /**
   Bare remote and checkout.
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
   Git settings that read nothing of this computer's.
   */
  const gitEnv = {
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: sandbox.home,
  };
  /**
   Runs Git commands, one after another.

   @param commands - words after `git` of each
   */
  async function git(commands: readonly (readonly string[])[],): Promise<void> {
    for (const args of commands) {
      // oxlint-disable-next-line no-await-in-loop -- each command builds on the one before
      await spawn(
        standingGitProgram,
        args,
        {
          env: {
            ...fixtureGitEnvironment(),
            ...gitEnv,
          },
        },
      );
    }
  }
  /**
   HTTPS-shaped remote, rewritten to the bare repository.
   */
  const remote = 'https://example.invalid/owner/repo.git';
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
      remote,
    ],
    [
      '-C',
      work,
      'config',
      `url.${bare}.insteadOf`,
      remote,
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
  return {
    env: {
      ...gcloudEnv({ state, }),
      // Long enough that a signal lands in the wait rather than between two quick retries.
      MVM_GCLOUD_QUOTA_RETRY_MS: '50',
      MVM_GCLOUD_DATA_DIR: keys,
      ...gitEnv,
      MVM_PROVIDER_RECORDS_DIR: join(
        sandbox.home,
        'provider-records',
      ),
      PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
    },
    state,
    work,
  };
}

/**
 One started run.
 */
export type EndedRun = {
  /**
   The built command.
   */
  readonly child: ChildProcess;
  /**
   Exit status, signal and standard error, once both streams closed.
   */
  readonly ended: Promise<{
    readonly code: unknown;
    readonly signal: unknown;
    readonly stderr: string;
  }>;
  /**
   What the child wrote on standard error so far.
   */
  readonly said: { stderr: string; };
  /**
   Sends one signal to every process of the run's group.
   */
  readonly signalGroup: (signal: NodeJS.Signals,) => void;
};

/**
 Starts the run in a process group of its own.

 @param prepared - prepared case

 @param sandbox - sandbox whose home the child gets

 @returns the child, what it has written, and its ending

 @example
 ```ts
 const run = startEndedRun({ prepared, sandbox, });
 ```
 */
export function startEndedRun({
  prepared,
  sandbox,
}: {
  readonly prepared: EndedRunCase;
  readonly sandbox: Sandbox;
},): EndedRun {
  /**
   The built command, leading its own process group.
   */
  const child = startProcess(
    process.execPath,
    [
      CLI_PATH,
      '--backend',
      'gcloud',
      'run-commit',
      '--name',
      ENDED_RUN_NAME,
      '--',
      'true',
    ],
    {
      cwd: prepared.work,
      detached: true,
      env: checkedSandboxEnvironment({
        env: prepared.env,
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
  /**
   What the child wrote on standard error so far.
   */
  const said = { stderr: '', };
  child.stderr
    ?.on(
    'data',
    function keep(chunk: Buffer,): void {
      said.stderr += chunk.toString('utf8',);
    },
    );
  child.stdout
    ?.resume();
  /**
   Waits for both streams to close.

   @returns exit status, signal and standard error
   */
  async function waitForClose(): EndedRun['ended'] {
    /**
     What the close event carried.
     */
    const closed: readonly unknown[] = await once(
      child,
      'close',
    );
    bound.throwIfEnded();
    return {
      code: closed[0],
      signal: closed[1],
      stderr: said.stderr,
    };
  }
  return {
    child,
    ended: waitForClose(),
    said,
    signalGroup(signal: NodeJS.Signals,): void {
      if (child.pid === undefined)
        throw new Error('the run never started',);
      process.kill(
        -child.pid,
        signal,
      );
    },
  };
}

/**
 Waits until a condition holds, failing after a deadline.

 @param holds - whether it holds now

 @param what - what was waited for

 @example
 ```ts
 await until({ holds: isDone, what: 'the end', });
 ```
 */
export async function until({
  holds,
  what,
}: {
  readonly holds: () => boolean | Promise<boolean>;
  readonly what: string;
},): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one read per poll
    if (await holds())
      return;
    // oxlint-disable-next-line no-await-in-loop -- the poll interval
    await delay(SEEN_POLL_MS,);
  }
  throw new Error(`never seen: ${what}`,);
}

/**
 Waits until the stand-in recorded a command whose words contain a text.

 @param state - stand-in state directory

 @param text - text of the command line

 @example
 ```ts
 await untilCommand({ state, text: 'compute disks create', });
 ```
 */
export async function untilCommand({
  state,
  text,
}: {
  readonly state: string;
  readonly text: string;
},): Promise<void> {
  await until({
    holds: async function recorded(): Promise<boolean> {
      return (await gcloudCalls({ state, },)).some(function contains(call,) {
        return call.join(' ',)
          .includes(text,);
      },);
    },
    what: `the command ${text}`,
  },);
}

/**
 Names of the disks the stand-in holds.

 @param state - stand-in state directory

 @returns name and zone of each

 @example
 ```ts
 await disksOf(state,);
 ```
 */
export async function disksOf(state: string,): Promise<readonly string[]> {
  return ((await readGcloudWorld({ state, },)).disks ?? []).map(function nameOf(disk,) {
    return `${disk.name} ${disk.zone}`;
  },);
}
