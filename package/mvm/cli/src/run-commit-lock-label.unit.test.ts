/**
 The lock name a run holds matches the name each place's `createMachine` puts on
 the machine it makes (the Google Cloud machine's `mvm-run-commit` label) for
 every place, with a long worktree name, a long `--name`, and a legacy template
 that stands or not. A child process runs the built artifact under a disposable
 home, so the run's lock directory is disposable too.

 @module
 */

import {
  execFileSync,
  spawn as startProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { createSandbox, type Sandbox, } from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Constants

/**
 Built artifact entry the child child imports.
 */
const BUILT_ENTRY = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'index.mjs',
);

/**
 Places a run may go to, each with its own name limit.
 */
const PLACES = [
  'beam',
  'gcloud',
  'aws',
  'libvirt',
] as const;

/**
 Long worktree branch whose thinned words overflow Beam's short limit.
 */
const LONG_BRANCH = 'feat/mvm-cli-the-memory-of-a-rented-machine-follows-its-processors';

/**
 Long explicit template name that must shorten at short places and stay whole at long ones.
 */
const LONG_NAME = 'git-wrapper-container-cleanup-suite';

/**
 One probe case's observed label and lock state.
 */
type ProbeResult = {
  readonly exitCode: number;
  readonly heldAtCreate: boolean;
  readonly label: string;
  readonly legacyStands: boolean;
  readonly name: string;
  readonly provider: string;
};

//endregion Constants

//region Helpers

/**
 Runs Git in one fixture folder with no host identity.

 @param input - sandbox, folder and Git arguments
 */
function gitIn({
  args,
  sandbox,
  work,
}: {
  readonly args: readonly string[];
  readonly sandbox: Sandbox;
  readonly work: string;
},): void {
  execFileSync(
    standingGitProgram,
    ['-C', work, ...args,],
    {
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
      stdio: 'ignore',
    },
  );
}

/**
 Makes a clean, pushed checkout of one commit on the long worktree branch.

 @param sandbox - sandbox holding the checkout

 @returns checkout path
 */
async function longWorktree(sandbox: Sandbox,): Promise<string> {
  /**
   Bare remote the fixture's HTTPS-shaped URL is rewritten to.
   */
  const bare = join(
    sandbox.home,
    'probe-bare.git',
  );
  /**
   Checkout folder.
   */
  const work = join(
    sandbox.home,
    'probe-work',
  );
  /**
   HTTPS-shaped remote URL rewritten locally to the bare repository.
   */
  const remote = 'https://example.invalid/owner/repo.git';
  await mkdir(
    bare,
    { recursive: true, },
  );
  await mkdir(
    work,
    { recursive: true, },
  );
  execFileSync(
    standingGitProgram,
    ['init', '--bare', '--quiet', bare,],
    {
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
      stdio: 'ignore',
    },
  );
  execFileSync(
    standingGitProgram,
    ['init', '--quiet', '-b', LONG_BRANCH, work,],
    {
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
      stdio: 'ignore',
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
    args: ['remote', 'add', 'origin', remote,],
    sandbox,
    work,
  },);
  gitIn({
    args: ['config', `url.${bare}.insteadOf`, remote,],
    sandbox,
    work,
  },);
  await writeFile(
    join(work, 'file.txt',),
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
  gitIn({
    args: ['push', '--quiet', 'origin', LONG_BRANCH,],
    sandbox,
    work,
  },);
  return work;
}

/**
 Runs the built artifact's fake-place probe in one child with the sandbox as
 home, returning each case's observed label and whether its lock was held at
 create time.

 @param input - sandbox, worktree and case descriptions

 @returns probe results per case
 */
async function probeCases({
  cases,
  sandbox,
  work,
}: {
  readonly cases: readonly {
    readonly legacyStands: boolean;
    readonly name?: string;
    readonly provider: string;
  }[];
  readonly sandbox: Sandbox;
  readonly work: string;
}): Promise<readonly ProbeResult[]> {
  /**
   Child script: imports the built artifact, runs one fake port per case and
   checks the lock named by the label the fake create receives.
   */
  const script = `
import { join, } from 'node:path';
const mod = await import(process.env.MVM_PROBE_ENTRY);
const home = process.env.HOME;
const work = process.env.MVM_PROBE_WORK;
const cases = JSON.parse(process.env.MVM_PROBE_CASES);
const results = [];
for (const one of cases) {
  const legacy = await mod.legacyWorktreeMachineNameOf({ root: work });
  const labels = [];
  let heldAtCreate = false;
  const port = {
    kind: one.provider,
    recordsOwnMachine: true,
    removesLeftMachinesItself: true,
    fullNameOf: (name) => 'mvm-' + name,
    validateName: () => {},
    listTemplates: async () => one.legacyStands ? [legacy] : [],
    createTemplate: async () => {},
    removeTemplate: async () => {},
    createMachine: async (request) => {
      labels.push(request.templateName);
      heldAtCreate = await mod.isRunCommitLockHeld({
        name: request.templateName,
        lockDirectory: join(home, '.local', 'share', 'mvm', 'run-commit-locks'),
      });
      return { provider: one.provider, providerName: 'mvm-' + request.name, sizeLine: 'probe' };
    },
    streamCommand: async () => 0,
    pullFile: async () => Buffer.from(''),
    destroyMachine: async () => {},
    mayStillStandSentence: (name) => 'may still stand: ' + name,
    isRecoverableCreateFailure: () => false,
  };
  const outcome = await mod.runCommitWithPorts({
    args: {
      ...(one.name === undefined ? {} : { name: one.name }),
      words: ['true'],
    },
    attemptsFor: () => [{ create: {}, port, provider: one.provider }],
    root: work,
    validateName: () => {},
  });
  results.push({
    exitCode: outcome.exitCode,
    heldAtCreate,
    label: labels[0] ?? '',
    legacyStands: one.legacyStands,
    name: one.name ?? '',
    provider: one.provider,
  });
}
console.log('PROBE ' + JSON.stringify(results));
`;
  /**
   Child running the probe script.
   */
  const child = startProcess(
    process.execPath,
    ['--input-type=module-typescript', '-e', script,],
    {
      env: {
        ...process.env,
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
        MVM_PROBE_CASES: JSON.stringify(cases,),
        MVM_PROBE_ENTRY: BUILT_ENTRY,
        MVM_PROBE_WORK: work,
        MVM_PROVIDER_RECORDS_DIR: join(sandbox.home, 'provider-records',),
        XDG_CACHE_HOME: join(sandbox.home, '.cache',),
        XDG_CONFIG_HOME: join(sandbox.home, '.config',),
        XDG_DATA_HOME: join(sandbox.home, '.local', 'share',),
        XDG_STATE_HOME: join(sandbox.home, '.local', 'state',),
      },
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  /**
   Standard output chunks the child printed.
   */
  const stdout: string[] = [];
  /**
   Standard error chunks the child printed.
   */
  const stderr: string[] = [];
  child.stdout.on('data', function take(data: Buffer,) {
    stdout.push(data.toString('utf8',),);
  },);
  child.stderr.on('data', function takeError(data: Buffer,) {
    stderr.push(data.toString('utf8',),);
  },);
  /**
   Close event arguments of the child: exit code and signal.
   */
  const closed: readonly unknown[] = await once(child, 'close',);
  if (closed[0] !== 0) {
    throw new Error(`probe child ended with ${String(closed[0])} (${String(closed[1])}): ${stderr.join('',)}${stdout.join('',)}`,);
  }
  /**
   Probe result line the child printed.
   */
  const line = stdout.join('',)
    .split('\n',)
    .find(function isProbe(text,) {
      return text.startsWith('PROBE ',);
    },);
  if (line === undefined)
    throw new Error(`probe child printed no result line: ${stderr.join('',)}${stdout.join('',)}`,);
  const parsed: unknown = JSON.parse(line.slice('PROBE '.length,),);
  if (!Array.isArray(parsed,))
    throw new Error(`probe child printed a non-list result: ${line}`,);
  return parsed as readonly ProbeResult[];
}

//endregion Helpers

await describe({
  name: 'run-commit holds the lock named by createMachine\'s mvm-run-commit label',
  concurrency: 1,
  children: [
    it({
      name: 'at every place for a long worktree name, a long --name and a legacy template that stands or not',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const work = await longWorktree(sandbox,);
        const cases = PLACES.flatMap(function casesOf(provider,) {
          return [
            {
              legacyStands: false,
              provider,
            },
            {
              legacyStands: false,
              name: LONG_NAME,
              provider,
            },
            {
              legacyStands: true,
              provider,
            },
            {
              legacyStands: true,
              name: LONG_NAME,
              provider,
            },
          ];
        },);
        const results = await probeCases({
          cases,
          sandbox,
          work,
        },);
        expect(results,).toHaveLength(cases.length,);
        for (const result of results) {
          if (!result.heldAtCreate) {
            throw new Error(
              `the label ${result.label} of ${result.provider} (name=${result.name}, legacy=${String(result.legacyStands)}) is not locked`,
            );
          }
          expect(result.exitCode,).toBe(0,);
          expect(result.label.length,).toBeGreaterThan(0,);
          if (result.legacyStands && (result.name === ''))
            expect(result.label.startsWith('wt-',),).toBe(true,);
        }
      },
    },),
  ],
},);
