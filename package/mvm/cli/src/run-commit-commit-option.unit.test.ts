/**
 Controls for `mvm run-commit --commit`: the guest checks out the revision the
 caller names while the worktree stands on a later commit, and the pushed-commit
 rule still holds.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  createSandbox,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  copyGitRepository,
  FIXTURE_REMOTE_URL,
} from './fixture.git-repository.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import { it, } from './fixture.test-limits.ts';

/**
 The directory holding the host's plain `git`, so no wrapper launcher needs Node
 on the restricted test `PATH`.
 */
const GIT_DIRECTORY = '/usr/bin';

/**
 Runs one Git command in a fixture checkout with no global or system config.
 */
function gitIn({
  args,
  sandbox,
  work,
}: {
  readonly args: readonly string[];
  readonly sandbox: Sandbox;
  readonly work: string;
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
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
    },
  ).trim();
}

/**
 Environment a test's CLI needs to find both the stand-in Beam command and the
 host's Git for its preflight.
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
 Commits a second change on top of the fixture's pushed commit and pushes it, so
 the checkout stands on that later commit.
 */
async function pushLaterCommit({
  sandbox,
  work,
}: {
  readonly sandbox: Sandbox;
  readonly work: string;
},): Promise<string> {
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
  gitIn({
    args: ['push', '--quiet', 'origin', 'main',],
    sandbox,
    work,
  },);
  return gitIn({
    args: ['rev-parse', 'HEAD',],
    sandbox,
    work,
  },);
}

await describe({
  name: 'run-commit --commit',
  children: [
    it({
      name: 'runs the named revision although the worktree stands on a later commit with uncommitted changes',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Pushed fixture checkout copied into this case's sandbox.
         */
        const fixture = await copyGitRepository({ root: join(
          sandbox.home,
          'git-fixture',
        ), },);
        /**
         The earlier commit the caller names, which the worktree no longer stands on.
         */
        const first = fixture.commit;
        await pushLaterCommit({
          sandbox,
          work: fixture.work,
        },);
        /**
         The later commit the worktree stands on.
         */
        const second = gitIn({
          args: ['rev-parse', 'HEAD',],
          sandbox,
          work: fixture.work,
        },);
        expect(second,).not.toBe(first,);
        await writeFile(
          join(
            fixture.work,
            'file.txt',
          ),
          'dirty\n',
        );
        /**
         State directory of the stand-in Beam command.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        const result = await runCli({
          args: ['run-commit', '--commit', 'HEAD~1', '--', 'git', 'rev-parse', 'HEAD',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Everything the stand-in Beam command was given, one line per call.
         */
        const callsText = (await beamCalls({ state, },))
          .map(function joined(call,) {
            return call.join(' ',);
          },)
          .join('\n',);
        expect(callsText,).toContain(first,);
        expect(callsText,).not.toContain(second,);
      },
    },),
    it({
      name: 'still refuses a commit the remote does not hold and names the push command',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Pushed fixture checkout copied into this case's sandbox.
         */
        const fixture = await copyGitRepository({ root: join(
          sandbox.home,
          'git-fixture',
        ), },);
        await writeFile(
          join(
            sandbox.home,
            'global-gitconfig',
          ),
          `[url "${fixture.bare}"]\n\tinsteadOf = ${FIXTURE_REMOTE_URL}\n`,
        );
        await writeFile(
          join(
            fixture.work,
            'file.txt',
          ),
          'unpushed\n',
        );
        gitIn({
          args: ['add', 'file.txt',],
          sandbox,
          work: fixture.work,
        },);
        gitIn({
          args: ['commit', '--quiet', '--message', 'unpushed', '--', 'file.txt',],
          sandbox,
          work: fixture.work,
        },);
        /**
         Commit the remote does not hold.
         */
        const unpushed = gitIn({
          args: ['rev-parse', 'HEAD',],
          sandbox,
          work: fixture.work,
        },);
        /**
         State directory of the stand-in Beam command.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        const result = await runCli({
          args: ['run-commit', '--commit', unpushed, '--', 'true',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain(`the commit ${unpushed} is not pushed to 'origin'`,);
        expect(result.stderr,).toContain('git push origin main',);
        expect(await beamCalls({ state, },),).toEqual([],);
      },
    },),
  ],
},);
