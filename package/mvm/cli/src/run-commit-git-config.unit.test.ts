/**
 Controls for the empty global Git configuration one `run-commit` run gives its
 command: the setup creates a writable file of the run's own and the command's
 `git config --global` writes it while `/dev/null` stays the character device.

 @module
 */

import { execFileSync, spawnSync, } from 'node:child_process';
import { statSync, } from 'node:fs';
import {
  mkdir,
  mkdtemp,
  readFile,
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

import {
  RUN_COMMIT_GIT_CONFIG_PATH,
  runCommitCommandScriptOf,
  runCommitSetupScriptOf,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Makes one checkout and bare remote under the scratch folder.

 @returns their paths and the pushed commit hash
 */
async function gitFixture(): Promise<{
  readonly bare: string;
  readonly commit: string;
  readonly root: string;
  readonly work: string;
}> {
  const root = await mkdtemp(join(
    scratchRoot(),
    'mvm-run-commit-gitconfig-',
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
  return {
    bare,
    commit: execFileSync(
      standingGitProgram,
      ['-C', work, 'rev-parse', 'HEAD',],
      { env, encoding: 'utf8', },
    ).trim(),
    root,
    work,
  };
}

await describe({
  name: 'run-commit global Git configuration',
  children: [
    it({
      name: 'gives the command a writable global configuration file and leaves /dev/null a character device after git config --global',
      fn: async () => {
        const fixture = await gitFixture();
        const repository = join(
          fixture.root,
          'machine',
          'repository',
        );
        const configPath = join(
          fixture.root,
          'machine',
          'gitconfig',
        );
        const setup = runCommitSetupScriptOf({
          gitConfigPath: configPath,
          repositoryDir: repository,
          source: {
            commit: fixture.commit,
            remoteUrl: fixture.bare,
          },
        },);
        const command = runCommitCommandScriptOf({
          gitConfigPath: configPath,
          repositoryDir: repository,
          words: ['git config --global test.key value; test -c /dev/null',],
        },);
        expect(setup,).toContain(`export GIT_CONFIG_GLOBAL='${configPath}'`,);
        expect(setup,).not.toContain('GIT_CONFIG_GLOBAL=/dev/null',);
        expect(RUN_COMMIT_GIT_CONFIG_PATH.endsWith('/gitconfig',),).toBe(true,);
        /**
         Result of running setup then the command with the host's shell.
         */
        const ran = spawnSync(
          'sh',
          ['-c', `set -e\n${setup}\n${command}`,],
          {
            encoding: 'utf8',
            env: {
              ...fixtureGitEnvironment(),
              HOME: fixture.root,
            },
          },
        );
        expect(ran.stderr,).toBe('',);
        expect(ran.status,).toBe(0,);
        expect(await readFile(
          configPath,
          'utf8',
        ),).toContain('[test]\n\tkey = value\n',);
        expect(statSync('/dev/null',).isCharacterDevice(),).toBe(true,);
      },
    },),
    it({
      name: 'truncates the run-global configuration on every setup so an earlier command setting does not carry into the template',
      fn: async () => {
        const fixture = await gitFixture();
        const repository = join(
          fixture.root,
          'machine',
          'repository',
        );
        const configPath = join(
          fixture.root,
          'machine',
          'gitconfig',
        );
        const setup = runCommitSetupScriptOf({
          gitConfigPath: configPath,
          repositoryDir: repository,
          source: {
            commit: fixture.commit,
            remoteUrl: fixture.bare,
          },
        },);
        await mkdir(join(fixture.root, 'machine',), { recursive: true, });
        await writeFile(
          configPath,
          '[old]\n\tvalue = left\n',
        );
        const ran = spawnSync(
          'sh',
          ['-c', setup,],
          {
            encoding: 'utf8',
            env: {
              ...fixtureGitEnvironment(),
              HOME: fixture.root,
            },
          },
        );
        expect(ran.stderr,).toBe('',);
        expect(ran.status,).toBe(0,);
        expect(await readFile(
          configPath,
          'utf8',
        ),).toBe('',);
      },
    },),
  ],
},);
