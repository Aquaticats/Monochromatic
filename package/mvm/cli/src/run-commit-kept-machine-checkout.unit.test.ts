/**
 The refresh script of a kept machine: it brings the checkout the last call
 left to the commit this call asked for, keeps the folders their own tool
 checks, and leaves nothing else of the old commit or of the last command.

 The cases run the built script with this computer's own shell and Git,
 against a small local repository whose second commit the first refresh did
 not know. Everything stands in a folder of the case's own.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  access,
  mkdir,
  readFile,
  rm,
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
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { runCommitRefreshScriptOf, } from '../dist/final/node/index.mjs';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';
import { gitFixture, } from './fixture.pushed-commit.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Logger of these cases.
 */
const l = tagged({ tag: 'keptMachineCheckoutCases', },);

/**
 What the pushed commits tell Git to ignore.
 */
const IGNORED = [
  'dist/',
  'target/',
  '*.local.txt',
  '',
].join('\n',);

/**
 Runs the standing Git in one fixture checkout and answers its standard output.

 @param root - fixture home the Git runs with

 @param work - checkout the command runs in

 @param args - words after `git -C <work>`

 @returns its standard output

 @example
 ```ts
 gitIn({ root, work, args: ['rev-parse', 'HEAD'] });
 ```
 */
function gitIn({
  root,
  work,
  args,
}: {
  readonly root: string;
  readonly work: string;
  readonly args: readonly string[];
},): string {
  const ran = spawnSync(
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
        HOME: root,
      },
    },
  );
  expect(ran.stderr, 'git told the case nothing',).toBe('',);
  expect(ran.status, 'git ended well',).toBe(0,);
  return ran.stdout.trim();
}

/**
 Writes one file in a checkout, making its folder first.

 @param below - checkout folder

 @param name - file path in the checkout

 @param content - its text

 @example
 ```ts
 await put({ below: repository, name: 'file.txt', content: 'two\n' });
 ```
 */
async function put({
  below,
  name,
  content,
}: {
  readonly below: string;
  readonly name: string;
  readonly content: string;
},): Promise<void> {
  const path = join(
    below,
    name,
  );
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    content,
  );
}

/**
 Answers whether one path stands below a folder.

 @param below - folder it is looked for in

 @param name - path in that folder

 @returns whether it stands there

 @example
 ```ts
 await stands({ below: repository, name: 'file.txt' });
 ```
 */
async function stands({
  below,
  name,
}: {
  readonly below: string;
  readonly name: string;
},): Promise<boolean> {
  try {
    await access(join(
      below,
      name,
    ),);
    return true;
  }
  catch (error: unknown) {
    l.debug(`${name} is gone: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Reads one file of a checkout as text.

 @param below - folder it is looked for in

 @param name - path in that folder

 @returns its text

 @example
 ```ts
 await readOf({ below: repository, name: 'file.txt' });
 ```
 */
async function readOf({
  below,
  name,
}: {
  readonly below: string;
  readonly name: string;
},): Promise<string> {
  return await readFile(
    join(
      below,
      name,
    ),
    'utf8',
  );
}

/**
 One case's fixture checkout with the refresh script and its folder.

 @param files - files the first commit holds

 @returns the fixture, the kept checkout folder and the runner

 @example
 ```ts
 const kept = await keptCheckoutOf({ files: { '.gitignore': IGNORED } });
 ```
 */
async function keptCheckoutOf({ files, }: { readonly files?: Readonly<Record<string, string>>; } = {},): Promise<{
  readonly fixture: Awaited<ReturnType<typeof gitFixture>>;
  readonly refresh: (options: { readonly commit: string; readonly remoteUrl: string; }) => ReturnType<typeof spawnSync>;
  readonly repository: string;
}> {
  const fixture = await gitFixture({
    files: {
      '.gitignore': IGNORED,
      ...files,
    },
  },);
  const standIn = await installGuestSyncStandIn({ home: fixture.root, },);
  const repository = join(
    fixture.root,
    'machine',
    'repository',
  );
  function refresh({
    commit,
    remoteUrl,
  }: {
    readonly commit: string;
    readonly remoteUrl: string;
  },) {
    const script = runCommitRefreshScriptOf({
      home: fixture.root,
      repositoryDir: repository,
      source: {
        commit,
        remoteUrl,
      },
    },);
    return spawnSync(
      'sh',
      ['-c', script,],
      {
        encoding: 'utf8',
        env: {
          ...fixtureGitEnvironment(),
          HOME: fixture.root,
          PATH: `${standIn.directory}:/usr/bin:${process.env.PATH ?? ''}`,
        },
      },
    );
  }
  return {
    fixture,
    refresh,
    repository,
  };
}

/**
 Makes a second commit in one fixture checkout, pushes it, and answers its hash.

 @param fixture - the fixture's paths

 @param message - commit message

 @returns the hash of the pushed commit

 @example
 ```ts
 await pushCommitOf({ fixture, message: 'second' });
 ```
 */
function pushCommitOf({
  fixture,
  message,
}: {
  readonly fixture: Awaited<ReturnType<typeof gitFixture>>;
  readonly message: string;
},): string {
  gitIn({
    args: [
      'add',
      '--all',
    ],
    root: fixture.root,
    work: fixture.work,
  },);
  gitIn({
    args: [
      '-c',
      'core.hooksPath=/dev/null',
      'commit',
      '--quiet',
      '--message',
      message,
    ],
    root: fixture.root,
    work: fixture.work,
  },);
  gitIn({
    args: [
      '-c',
      'core.hooksPath=/dev/null',
      'push',
      '--quiet',
      fixture.bare,
      'HEAD:refs/heads/main',
    ],
    root: fixture.root,
    work: fixture.work,
  },);
  return gitIn({
    args: [
      'rev-parse',
      'HEAD',
    ],
    root: fixture.root,
    work: fixture.work,
  },);
}

await describe({
  name: runCommitRefreshScriptOf.name,
  concurrency: 1,
  children: [
    it({
      name: 'brings the kept checkout from the old commit to a new pushed commit, detached from any branch',
      fn: async () => {
        const {
          fixture,
          refresh,
          repository,
        } = await keptCheckoutOf({ files: { 'file.txt': 'one\n', }, },);
        const first = refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },);
        expect(first.status, 'the first refresh ends well',).toBe(0,);
        expect(gitIn({
          args: [
            'rev-parse',
            '--abbrev-ref',
            'HEAD',
          ],
          root: fixture.root,
          work: repository,
        },), 'the checkout is detached',).toBe('HEAD',);
        await put({
          below: fixture.work,
          content: 'two\n',
          name: 'file.txt',
        },);
        const secondCommit = pushCommitOf({
          fixture,
          message: 'second',
        },);
        const second = refresh({
          commit: secondCommit,
          remoteUrl: fixture.bare,
        },);
        expect(second.status, 'the second refresh ends well',).toBe(0,);
        expect(gitIn({
          args: [
            'rev-parse',
            'HEAD',
          ],
          root: fixture.root,
          work: repository,
        },)).toBe(secondCommit,);
        expect(await readOf({
          below: repository,
          name: 'file.txt',
        },)).toBe('two\n',);
      },
    },),
    it({
      name: 'puts a tracked file the last command changed back to the commit',
      fn: async () => {
        const {
          fixture,
          refresh,
          repository,
        } = await keptCheckoutOf({ files: { 'file.txt': 'one\n', }, },);
        expect(refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },).status, 'the first refresh ends well',).toBe(0,);
        await put({
          below: repository,
          content: 'changed by the last command\n',
          name: 'file.txt',
        },);
        const again = refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },);
        expect(again.status, 'the refresh at the same commit ends well',).toBe(0,);
        expect(await readOf({
          below: repository,
          name: 'file.txt',
        },)).toBe('one\n',);
      },
    },),
    it({
      name: 'removes an untracked file and an untracked folder the last command left',
      fn: async () => {
        const {
          fixture,
          refresh,
          repository,
        } = await keptCheckoutOf({},);
        expect(refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },).status, 'the first refresh ends well',).toBe(0,);
        await put({
          below: repository,
          content: 'untracked\n',
          name: 'left-by-the-last-command.txt',
        },);
        await put({
          below: repository,
          content: 'untracked\n',
          name: 'left-folder/inner.txt',
        },);
        const again = refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },);
        expect(again.status, 'the refresh at the same commit ends well',).toBe(0,);
        expect(await stands({
          below: repository,
          name: 'left-by-the-last-command.txt',
        },), 'the untracked file is gone',).toBe(false,);
        expect(await stands({
          below: repository,
          name: 'left-folder/inner.txt',
        },), 'the untracked folder is gone',).toBe(false,);
      },
    },),
    it({
      name: 'removes an ignored file outside the build folders and keeps one inside target/',
      fn: async () => {
        const {
          fixture,
          refresh,
          repository,
        } = await keptCheckoutOf({},);
        expect(refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },).status, 'the first refresh ends well',).toBe(0,);
        await put({
          below: repository,
          content: 'ignored\n',
          name: 'dist/left.txt',
        },);
        await put({
          below: repository,
          content: 'kept\n',
          name: 'target/build-kept.txt',
        },);
        const again = refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },);
        expect(again.status, 'the refresh at the same commit ends well',).toBe(0,);
        expect(await stands({
          below: repository,
          name: 'dist/left.txt',
        },), 'the ignored file outside the build folders is gone',).toBe(false,);
        expect(await stands({
          below: repository,
          name: 'target/build-kept.txt',
        },), 'the ignored file inside target/ stays',).toBe(true,);
      },
    },),
    it({
      name: 'replaces a tracked file that became a folder in the new commit',
      fn: async () => {
        const {
          fixture,
          refresh,
          repository,
        } = await keptCheckoutOf({ files: { 'swap': 'a file in the first commit\n', }, },);
        expect(refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },).status, 'the first refresh ends well',).toBe(0,);
        expect(await readOf({
          below: repository,
          name: 'swap',
        },)).toBe('a file in the first commit\n',);
        await rm(
          join(
            fixture.work,
            'swap',
          ),
          { force: true, },
        );
        await put({
          below: fixture.work,
          content: 'a folder in the second commit\n',
          name: 'swap/inner.txt',
        },);
        const secondCommit = pushCommitOf({
          fixture,
          message: 'second',
        },);
        const second = refresh({
          commit: secondCommit,
          remoteUrl: fixture.bare,
        },);
        expect(second.status, 'the refresh to the new commit ends well',).toBe(0,);
        expect(await readOf({
          below: repository,
          name: 'swap/inner.txt',
        },)).toBe('a folder in the second commit\n',);
      },
    },),
    it({
      name: 'fetches nothing when the kept checkout already stands at the requested commit',
      fn: async () => {
        const {
          fixture,
          refresh,
        } = await keptCheckoutOf({},);
        expect(refresh({
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },).status, 'the first refresh ends well',).toBe(0,);
        const again = refresh({
          commit: fixture.commit,
          remoteUrl: join(
            fixture.root,
            'no-such-remote.git',
          ),
        },);
        expect(again.status, 'a refresh that fetched nothing ends well',).toBe(0,);
        expect(again.stderr, 'nothing was fetched, so nothing was announced',).toBe('',);
      },
    },),
    it({
      name: 'puts back the Git LFS pointer of a file the last command materialized',
      fn: async () => {
        const {
          fixture,
          refresh,
          repository,
        } = await keptCheckoutOf({},);
        for (const [
          key,
          value,
        ] of [
          ['filter.lfs.clean', 'git-lfs clean -- %f',],
          ['filter.lfs.smudge', 'git-lfs smudge -- %f',],
          ['filter.lfs.process', 'git-lfs filter-process',],
          ['filter.lfs.required', 'true',],
        ] as const)
          gitIn({
            args: [
              'config',
              key,
              value,
            ],
            root: fixture.root,
            work: fixture.work,
          },);
        await put({
          below: fixture.work,
          content: '*.png filter=lfs diff=lfs merge=lfs -text\n',
          name: '.gitattributes',
        },);
        await put({
          below: fixture.work,
          content: 'real-image-bytes\n',
          name: 'img.png',
        },);
        const commit = pushCommitOf({
          fixture,
          message: 'with an lfs file',
        },);
        expect(
          gitIn({
            args: [
              'show',
              'HEAD:img.png',
            ],
            root: fixture.root,
            work: fixture.work,
          },),
          'the commit holds the pointer',).toContain('version https://git-lfs.github.com/spec/',);
        expect(refresh({
          commit,
          remoteUrl: fixture.bare,
        },).status, 'the crash-free first refresh ends well',).toBe(0,);
        for (const [
          key,
          value,
        ] of [
          ['filter.lfs.clean', 'git-lfs clean -- %f',],
          ['filter.lfs.smudge', 'git-lfs smudge -- %f',],
          ['filter.lfs.process', 'git-lfs filter-process',],
          ['filter.lfs.required', 'true',],
        ] as const)
          gitIn({
            args: [
              'config',
              key,
              value,
            ],
            root: fixture.root,
            work: repository,
          },);
        await put({
          below: repository,
          content: 'real-image-bytes\n',
          name: 'img.png',
        },);
        const again = refresh({
          commit,
          remoteUrl: fixture.bare,
        },);
        expect(again.status, 'the refresh at the same commit ends well',).toBe(0,);
        expect(await readOf({
          below: repository,
          name: 'img.png',
        },)).toContain('version https://git-lfs.github.com/spec/',);
      },
    },),
  ],
},);
