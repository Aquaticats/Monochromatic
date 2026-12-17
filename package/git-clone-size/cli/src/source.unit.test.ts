/**
 Tests for source classification and remote URL parsing.
 
 @module
 */

import { execFileSync, } from 'node:child_process';
import { mkdtempDisposable, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  detectSource,
  isRemoteInput,
  parseRemoteUrl,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

await describe({
  name: isRemoteInput.name,
  children: [
    it({
      name: 'recognizes scheme and scp-like URLs as remote',
      fn: async ({ expect, }) => {
        expect(isRemoteInput({ input: 'https://github.com/o/r.git', })).toBe(true);
        expect(isRemoteInput({ input: 'ssh://git@host/o/r.git', })).toBe(true);
        expect(isRemoteInput({ input: 'git@github.com:o/r.git', })).toBe(true);
      },
    }),

    it({
      name: 'treats local paths as not remote',
      fn: async ({ expect, }) => {
        expect(isRemoteInput({ input: '.', })).toBe(false);
        expect(isRemoteInput({ input: '/home/user/repo', })).toBe(false);
        expect(isRemoteInput({ input: './relative/path', })).toBe(false);
      },
    }),
  ],
});

await describe({
  name: detectSource.name,
  children: [
    it({
      name: 'routes a shallow local repo with no origin to remote estimation from its path',
      fn: async ({ expect, }) => {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'gcs-source-shallow-',
        ),);
        const origin = join(
          fixture.path,
          'origin',
        );
        const env = fixtureGitEnvironment();
        execFileSync(
          standingGitProgram,
          ['init', '-q', origin,],
          { env, },
        );
        execFileSync(
          standingGitProgram,
          ['-C', origin, 'config', 'user.email', 't@t.t',],
          { env, },
        );
        execFileSync(
          standingGitProgram,
          ['-C', origin, 'config', 'user.name', 't',],
          { env, },
        );
        await writeFile(
          join(origin, 'file.txt',),
          'content',
        );
        execFileSync(
          standingGitProgram,
          ['-C', origin, 'add', 'file.txt',],
          { env, },
        );
        execFileSync(
          standingGitProgram,
          ['-C', origin, 'commit', '-q', '-m', 'first', 'file.txt',],
          { env, },
        );
        const shallow = join(
          fixture.path,
          'shallow',
        );
        execFileSync(
          standingGitProgram,
          ['clone', '-q', '--depth', '1', `file://${origin}`, shallow,],
          { env, },
        );
        execFileSync(
          standingGitProgram,
          ['-C', shallow, 'remote', 'remove', 'origin',],
          { env, },
        );

        const source = await detectSource({
          cwd: fixture.path,
          input: shallow,
        },);

        expect(source.kind,).toBe('remote',);
        if (source.kind === 'remote')
          expect(source.url,).toBe(pathToFileURL(shallow,).href,);
      },
    }),

    it({
      name: 'keeps a complete local repo measuring locally',
      fn: async ({ expect, }) => {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'gcs-source-complete-',
        ),);
        const repo = join(
          fixture.path,
          'repo',
        );
        const env = fixtureGitEnvironment();
        execFileSync(
          standingGitProgram,
          ['init', '-q', repo,],
          { env, },
        );
        execFileSync(
          standingGitProgram,
          ['-C', repo, 'config', 'user.email', 't@t.t',],
          { env, },
        );
        execFileSync(
          standingGitProgram,
          ['-C', repo, 'config', 'user.name', 't',],
          { env, },
        );
        await writeFile(
          join(repo, 'file.txt',),
          'content',
        );
        execFileSync(
          standingGitProgram,
          ['-C', repo, 'add', 'file.txt',],
          { env, },
        );
        execFileSync(
          standingGitProgram,
          ['-C', repo, 'commit', '-q', '-m', 'first', 'file.txt',],
          { env, },
        );

        const source = await detectSource({
          cwd: fixture.path,
          input: repo,
        },);

        expect(source.kind,).toBe('local',);
        if (source.kind === 'local')
          expect(source.path,).toBe(repo,);
      },
    }),
  ],
});

await describe({
  name: parseRemoteUrl.name,
  children: [
    it({
      name: 'parses github https owner/repo and strips .git',
      fn: async ({ expect, }) => {
        const remote = parseRemoteUrl({ url: 'https://github.com/owner/repo.git', });
        expect(remote.host).toBe('github');
        expect(remote.owner).toBe('owner');
        expect(remote.repo).toBe('repo');
      },
    }),

    it({
      name: 'parses gitlab and keeps the final segment of a nested group path',
      fn: async ({ expect, }) => {
        const remote = parseRemoteUrl({ url: 'https://gitlab.com/group/sub/repo.git', });
        expect(remote.host).toBe('gitlab');
        expect(remote.owner).toBe('group');
        expect(remote.repo).toBe('repo');
      },
    }),

    it({
      name: 'parses scp-like github URLs',
      fn: async ({ expect, }) => {
        const remote = parseRemoteUrl({ url: 'git@github.com:owner/repo.git', });
        expect(remote.host).toBe('github');
        expect(remote.owner).toBe('owner');
        expect(remote.repo).toBe('repo');
      },
    }),

    it({
      name: 'marks an unsupported host as unknown but keeps the URL',
      fn: async ({ expect, }) => {
        const remote = parseRemoteUrl({ url: 'https://example.com/a/b', });
        expect(remote.host).toBe('unknown');
        expect(remote.url).toBe('https://example.com/a/b');
      },
    }),
  ],
});
