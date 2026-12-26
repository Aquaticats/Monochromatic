/**
 Controls for the fresh temporary folder a `run-commit` setup phase gives the
 command when the provider's template is a snapshot of a running machine: an old
 file is gone, the folder has mode 1777, a second run starts empty again, a port
 whose template boots afresh asks for none, and the default setup script names
 neither `/tmp` nor `mount`.

 Every script runs with `/bin/sh` against a folder of the test's own under the
 scratch directory, never `/tmp` or `/var/tmp` of the computer the test runs on.

 @module
 */

import {
  execFileSync,
  spawnSync,
} from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readdir,
  stat,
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
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { runCommitSetupScriptOf, } from '../dist/final/node/index.mjs';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';
import { it, } from './fixture.test-limits.ts';

//region Helpers

/**
 Makes one checkout and bare remote under the scratch folder.

 @returns their paths and the pushed commit hash
 */
async function gitFixture(): Promise<{
  readonly bare: string;
  readonly commit: string;
  readonly root: string;
}> {
  const root = await mkdtemp(join(
    scratchRoot(),
    'mvm-run-commit-tmp-',
  ),);
  const bare = join(
    root,
    'bare.git',
  );
  const work = join(
    root,
    'work',
  );
  const env = {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: root,
  };
  execFileSync(
    standingGitProgram,
    ['init', '--bare', '--quiet', bare,],
    { env, },
  );
  execFileSync(
    standingGitProgram,
    ['init', '--quiet', work,],
    { env, },
  );
  execFileSync(
    standingGitProgram,
    ['-C', work, 'config', 'user.email', 'test@example.invalid',],
    { env, },
  );
  execFileSync(
    standingGitProgram,
    ['-C', work, 'config', 'user.name', 'Test',],
    { env, },
  );
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  execFileSync(
    standingGitProgram,
    ['-C', work, 'add', 'file.txt',],
    { env, },
  );
  execFileSync(
    standingGitProgram,
    ['-C', work, 'commit', '--quiet', '--message', 'first', '--', 'file.txt',],
    { env, },
  );
  execFileSync(
    standingGitProgram,
    ['-C', work, 'push', '--quiet', bare, 'HEAD:refs/heads/main',],
    { env, },
  );
  return {
    bare,
    commit: execFileSync(
      standingGitProgram,
      ['-C', work, 'rev-parse', 'HEAD',],
      { env, encoding: 'utf8', },
    ).trim(),
    root,
  };
}

//endregion Helpers

await describe({
  name: 'run-commit fresh temporary folder',
  children: [
    it({
      name: 'removes an old file, creates mode 1777 and starts a second run empty, with a folder of its own',
      fn: async () => {
        const fixture = await gitFixture();
        await installGuestSyncStandIn({ home: fixture.root, });
        const temporary = join(
          fixture.root,
          'machine',
          'tmp',
        );
        const mountPoint = join(
          fixture.root,
          'machine',
          'not-a-directory',
        );
        await mkdir(
          temporary,
          { recursive: true, },
        );
        await writeFile(
          mountPoint,
          'a mounting point must be a directory\n',
        );
        await writeFile(
          join(
            temporary,
            'old-file',
          ),
          'left by an earlier run\n',
        );
        const setup = runCommitSetupScriptOf({
          freshTemporary: {
            directory: temporary,
            mountPoint,
          },
          gitConfigPath: join(
            fixture.root,
            'machine',
            'gitconfig',
          ),
          home: fixture.root,
          repositoryDir: join(
            fixture.root,
            'machine',
            'repository',
          ),
          source: {
            commit: fixture.commit,
            remoteUrl: fixture.bare,
          },
        },);
        const env = {
          ...fixtureGitEnvironment(),
          HOME: fixture.root,
        };
        const first = spawnSync(
          'sh',
          ['-c', setup,],
          { encoding: 'utf8', env, },
        );
        expect(first.status,).toBe(0,);
        expect(first.stderr.trim().split('\n',),).toHaveLength(1,);
        expect(first.stderr,).toContain('could not mount a fresh ',);
        expect(await readdir(temporary,),).toEqual([],);
        expect((await stat(temporary,)).mode & 0o7777,).toBe(0o1777,);
        await writeFile(
          join(
            temporary,
            'new-file',
          ),
          'left by the first run\n',
        );
        const second = spawnSync(
          'sh',
          ['-c', setup,],
          { encoding: 'utf8', env, },
        );
        expect(second.status,).toBe(0,);
        expect(await readdir(temporary,),).toEqual([],);
        expect((await stat(temporary,)).mode & 0o7777,).toBe(0o1777,);
      },
    },),
    it({
      name: 'names neither /tmp nor mount in the default setup script',
      fn: async () => {
        const setup = runCommitSetupScriptOf({
          source: {
            commit: 'a'.repeat(40,),
            remoteUrl: 'https://example.invalid/owner/repo.git',
          },
        },);
        expect(setup,).not.toContain('/tmp',);
        expect(setup,).not.toContain('mount',);
      },
    },),
  ],
},);
