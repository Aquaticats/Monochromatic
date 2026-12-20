/**
 The record of a checks worktree a landing could not remove, and the removal of earlier landings' checks worktrees once their
 landing processes have ended: a stale worktree goes through the wrapper's unforced `git worktree remove`, a live one stays,
 and a removal that still cannot happen leaves a record for the next landing.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGit, } from './git-of-a-throwaway-repository-fixture.ts';
import {
  type CommandOutput,
  type GitRunner,
  checksWorktreePathPrefixOf,
  checksWorktreeRecordsFolderOf,
  recordChecksWorktreeLeft,
  recordInFileOf,
  removeChecksWorktreesOfEndedLandings,
} from '../dist/final/node/index.mjs';

/**
 One throwaway repository and the folders its test uses.
 */
type Fixture = {
  readonly root: string;
  readonly home: string;
  readonly repo: string;
  readonly runtime: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes one throwaway repository with a base commit and a folder for worktrees.

 @returns the fixture and its disposer

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture(): Promise<Fixture> {
  /**
   The folder the repository and the test's home lie under.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'landing-checks-left-',
  ),);
  /**
   The test's own home.
   */
  const home = join(
    root,
    'home',
  );
  /**
   The repository.
   */
  const repo = join(
    root,
    'repo',
  );
  /**
   The test's own runtime folder.
   */
  const runtime = join(
    root,
    'runtime',
  );
  await Promise.all([
    home,
    repo,
    runtime,
    join(
      repo,
      '.claude',
      'worktrees',
    ),
  ].map(async function make(folder,) {
    await mkdir(
      folder,
      { recursive: true, },
    );
  },));
  /**
   The environment the fixture's Git runs with.
   */
  const environment = {
    HOME: home,
    XDG_RUNTIME_DIR: runtime,
  };
  await fixtureGit({
    words: ['init', '-q', '-b', 'main',],
    folder: repo,
    environment,
  },);
  await fixtureGit({
    words: ['config', 'user.name', 'A Tester',],
    folder: repo,
    environment,
  },);
  await fixtureGit({
    words: ['config', 'user.email', 'tester@example.invalid',],
    folder: repo,
    environment,
  },);
  await writeFile(
    join(
      repo,
      'base.txt',
    ),
    'base\n',
  );
  await fixtureGit({
    words: ['add', '--', 'base.txt',],
    folder: repo,
    environment,
  },);
  await fixtureGit({
    words: ['commit', '-q', '-m', 'base',],
    folder: repo,
    environment,
  },);
  return {
    root,
    home,
    repo,
    runtime,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 The Git runner a test hands the package: the fixture's Git with the fixture's home.

 @param fixture - the fixture

 @returns the runner

 @example
 ```ts
 const git = gitOf({ fixture, });
 ```
 */
function gitOf({ fixture, }: { readonly fixture: Fixture },): GitRunner {
  return async function run(request,) {
    return await fixtureGit({
      words: request.words,
      folder: request.folder,
      environment: {
        HOME: fixture.home,
        XDG_RUNTIME_DIR: fixture.runtime,
      },
    },);
  };
}

/**
 A process number of a process that has just ended, so a test can tell an ended landing from a live one.

 @returns the ended process's number

 @example
 ```ts
 const pid = await endedPid();
 ```
 */
async function endedPid(): Promise<number> {
  /**
   The process that ends at once.
   */
  const child = spawn(
    process.execPath,
    ['-e', '',],
    { stdio: 'ignore', },
  );
  await once(
    child,
    'exit',
  );
  /**
   The process number the kernel gave it.
   */
  const { pid, } = child;
  if (pid === undefined) {
    throw new Error('the ended child reported no process number',);
  }
  return pid;
}

/**
 Adds one detached worktree of the fixture's main commit.

 @param request - the fixture and the folder name

 @returns the worktree's path

 @example
 ```ts
 const worktree = await addWorktree({ fixture, name: 'landing-checks-1-a', });
 ```
 */
async function addWorktree({
  fixture,
  name,
}: {
  readonly fixture: Fixture;
  readonly name: string;
},): Promise<string> {
  /**
   The worktree's folder.
   */
  const worktree = join(
    fixture.repo,
    '.claude',
    'worktrees',
    name,
  );
  await fixtureGit({
    words: ['worktree', 'add', '-q', '--detach', worktree, 'main',],
    folder: fixture.repo,
    environment: {
      HOME: fixture.home,
      XDG_RUNTIME_DIR: fixture.runtime,
    },
  },);
  return worktree;
}

/**
 Says whether a path is there.

 @param path - the path to look at

 @returns whether it exists

 @example
 ```ts
 const there = await pathExists('/repo/a',);
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (_error: unknown) {
    return false;
  }
}

/**
 An answer from a stand-in Git runner that succeeded and printed nothing.
 */
const EMPTY_ANSWER: CommandOutput = {
  status: 0,
  stdout: '',
  stderr: '',
};

await describe({
  name: '',
  children: [
    describe({
      name: 'the root file-enforcer targets',
      children: [
        it({
          name: 'forward FILE_ENFORCER_IDLE_SECONDS through extra_env_vars so Pants passes the landing\'s low idle time to the server',
          fn: async () => {
            /**
             The repository root BUILD file.
             */
            const rootBuild = await readFile(
              new URL('../../../../BUILD', import.meta.url,),
              'utf8',
            );
            /**
             Every root target that runs file-enforcer.
             */
            const fileEnforcerTargets = rootBuild
              .split('\nadhoc_tool(\n',)
              .filter(function runsFileEnforcer(block,) {
                return block.includes('runnable="//:file-enforcer"',);
              },);
            expect(fileEnforcerTargets.length,).toBeGreaterThan(0,);
            for (const target of fileEnforcerTargets) {
              expect(target,).toContain('"FILE_ENFORCER_IDLE_SECONDS"',);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'a checks-worktree record',
      children: [
        it({
          name: 'writes a record whole and reads it back with the worktree and landing process number',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The checks worktree's path.
             */
            const worktree = join(
              fixture.repo,
              '.claude',
              'worktrees',
              'landing-checks-123-a',
            );
            await recordChecksWorktreeLeft({
              checkoutFolder: fixture.repo,
              worktree,
              pid: 42,
            },);
            /**
             The folder the record was written into.
             */
            const recordsFolder = checksWorktreeRecordsFolderOf({ checkoutFolder: fixture.repo, },);
            /**
             The record files written.
             */
            const entries = await readdir(recordsFolder,);
            expect(entries,).toEqual(['landing-checks-123-a.json',],);
            /**
             What the record file holds.
             */
            const read = await recordInFileOf({
              file: join(
                recordsFolder,
                entries[0] ?? '',
              ),
              prefix: checksWorktreePathPrefixOf({ checkoutFolder: fixture.repo, },),
            },);
            expect(read,).toEqual({
              record: {
                worktree,
                pid: 42,
              },
            },);
          },
        },),
        it({
          name: 'names why a file holds no record when its JSON is malformed, its fields are wrong or it is absent',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The records folder.
             */
            const recordsFolder = checksWorktreeRecordsFolderOf({ checkoutFolder: fixture.repo, },);
            await mkdir(
              recordsFolder,
              { recursive: true, },
            );
            /**
             The prefix a checks worktree path must have.
             */
            const prefix = checksWorktreePathPrefixOf({ checkoutFolder: fixture.repo, },);
            /**
             The malformed contents and whether each must be refused.
             */
            const cases: readonly (readonly [string, string, boolean])[] = [
              ['not-json.json', '{', false,],
              ['not-object.json', '[]', false,],
              ['no-worktree.json', JSON.stringify({ pid: 1, }), false,],
              ['wrong-prefix.json', JSON.stringify({ worktree: '/another/worktree', pid: 1, }), false,],
              ['no-pid.json', JSON.stringify({ worktree: `${prefix}a`, }), false,],
              ['bad-pid.json', JSON.stringify({ worktree: `${prefix}a`, pid: -1, }), false,],
              ['good.json', JSON.stringify({ worktree: `${prefix}a`, pid: 1, }), true,],
            ];
            await Promise.all(cases.map(async function readCase([name, text, isRecord,],) {
              /**
               The record file.
               */
              const file = join(
                recordsFolder,
                name,
              );
              await writeFile(
                file,
                text,
              );
              /**
               What reading the file answered.
               */
              const read = await recordInFileOf({
                file,
                prefix,
              },);
              expect('record' in read,).toBe(isRecord,);
              if ((!isRecord) && ('problem' in read)) {
                expect(read.problem.length,).toBeGreaterThan(0,);
              }
            },),);
            /**
             What reading a missing file answers.
             */
            const missing = await recordInFileOf({
              file: join(
                recordsFolder,
                'missing.json',
              ),
              prefix,
            },);
            expect(missing,).toEqual({ problem: 'it is no longer there', },);
            /**
             The record file's real content, to show a good file was really read.
             */
            const good = await readFile(
              join(
                recordsFolder,
                'good.json',
              ),
              'utf8',
            );
            expect(good,).toContain(prefix,);
          },
        },),
      ],
    },),
    describe({
      name: removeChecksWorktreesOfEndedLandings.name,
      children: [
        it({
          name: 'removes an ended landing\'s checks worktree through the wrapper\'s unforced git worktree remove and deletes its record',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The ended landing's process number.
             */
            const dead = await endedPid();
            /**
             The stale checks worktree.
             */
            const worktree = join(
              fixture.repo,
              '.claude',
              'worktrees',
              `landing-checks-${String(dead,)}-a`,
            );
            await mkdir(
              worktree,
              { recursive: true, },
            );
            await recordChecksWorktreeLeft({
              checkoutFolder: fixture.repo,
              worktree,
              pid: dead,
            },);
            /**
             The Git questions the cleanup asked.
             */
            const asked: (readonly string[])[] = [];
            /**
             What the cleanup reported.
             */
            const lines: string[] = [];
            await removeChecksWorktreesOfEndedLandings({
              checkoutFolder: fixture.repo,
              git: async function answer(request,) {
                asked.push(request.words,);
                if (request.words.includes('list',)) {
                  return {
                    ...EMPTY_ANSWER,
                    stdout: `worktree ${fixture.repo}\n\nworktree ${worktree}\ndetached\n\n`,
                  };
                }
                if (request.words.includes('remove',)) {
                  await rm(
                    worktree,
                    {
                      recursive: true,
                      force: true,
                    },
                  );
                }
                return EMPTY_ANSWER;
              },
              report: function take(line,) {
                lines.push(line,);
              },
            },);
            /**
             The words of the remove question.
             */
            const removeQuestion = asked.find(function removes(words,) {
              return words.includes('remove',);
            },);
            expect(removeQuestion,).toEqual([
              'worktree',
              'remove',
              '--',
              worktree,
            ],);
            expect(removeQuestion,).not.toContain('--force',);
            expect(await pathExists(worktree,),).toBe(false,);
            /**
             The record files left.
             */
            const records = await readdir(checksWorktreeRecordsFolderOf({ checkoutFolder: fixture.repo, },),);
            expect(records,).toEqual([],);
            expect(lines.join('',),).toContain(`earlier landing's checks worktree gone: ${worktree}`,);
          },
        },),
        it({
          name: 'keeps a live landing\'s checks worktree and asks git nothing about it',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The live checks worktree, named with this test process's own number.
             */
            const worktree = join(
              fixture.repo,
              '.claude',
              'worktrees',
              `landing-checks-${String(process.pid,)}-live`,
            );
            await mkdir(
              worktree,
              { recursive: true, },
            );
            await recordChecksWorktreeLeft({
              checkoutFolder: fixture.repo,
              worktree,
              pid: process.pid,
            },);
            /**
             The Git questions the cleanup asked.
             */
            const asked: (readonly string[])[] = [];
            await removeChecksWorktreesOfEndedLandings({
              checkoutFolder: fixture.repo,
              git: async function answer(request,) {
                asked.push(request.words,);
                if (request.words.includes('list',)) {
                  return {
                    ...EMPTY_ANSWER,
                    stdout: `worktree ${fixture.repo}\n\nworktree ${worktree}\ndetached\n\n`,
                  };
                }
                return EMPTY_ANSWER;
              },
              report: function ignore() {},
            },);
            expect(asked.some(function removes(words,) {
              return words.includes('remove',);
            },),).toBe(false,);
            expect(await pathExists(worktree,),).toBe(true,);
            /**
             The record files left.
             */
            const records = await readdir(checksWorktreeRecordsFolderOf({ checkoutFolder: fixture.repo, },),);
            expect(records,).toEqual([`landing-checks-${String(process.pid,)}-live.json`,],);
          },
        },),
        it({
          name: 'keeps the record and reports the refusal when the unforced remove still cannot happen',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The ended landing's process number.
             */
            const dead = await endedPid();
            /**
             The stale checks worktree.
             */
            const worktree = join(
              fixture.repo,
              '.claude',
              'worktrees',
              `landing-checks-${String(dead,)}-busy`,
            );
            await mkdir(
              worktree,
              { recursive: true, },
            );
            await recordChecksWorktreeLeft({
              checkoutFolder: fixture.repo,
              worktree,
              pid: dead,
            },);
            /**
             What the cleanup reported.
             */
            const lines: string[] = [];
            await removeChecksWorktreesOfEndedLandings({
              checkoutFolder: fixture.repo,
              git: async function answer(request,) {
                if (request.words.includes('list',)) {
                  return {
                    ...EMPTY_ANSWER,
                    stdout: `worktree ${fixture.repo}\n\nworktree ${worktree}\ndetached\n\n`,
                  };
                }
                return {
                  status: 1,
                  stdout: '',
                  stderr: `git worktree remove --force ${worktree}\n`,
                  problem: 'refused',
                };
              },
              report: function take(line,) {
                lines.push(line,);
              },
            },);
            expect(await pathExists(worktree,),).toBe(true,);
            /**
             The record files left.
             */
            const records = await readdir(checksWorktreeRecordsFolderOf({ checkoutFolder: fixture.repo, },),);
            expect(records,).toEqual([`landing-checks-${String(dead,)}-busy.json`,],);
            expect(lines.join('',),).toContain(`earlier landing's checks worktree could not be removed: ${worktree}`,);
            expect(lines.join('',),).toContain('git worktree remove --force',);
          },
        },),
        it({
          name: 'writes a record when a listed ended landing\'s worktree has none and its unforced removal fails',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The ended landing's process number.
             */
            const dead = await endedPid();
            /**
             The stale registered checks worktree.
             */
            const worktree = await addWorktree({
              fixture,
              name: `landing-checks-${String(dead,)}-listed`,
            },);
            /**
             What the cleanup reported.
             */
            const lines: string[] = [];
            await removeChecksWorktreesOfEndedLandings({
              checkoutFolder: fixture.repo,
              git: async function answer(request,) {
                if (request.words.includes('list',)) {
                  return {
                    ...EMPTY_ANSWER,
                    stdout: `worktree ${fixture.repo}\n\nworktree ${worktree}\ndetached\n\n`,
                  };
                }
                return {
                  status: 1,
                  stdout: '',
                  stderr: 'refused\n',
                };
              },
              report: function take(line,) {
                lines.push(line,);
              },
            },);
            /**
             The records written.
             */
            const records = await readdir(checksWorktreeRecordsFolderOf({ checkoutFolder: fixture.repo, },),);
            expect(records,).toEqual([`landing-checks-${String(dead,)}-listed.json`,],);
            /**
             What reading the file answered.
             */
            const read = await recordInFileOf({
              file: join(
                checksWorktreeRecordsFolderOf({ checkoutFolder: fixture.repo, },),
                records[0] ?? '',
              ),
              prefix: checksWorktreePathPrefixOf({ checkoutFolder: fixture.repo, },),
            },);
            expect('record' in read,).toBe(true,);
            if ('record' in read) {
              expect(read.record,).toEqual({
                worktree,
                pid: dead,
              },);
            }
            expect(lines.join('',),).toContain('earlier landing\'s checks worktree could not be removed',);
          },
        },),
        it({
          name: 'removes a real ended landing\'s checked-out worktree and leaves a live landing\'s worktree standing',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The ended landing's process number.
             */
            const dead = await endedPid();
            /**
             The real worktree of the ended landing.
             */
            const stale = await addWorktree({
              fixture,
              name: `landing-checks-${String(dead,)}-real`,
            },);
            /**
             The real worktree named with this test process's live number.
             */
            const live = await addWorktree({
              fixture,
              name: `landing-checks-${String(process.pid,)}-real`,
            },);
            await recordChecksWorktreeLeft({
              checkoutFolder: fixture.repo,
              worktree: stale,
              pid: dead,
            },);
            /**
             What the cleanup reported.
             */
            const lines: string[] = [];
            await removeChecksWorktreesOfEndedLandings({
              checkoutFolder: fixture.repo,
              git: gitOf({ fixture, },),
              report: function take(line,) {
                lines.push(line,);
              },
            },);
            expect(await pathExists(stale,),).toBe(false,);
            expect(await pathExists(live,),).toBe(true,);
            expect(lines.join('',),).toContain(`earlier landing's checks worktree gone: ${stale}`,);
            /**
             The worktrees Git still registers.
             */
            const listed = await fixtureGit({
              words: ['worktree', 'list', '--porcelain',],
              folder: fixture.repo,
              environment: {
                HOME: fixture.home,
                XDG_RUNTIME_DIR: fixture.runtime,
              },
            },);
            expect(listed.stdout,).not.toContain(stale,);
            expect(listed.stdout,).toContain(live,);
          },
        },),
        it({
          name: 'reports an unreadable record and still removes the valid ended landing\'s worktree beside it',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The ended landing's process number.
             */
            const dead = await endedPid();
            /**
             The stale registered checks worktree.
             */
            const worktree = await addWorktree({
              fixture,
              name: `landing-checks-${String(dead,)}-beside`,
            },);
            /**
             The records folder.
             */
            const recordsFolder = checksWorktreeRecordsFolderOf({ checkoutFolder: fixture.repo, },);
            await mkdir(
              recordsFolder,
              { recursive: true, },
            );
            await writeFile(
              join(
                recordsFolder,
                'broken.json',
              ),
              '{',
            );
            /**
             What the cleanup reported.
             */
            const lines: string[] = [];
            await removeChecksWorktreesOfEndedLandings({
              checkoutFolder: fixture.repo,
              git: gitOf({ fixture, },),
              report: function take(line,) {
                lines.push(line,);
              },
            },);
            expect(lines.join('',),).toContain('checks worktree record');
            expect(lines.join('',),).toContain('broken.json could not be read',);
            expect(await pathExists(worktree,),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
