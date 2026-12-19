/**
 Which commit a rented machine works on: the remote URL with its credentials removed, a pushed commit answered by its
 full hash, an unpushed commit refused before any machine is made, and the old archive path when the remote does not
 answer.

 Every fixture is a throwaway checkout and a throwaway bare repository under the account's scratch, driven by the
 standing Git in an environment with no session place. A `url.<local>.insteadOf` rewrite lets the remote URL be an
 HTTPS address GitHub-shaped while the query reaches the fixture's bare repository, so no network and no credential are
 involved.
 */
import {
  spawnSync,
} from 'node:child_process';
import {
  existsSync,
} from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  fixtureGit,
} from './install-fixture-checkout-reads-for-tests.ts';
import { fixtureGitEnvironment, } from './fixture-git-environment-for-tests.ts';
import {
  anonymousRemoteUrlOf,
} from './native-rented-commit-address.ts';
import {
  anonymousGitEnvironmentLinesOf,
  anonymousGitEnvironmentUnsetLineOf,
  commitCheckoutLinesOf,
  commitFetchScriptOf,
} from './native-rented-commit-checkout.ts';
import { commitSourceOf, } from './native-rented-commit-source.ts';
import { headCommitOf, } from './native-rented-commit-published.ts';
import { pushCommandOf, } from './native-rented-commit-remote.ts';
import {
  actionScriptOf,
  RENTED_ACTION_WORDS,
} from './native-rented-machine-command.ts';
import { RENTED_REPOSITORY_DIR, } from './native-rented-machine-command-the-action-words.ts';
import {
  checksScriptOf,
  gateScriptOf,
} from './native-rented-gate-script.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import {
  createMvmStandIn,
  runAStandInDriver,
  standInCalls,
} from './stand-in-mvm-for-tests.ts';
import {
  createGateScratchDirectory,
} from './stand-in-gate-programs-for-tests.ts';

/**
 Scratch parent of every fixture of this file, never the system temporary directory.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 A GitHub-shaped HTTPS URL the fixture rewrites to its own bare repository, so the configured URL is one the machine
 could fetch and no network is reached.
 */
const FIXTURE_REMOTE_URL = 'https://example.invalid/owner/repo.git';

/**
 One fixture of a checkout, a bare remote and the checkout's origin rewritten to that bare repository.

 @param options - the configured origin URL, and whether the commit is pushed to the bare remote

 @returns the fixture and its cleanup
 */
async function repositoryFixture({
  originUrl = FIXTURE_REMOTE_URL,
  pushed = true,
  rewriteToBare = true,
}: {
  readonly originUrl?: string;
  readonly pushed?: boolean;
  readonly rewriteToBare?: boolean;
} = {},): Promise<{
  readonly checkout: string;
  readonly bare: string;
  readonly commit: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The folder this case owns.
   */
  const folder = await mkdtempDisposable(join(
    scratchParent,
    'rented-commit-fetch-',
  ),);
  /**
   The fixture's bare remote.
   */
  const bare = join(
    folder.path,
    'bare.git',
  );
  /**
   The fixture's checkout.
   */
  const checkout = join(
    folder.path,
    'checkout',
  );
  await fixtureGit({
    directory: folder.path,
    args: [
      'init',
      '--quiet',
      '--bare',
      bare,
    ],
  },);
  await fixtureGit({
    directory: folder.path,
    args: [
      'init',
      '--quiet',
      '--initial-branch=main',
      checkout,
    ],
  },);
  await fixtureGit({
    directory: checkout,
    args: [
      'config',
      'user.email',
      'test@example.invalid',
    ],
  },);
  await fixtureGit({
    directory: checkout,
    args: [
      'config',
      'user.name',
      'Test',
    ],
  },);
  await writeFile(
    join(
      checkout,
      'tracked.txt',
    ),
    'one\n',
  );
  await fixtureGit({
    directory: checkout,
    args: [
      'add',
      '--',
      'tracked.txt',
    ],
  },);
  await fixtureGit({
    directory: checkout,
    args: [
      'commit',
      '--quiet',
      '--message',
      'initial',
      '--',
      'tracked.txt',
    ],
  },);
  /**
   The commit the checkout holds.
   */
  const commit = (await fixtureGit({
    directory: checkout,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },)).trim();
  await fixtureGit({
    directory: checkout,
    args: [
      'remote',
      'add',
      'origin',
      originUrl,
    ],
  },);
  if (rewriteToBare) {
    await fixtureGit({
      directory: checkout,
      args: [
        'config',
        `url.file://${bare}.insteadOf`,
        originUrl,
      ],
    },);
  }
  if (pushed) {
    await fixtureGit({
      directory: checkout,
      args: [
        'push',
        '--quiet',
        'origin',
        'main',
      ],
    },);
  }
  return {
    checkout,
    bare,
    commit,
    async [Symbol.asyncDispose](): Promise<void> {
      await folder[Symbol.asyncDispose]();
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: anonymousRemoteUrlOf.name,
      children: [
        it({
          name: 'removes credentials, query and fragment from an HTTPS URL',
          fn: async () => {
            expect(anonymousRemoteUrlOf({
              url: 'https://user:token@github.com/owner/repo.git?token=secret#fragment',
            },),).toEqual({
              kind: 'anonymous',
              url: 'https://github.com/owner/repo.git',
            },);
          },
        },),
        it({
          name: 'rewrites an SSH or scp-like URL to anonymous HTTPS',
          fn: async () => {
            expect(anonymousRemoteUrlOf({ url: 'git@github.com:owner/repo.git', },),)
              .toEqual({ kind: 'anonymous', url: 'https://github.com/owner/repo.git', },);
            expect(anonymousRemoteUrlOf({ url: 'ssh://git@github.com/owner/repo.git', },),)
              .toEqual({ kind: 'anonymous', url: 'https://github.com/owner/repo.git', },);
          },
        },),
        it({
          name: 'refuses a local path or file URL, which the machine cannot fetch anonymously',
          fn: async () => {
            expect(anonymousRemoteUrlOf({ url: '/some/local/repo', },),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf({ url: 'file:///some/local/repo', },),).toEqual({ kind: 'refused', },);
          },
        },),
      ],
    },),
    describe({
      name: 'the anonymous Git environment a machine fetches with',
      children: [
        it({
          name: 'turns every prompt and every credential store off and skips LFS smudge',
          fn: async () => {
            /**
             The lines the machine exports.
             */
            const lines = anonymousGitEnvironmentLinesOf();
            expect(lines,).toContain("export GIT_ASKPASS=''",);
            expect(lines,).toContain('export GIT_TERMINAL_PROMPT=0',);
            expect(lines,).toContain('export GIT_CONFIG_GLOBAL=/dev/null',);
            expect(lines,).toContain('export GIT_CONFIG_NOSYSTEM=1',);
            expect(lines,).toContain('export GIT_LFS_SKIP_SMUDGE=1',);
          },
        },),
        it({
          name: 'is taken back once the checkout proved its commit, so a test run in the same shell sees no isolation',
          fn: async () => {
            /**
             The checkout lines of one commit, whose last line the build and the tests run after.
             */
            const lines = commitCheckoutLinesOf({
              repositoryDir: '/m/repository',
              remoteUrl: 'https://example.invalid/owner/repo.git',
              commit: 'a'.repeat(40,),
            },);
            expect(lines.at(-1,),).toBe(anonymousGitEnvironmentUnsetLineOf(),);
            for (const exported of anonymousGitEnvironmentLinesOf()) {
              /**
               The variable this export line sets.
               */
              const name = exported.slice('export '.length,).split('=',)[0] ?? '';
              expect(anonymousGitEnvironmentUnsetLineOf().split(' ',),).toContain(name,);
            }
          },
        },),
      ],
    },),
    describe({
      name: commitSourceOf.name,
      children: [
        it({
          name: 'answers fetch with the full commit and an anonymous URL when the remote holds the commit',
          fn: async () => {
            await using fixture = await repositoryFixture({ originUrl: 'https://user:secret@example.invalid/owner/repo.git?token=secret', },);
            const source = await commitSourceOf({ root: fixture.checkout, },);
            expect(source,).toEqual({
              kind: 'fetch',
              commit: fixture.commit,
              remoteUrl: FIXTURE_REMOTE_URL,
            },);
            expect(source.kind === 'fetch' ? source.remoteUrl : '',).not.toContain('secret',);
          },
        },),
        it({
          name: 'refuses an unpushed commit with the command that pushes it',
          fn: async () => {
            await using fixture = await repositoryFixture({ pushed: false, },);
            /**
             The refusal this case reads.
             */
            let caught: unknown;
            try {
              await commitSourceOf({ root: fixture.checkout, },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain(fixture.commit,);
            expect((caught as Error).message,).toContain('is not pushed',);
            expect((caught as Error).message,).toContain('git push origin main',);
          },
        },),
        it({
          name: 'answers push with a reason when the remote does not answer',
          fn: async () => {
            await using fixture = await repositoryFixture({ originUrl: 'file:///nonexistent/rented-remote.git', pushed: false, rewriteToBare: false, },);
            // A local URL no machine answers: `git ls-remote` fails at once rather than reaching a network.
            const source = await commitSourceOf({ root: fixture.checkout, },);
            expect(source.kind,).toBe('push',);
            expect((source as { readonly reason: string }).reason,).toContain('did not answer',);
          },
        },),
        it({
          name: 'names the full hash of the worktree HEAD',
          fn: async () => {
            await using fixture = await repositoryFixture({},);
            expect(await headCommitOf({ root: fixture.checkout, },),).toBe(fixture.commit,);
          },
        },),
        it({
          name: 'spells a push of a detached commit as a new branch',
          fn: async () => {
            expect(pushCommandOf({
              remote: 'origin',
              commit: 'a'.repeat(40,),
            },),).toBe(`git push origin ${'a'.repeat(40,)}:refs/heads/rented-${'a'.repeat(40,)}`,);
          },
        },),
      ],
    },),
    describe({
      name: 'the machine checks the full commit out before building',
      children: [
        it({
          name: 'fetches the exact full hash shallowly, with the anonymous environment, and tests HEAD before anything builds',
          fn: async () => {
            /**
             The commit hash the script fetches.
             */
            const commit = 'b'.repeat(40,);
            /**
             The script the machine runs.
             */
            const script = commitFetchScriptOf({
              repositoryDir: RENTED_REPOSITORY_DIR,
              remoteUrl: 'https://github.com/owner/repo.git',
              commit,
            },);
            expect(script,).toContain(`fetch --quiet --depth=1 origin '${commit}'`,);
            expect(script,).toContain("export GIT_ASKPASS=''",);
            expect(script,).toContain(`rev-parse HEAD`) ;
            expect(script,).toContain(`'${commit}'`,);
            expect(script,).not.toContain('tar --extract',);
            expect(script,).toContain('reset --hard --quiet',);
            expect(script,).toContain('clean --force -x --quiet',);
          },
        },),
        it({
          name: 'checks the full hash in the everyday action before cargo runs',
          fn: async () => {
            /**
             The commit and URL the action fetches.
             */
            const fetchedCommit = {
              commit: 'c'.repeat(40,),
              remoteUrl: 'https://github.com/owner/repo.git',
            };
            /**
             The action's script.
             */
            const script = actionScriptOf({
              words: RENTED_ACTION_WORDS.check,
              archivePath: '/mnt/shared/subject.tar.gz',
              action: 'check',
              fetchedCommit,
            },);
            expect(script,).toContain('GIT_ASKPASS',);
            expect(script,).not.toContain('tar --extract',);
            /**
             Where the checkout lines end and where cargo starts.
             */
            const checkAt = script.lastIndexOf(`rev-parse HEAD)`,);
            const cargoAt = script.indexOf("'cargo'",);
            expect(checkAt,).toBeGreaterThan(-1,);
            expect(checkAt,).toBeLessThan(cargoAt,);
            expect(script,).toContain(`if test "$(git -C ${RENTED_REPOSITORY_DIR} rev-parse HEAD)" != '${fetchedCommit.commit}'; then`,);
          },
        },),
        it({
          name: 'checks out the full commit in the gate and checks scripts instead of unpacking an archive',
          fn: async () => {
            /**
             The commit and URL the gate fetches.
             */
            const fetchedCommit = {
              commit: 'd'.repeat(40,),
              remoteUrl: 'https://github.com/owner/repo.git',
            };
            /**
             The two scripts a rented gate runs.
             */
            const scripts = [
              gateScriptOf({
                archivePath: '/mnt/shared/gate-subject.tar.gz',
                checksDeadlineSeconds: 900,
                fetchedCommit,
              },),
              checksScriptOf({
                archivePath: '/mnt/shared/gate-subject.tar.gz',
                checksDeadlineSeconds: 900,
                fetchedCommit,
              },),
            ];
            for (const script of scripts) {
              expect(script,).toContain('GIT_ASKPASS',);
              expect(script,).toContain(`fetch --quiet --depth=1 origin '${fetchedCommit.commit}'`,);
              expect(script,).not.toContain('tar --extract',);
              expect(script,).toContain('runuser --user ubuntu -- git -C',);
            }
          },
        },),
        it({
          name: 'keeps .git out of the manifest pass, so the machine tree hash is only the sources',
          fn: async () => {
            /**
             The checkout lines.
             */
            const lines = commitCheckoutLinesOf({
              repositoryDir: '/m/repository',
              remoteUrl: 'https://github.com/owner/repo.git',
              commit: 'e'.repeat(40,),
            },);
            expect(lines.join('\n',),).toContain('git -C /m/repository reset --hard --quiet');
          },
        },),
        it({
          name: 'checks out the exact full commit from a remote and leaves the tree at that commit',
          fn: async () => {
            await using fixture = await repositoryFixture({},);
            /**
             The tree folder the machine script uses, inside the fixture's own folder.
             */
            const repositoryDir = join(
              dirname(fixture.checkout,),
              'machine',
              'repository',
            );
            /**
             The machine's fetch script, pointed at the fixture's bare remote.
             */
            const script = commitFetchScriptOf({
              repositoryDir,
              remoteUrl: `file://${fixture.bare}`,
              commit: fixture.commit,
            },);
            /**
             What the shell answered.
             */
            const run = spawnSync(
              'sh',
              [
                '-c',
                script,
              ],
              {
                encoding: 'utf8',
                env: fixtureGitEnvironment(),
                timeout: 60_000,
              },
            );
            if (run.error !== undefined)
              throw run.error;
            expect(run.status,).toBe(0,);
            expect((await fixtureGit({
              directory: repositoryDir,
              args: [
                'rev-parse',
                'HEAD',
              ],
            },)).trim(),).toBe(fixture.commit,);
            expect(await readFile(join(
              repositoryDir,
              'tracked.txt',
            ), 'utf8',),).toBe('one\n',);
          },
        },),
        it({
          name: 'refuses a commit hash the remote does not hold, and leaves no tree to build from',
          fn: async () => {
            await using fixture = await repositoryFixture({},);
            /**
             The tree folder the machine script uses.
             */
            const repositoryDir = join(
              dirname(fixture.checkout,),
              'machine',
              'repository',
            );
            /**
             The machine's fetch script, asking for a full hash the remote does not hold.
             */
            const script = commitFetchScriptOf({
              repositoryDir,
              remoteUrl: `file://${fixture.bare}`,
              commit: 'f'.repeat(40,),
            },);
            /**
             What the shell answered.
             */
            const run = spawnSync(
              'sh',
              [
                '-c',
                script,
              ],
              {
                encoding: 'utf8',
                env: fixtureGitEnvironment(),
                timeout: 60_000,
              },
            );
            if (run.error !== undefined)
              throw run.error;
            expect(run.status,).not.toBe(0,);
            const trackedPath = join(
              repositoryDir,
              'tracked.txt',
            );
            expect(existsSync(trackedPath,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'a rented call refuses an unpushed commit before asking a provider for anything',
      children: [
        it({
          name: 'refuses before listing or creating a machine, naming the command that pushes the commit',
          fn: async () => {
            await using fixture = await repositoryFixture({ pushed: false, },);
            await using standIn = await createMvmStandIn({ answers: {}, },);
            /**
             The program that asks the everyday rented call one question.
             */
            const program = `
const { main } = await import(process.env.RENTED_MODULE_URL)
try {
  process.exitCode = await main({ argv: ['check', '--backend', 'beam', 'zh-r1'], root: process.env.ROOT })
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;
            /**
             What the child wrote.
             */
            const run = await runAStandInDriver({
              program,
              standIn,
              variables: {
                RENTED_MODULE_URL: `file://${join(import.meta.dirname, 'native-rented-machine.ts',)}`,
                ROOT: fixture.checkout,
              },
            });
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('is not pushed',);
            expect(run.stderr,).toContain('git push origin main',);
            expect(await standInCalls({ path: standIn.callsPath, },),).toEqual([],);
            expect(await standInCalls({ path: standIn.recipeCallsPath, },),).toEqual([],);
          },
        },),
        it({
          name: 'prints one line saying it pushes the archive when the remote did not answer',
          fn: async () => {
            await using fixture = await repositoryFixture({ pushed: false, },);
            await using standIn = await createMvmStandIn({
              answers: {
                list: [{ status: 0, stdout: '', },],
              },
              recipeFailures: { 'create zh-r1': 1, },
            },);
            /**
             The program that asks the everyday rented call with the archive decision already made.
             */
            const program = `
const { main } = await import(process.env.RENTED_MODULE_URL)
try {
  process.exitCode = await main({
    argv: ['check', '--backend', 'beam', 'zh-r1'],
    root: process.env.ROOT,
    commitSource: {
      kind: 'push',
      reason: 'the remote did not answer, so this call pushes the worktree snapshot as before',
    },
  })
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;
            /**
             What the child wrote.
             */
            const run = await runAStandInDriver({
              program,
              standIn,
              variables: {
                RENTED_MODULE_URL: `file://${join(import.meta.dirname, 'native-rented-machine.ts',)}`,
                ROOT: fixture.checkout,
              },
            });
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('git-policy rented machine: the remote did not answer, so this call pushes the worktree snapshot as before',);
            expect(run.stderr.split('\n',)
              .filter(function mentionsTheFallback(line: string,): boolean {
                return line.includes('the remote did not answer, so this call pushes the worktree snapshot as before',);
              },),).toHaveLength(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'the fetch path uses no archive and its failure answers the archive path',
      children: [
        it({
          name: 'runs the action after the commit fetch without pushing the worktree snapshot',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-fetch-path-', },);
            await using standIn = await createMvmStandIn({ answers: { list: [{ status: 0, stdout: '', },], }, },);
            /**
             The program that runs one whole everyday call with a fetch decision already made.
             */
            const program = `
const { main } = await import(process.env.RENTED_MODULE_URL)
process.exitCode = await main({
  argv: ['check', '--backend', 'beam', 'zh-r1'],
  commitSource: {
    kind: 'fetch',
    commit: '1'.repeat(40),
    remoteUrl: 'https://example.invalid/owner/repo.git',
  },
})
`;
            /**
             What the child wrote.
             */
            const run = await runAStandInDriver({
              program,
              standIn,
              variables: {
                RENTED_MODULE_URL: `file://${join(import.meta.dirname, 'native-rented-machine.ts',)}`,
                LOG_DIR: scratch.path,
              },
            });
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toContain('checking out commit',);
            expect(run.stderr,).not.toContain('pushing the worktree snapshot',);
            /**
             Every `mvm push` the call made.
             */
            const pushes = (await standInCalls({ path: standIn.callsPath, },))
              .map(function parsed(line: string,) {
                return JSON.parse(line,) as { readonly verb: string; readonly args: readonly string[]; };
              },)
              .filter(function isPush(call: { readonly verb: string; }): boolean {
                return call.verb === 'push';
              },);
            expect(pushes.length,).toBeGreaterThan(0,);
            for (const push of pushes)
              expect(push.args.join(' ',),).not.toContain('subject.tar.gz',);
          },
        },),
        it({
          name: 'answers false when the machine fetch script finished nonzero',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-fetch-failed-', },);
            /**
             The token whose fetch log says the script ended one.
             */
            const token = 'fixedtokenforthetest';
            /**
             The machine's shared files folder, holding that log.
             */
            const machineFiles = join(
              scratch.path,
              'machine-files',
            );
            await mkdir(
              machineFiles,
              {
                recursive: true,
                mode: 0o700,
              },
            );
            await writeFile(
              join(
                machineFiles,
                `rented-fetch-${token}.log`,
              ),
              'DONE=1\n',
            );
            await using standIn = await createMvmStandIn({
              answers: {},
              machineFiles,
            },);
            /**
             The program that asks one fetch step and prints its answer.
             */
            const program = `
const { guestBackend } = await import(new URL('./mvm-guest-backend.ts', process.env.RENTED_MODULE_URL))
const { fetchTheCommitInTheMachine } = await import(process.env.RENTED_MODULE_URL)
const fetched = await fetchTheCommitInTheMachine({
  chosen: { name: 'zh-r1', logDir: process.env.LOG_DIR },
  backend: guestBackend(),
  fetched: { commit: '1'.repeat(40), remoteUrl: 'https://example.invalid/owner/repo.git' },
  callToken: '${token}',
})
process.stdout.write('fetched ' + String(fetched) + String.fromCharCode(10))
`;
            /**
             What the child wrote.
             */
            const run = await runAStandInDriver({
              program,
              standIn,
              variables: {
                RENTED_MODULE_URL: `file://${join(import.meta.dirname, 'native-rented-machine.ts',)}`,
                LOG_DIR: scratch.path,
              },
            });
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('fetched false',);
          },
        },),
      ],
    },),
  ],
},);
