/**
 The command a person runs for the two units: which of the three steps it takes, what it refuses, and the paths it derives from the home
 and the checkout it finds.

 Each case gives a checkout-shaped folder of its own, a home of its own, and a runner that answers instead of asking a service manager,
 so a case shows the files this command writes and the words it says without this machine's manager being asked anything.

 The runner also refuses a Git question the way this repository's wrapper does, from any folder but a checkout's root: `mise` runs a
 package task in the package's own folder
 (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`),
 which is several folders below the root, so a case that asks Git from the folder it was started in is refused here as it is
 refused on this workstation.

 @module
 */

import {
  cp,
  mkdir,
  mkdtemp,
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

import {
  PATH_UNIT_NAME,
  SERVICE_UNIT_NAME,
  mainOfThePiPluginsRebuildUnit,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The prefix of one case's fixture, so a reader of the scratch root knows what made it.
 */
const FIXTURE_PREFIX = 'pi-plugins-rebuild-unit-command-';

/**
 The two unit sources of this package, which a fixture checkout holds as the checkout it stands for would.
 */
const UNIT_SOURCE_FOLDER = new URL('../systemd/', import.meta.url,);

/**
 The interpreter a case's `which` answers, which no case runs.
 */
const NODE = '/usr/bin/node';

/**
 The folder of the fixture that stands for a linked worktree of its checkout, named as Git names the worktrees of a repository.
 */
const WORKTREE_FOLDER_NAME = 'worktree-one';

/**
 The Git directory Git gives the fixture's worktree, inside the Git directory every worktree of the fixture shares.
 */
const WORKTREE_GIT_DIRECTORY_PARTS: readonly string[] = [
  '.git',
  'worktrees',
  WORKTREE_FOLDER_NAME,
];

/**
 The line a worktree's `.git` file holds, naming the Git directory Git gave it.
 */
const WORKTREE_MARKER_PREFIX = 'gitdir:';

/**
 The text a worktree's Git directory holds in its `commondir` file, which is the Git directory every worktree of the repository
 shares, two folders above it.
 */
const WORKTREE_COMMONDIR_TEXT = '../..';

//endregion

//region What one case is given

/**
 A checkout-shaped folder and the account's home, with the files a command reads.
 */
type Fixture = {
  /**
   The folder that stands for the main checkout.
   */
  readonly repository: string;

  /**
   The folder that stands for the account's home.
   */
  readonly home: string;

  /**
   The folder of this repository's package inside the fixture, which is where `mise` starts the command's own code.
   */
  readonly packageFolder: string;

  /**
   A linked worktree of the fixture, marked with the two files Git writes into one.
   */
  readonly worktreeFolder: string;

  /**
   Every command the command ran, in the order it ran them.
   */
  readonly commands: string[];

  /**
   The folder every Git question was asked in, in the order the questions were asked, which is empty when no Git was asked.
   */
  readonly gitFolders: string[];

  /**
   Every line it reported.
   */
  readonly reported: string[];

  /**
   Whether the fixture holds a commit on `main`, which is what writes its reflog.
   */
  holdsTheReflog: boolean;

  /**
   Removes the case's folder.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a checkout-shaped folder, a home beside it, and the unit sources and the program a command reads.

 @param holdsTheReflog - whether the fixture holds the reflog the path unit would watch

 @returns the fixture

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture({ holdsTheReflog = true, }: { readonly holdsTheReflog?: boolean } = {},): Promise<Fixture> {
  await mkdir(scratchRoot(), { recursive: true, },);
  const folder = await mkdtemp(join(scratchRoot(), FIXTURE_PREFIX,),);
  const repository = join(folder, 'checkout',);
  const home = join(folder, 'home',);
  const packageFolder = join(repository, 'package', 'pi-shared', 'subagent-driver',);
  const worktreeFolder = join(folder, WORKTREE_FOLDER_NAME,);
  await mkdir(join(packageFolder, 'systemd',), { recursive: true, },);
  await mkdir(join(packageFolder, 'src',), { recursive: true, },);
  await mkdir(join(repository, '.git', 'logs', 'refs', 'heads',), { recursive: true, },);
  // The worktree a run works in has the package's folder too, so a case can start the command's own code where `mise` would start it
  // there.
  await mkdir(
    join(
      worktreeFolder,
      'package',
      'pi-shared',
      'subagent-driver',
      'src',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      repository,
      ...WORKTREE_GIT_DIRECTORY_PARTS,
    ),
    { recursive: true, },
  );
  await mkdir(home, { recursive: true, },);
  await Promise.all([SERVICE_UNIT_NAME, PATH_UNIT_NAME,].map(async function copySource(unitName,) {
    await cp(
      new URL(unitName, UNIT_SOURCE_FOLDER,),
      join(packageFolder, 'systemd', unitName,),
    );
  },),);
  await writeFile(join(packageFolder, 'src', 'refresh-the-built-files-while-main-moves.ts',), '', 'utf8',);
  if (holdsTheReflog) {
    await writeFile(join(repository, '.git', 'logs', 'refs', 'heads', 'main',), '', 'utf8',);
  }
  // The two files Git writes into a linked worktree, in the shapes a capture of this repository's own worktree holds
  // (`src/throwaway-repository-fixture.ts` writes the same two for the main checkout guard's tests).
  await Promise.all([
    writeFile(
      join(worktreeFolder, '.git',),
      `${WORKTREE_MARKER_PREFIX} ${join(
        repository,
        ...WORKTREE_GIT_DIRECTORY_PARTS,
      )}\n`,
      'utf8',
    ),
    writeFile(
      join(
        repository,
        ...WORKTREE_GIT_DIRECTORY_PARTS,
        'commondir',
      ),
      `${WORKTREE_COMMONDIR_TEXT}\n`,
      'utf8',
    ),
  ],);
  return {
    repository,
    home,
    packageFolder,
    worktreeFolder,
    commands: [],
    gitFolders: [],
    reported: [],
    holdsTheReflog,
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The folder a Git question is refused in, when it is not the root of a checkout: the finding this repository's wrapper answers
 instead of Git's own answer.

 Every field and the sentence are built the way the wrapper builds them: the code and the message text are the policy's own
 (`package/git-policy/cli/src/native/command/rule_require_root.rs`, `resolve_require_root`), and the envelope's field order,
 `schemaVersion` first and `fix` last, is the event writer's
 (`package/git-policy/cli/src/native/policy/policy_events.rs`, `event_head` and the writer that appends `fix`). A capture of the real
 refusal is the same line with this workstation's own paths in it.

 @param folder - the folder the command was asked to run in

 @param root - the root of the checkout the folder lies inside

 @returns the one line the wrapper prints on standard error, with its own newline

 @example
 ```ts
 const refused = notAtTheRootFinding({ folder: '/repo/package/x', root: '/repo', });
 ```
 */
function notAtTheRootFinding({
  folder,
  root,
}: {
  readonly folder: string;
  readonly root: string;
},): string {
  return `${JSON.stringify({
    schemaVersion: 1,
    sequence: 0,
    type: 'finding',
    trigger: 'pre-forward',
    policyId: 'require-root',
    severity: 'error',
    code: 'require-root/not-at-root',
    message: `monochromatic-git-policy-cli: not at the root of the git repository. Repo root is ${root} but effective cwd is`
      + ` ${folder}. This rule exists because agents and humans frequently forget which directory they are in. Tip: cd to ${root}`
      + ` or pass -C ${root} before the subcommand.`,
    fix: 'none',
  },)}\n`;
}

/**
 Says whether a folder lies inside another, by whole path segments, so a folder whose name begins with the other's is not inside it.

 @param folder - the folder being looked at

 @param root - the folder it may lie inside

 @returns whether the folder is the root or lies below it

 @example
 ```ts
 isInside({ folder: '/repo/package/x', root: '/repo', }); // true
 ```
 */
function isInside({
  folder,
  root,
}: {
  readonly folder: string;
  readonly root: string;
},): boolean {
  return (folder === root) || folder.startsWith(`${root}/`,);
}

/**
 The runner one case gives the command: the wrapper's own answers from the fixture, `which` answering one interpreter, and the manager
 answering that every step succeeded.

The stand-in for Git is the wrapper where it matters to this command: a question asked below a checkout's root is refused, and a
 question asked at the root of the fixture's worktree answers that worktree's own Git directory and the one every worktree of the
 fixture shares, which is the pair the wrapper's `require-root` policy lets Git answer.

 @param fixture - the fixture the answers come from

 @returns a runner that asks this machine nothing

 @example
 ```ts
 const run = runnerFor({ fixture, });
 ```
 */
function runnerFor({ fixture, }: { readonly fixture: Fixture },) {
  return async function runOneCommand(request: {
    readonly command: string;
    readonly words: readonly string[];
    readonly folder?: string;
  },) {
    fixture.commands.push(`${request.command} ${request.words.join(' ',)}`,);
    if (request.command === 'git') {
      /**
       The folder the question was asked in, which is this process's own folder when the command named none.
       */
      const asked = request.folder ?? '';
      fixture.gitFolders.push(asked,);
      /**
       The root of the checkout the question's folder lies inside, when it lies inside one.
       */
      const root = [fixture.worktreeFolder, fixture.repository,].find(function holdsThisFolder(one,) {
        return isInside({ folder: asked, root: one, },);
      },);
      if (root === undefined) {
        return { status: 128, stdout: '', stderr: `fatal: not a git repository: ${asked}\n`, };
      }
      if (asked !== root) {
        return { status: 1, stdout: '', stderr: notAtTheRootFinding({ folder: asked, root, },), };
      }
      /**
       The Git directory this folder's checkout holds, which a worktree's differs from the directory every worktree shares.
       */
      const own = (root === fixture.worktreeFolder)
        ? join(
          fixture.repository,
          ...WORKTREE_GIT_DIRECTORY_PARTS,
        )
        : join(fixture.repository, '.git',);
      return {
        status: 0,
        stdout: request.words.includes('--absolute-git-dir',) ? `${own}\n` : `${join(fixture.repository, '.git',)}\n`,
        stderr: '',
      };
    }
    if (request.command === 'which') {
      return { status: 0, stdout: `${NODE}\n`, stderr: '', };
    }
    // The manager answers every step with success and one word per question, which a case's own assertions read off the order.
    if (request.words.includes('daemon-reload',)) {
      // No step of these two units reloads this account's service manager: a reload of it once ended this workstation's graphical
      // session (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
      throw new Error(`a step asked the account's service manager to reload: ${request.words.join(' ',)}`,);
    }
    if (request.words.includes('is-enabled',)) {
      return { status: 0, stdout: 'enabled\n', stderr: '', };
    }
    if (request.words.includes('is-active',)) {
      return { status: 0, stdout: 'active\n', stderr: '', };
    }
    if (request.words.includes('show',)) {
      return { status: 0, stdout: 'success\n', stderr: '', };
    }
    return { status: 0, stdout: '', stderr: '', };
  };
}

/**
 The words one case passes, naming the fixture's home and checkout.

 @param fixture - the fixture the words name

 @param step - the word of the three that names the step

 @returns the command line's words

 @example
 ```ts
 const words = wordsFor({ fixture, step: '--check', });
 ```
 */
function wordsFor({ fixture, step, }: { readonly fixture: Fixture; readonly step: string },): readonly string[] {
  return [step, '--home', fixture.home, '--repository', fixture.repository,];
}

/**
 The words one case passes without naming a checkout, which is the way the package's README gives the task and the only way a case
 holds the checkout the command finds for itself.

 @param fixture - the fixture the words name

 @param step - the word of the three that names the step

 @returns the command line's words

 @example
 ```ts
 const words = wordsFoundFor({ fixture, step: '--check', });
 ```
 */
function wordsFoundFor({ fixture, step, }: { readonly fixture: Fixture; readonly step: string },): readonly string[] {
  return [step, '--home', fixture.home,];
}

/**
 The text of one unit a case installed into its own home.

 @param fixture - the fixture whose home holds it

 @param unitName - the unit's name

 @returns what the installed file holds

 @throws Error when nothing was installed under that name

 @example
 ```ts
 const text = await installedUnitTextOf({ fixture, unitName: SERVICE_UNIT_NAME, });
 ```
 */
async function installedUnitTextOf({
  fixture,
  unitName,
}: {
  readonly fixture: Fixture;
  readonly unitName: string;
},): Promise<string> {
  return await readFile(
    join(
      fixture.home,
      '.config',
      'systemd',
      'user',
      unitName,
    ),
    'utf8',
  );
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: mainOfThePiPluginsRebuildUnit.name,
      children: [
        it({
          name: 'refuses a command line that names no step',
          fn: async () => {
            await using fixture = await makeFixture();
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: [],
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('--install',);
            expect((caught as Error).message,).toContain('--remove',);
            expect((caught as Error).message,).toContain('--check',);
          },
        },),
        it({
          name: 'refuses a command line that names two steps',
          fn: async () => {
            await using fixture = await makeFixture();
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: ['--install', '--check',],
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('exactly one',);
          },
        },),
        it({
          name: 'installs into the units folder the home it was given names',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await mainOfThePiPluginsRebuildUnit({
              argv: wordsFor({ fixture, step: '--install', },),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.reported.at(-1,),).toContain(join(fixture.home, '.config', 'systemd', 'user',),);
            // The enable names the path unit alone, so nothing starts the service at a login, and it asks the manager to reload
            // nothing: the manager reads the file this install just wrote, because it held nothing of the unit.
            expect(fixture.commands.at(-1,),).toBe(
              `systemctl --user --no-ask-password enable --no-reload --now ${PATH_UNIT_NAME}`,
            );
            expect(fixture.commands.some(function asksForAReload(command,) {
              return command.includes('daemon-reload',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses an install whose reflog is not there, and names the commit that writes it',
          fn: async () => {
            await using fixture = await makeFixture({ holdsTheReflog: false, },);
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: wordsFor({ fixture, step: '--install', },),
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('logs/refs/heads/main',);
            expect((caught as Error).message,).toContain('make a commit on main',);
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses an install whose checkout is a linked worktree',
          fn: async () => {
            await using fixture = await makeFixture();
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: [
                  '--install',
                  '--home',
                  fixture.home,
                  '--repository',
                  fixture.worktreeFolder,
                ],
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('linked worktree',);
          },
        },),
        it({
          name: 'refuses an install whose checkout holds no such program',
          fn: async () => {
            await using fixture = await makeFixture();
            await rm(
              join(fixture.repository, 'package', 'pi-shared', 'subagent-driver', 'src', 'refresh-the-built-files-while-main-moves.ts',),
              { force: true, },
            );
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: wordsFor({ fixture, step: '--install', },),
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('refresh-the-built-files-while-main-moves.ts is not there',);
          },
        },),
        it({
          name: 'removes the two units without asking what the interpreter is or whether the reflog is there',
          fn: async () => {
            await using fixture = await makeFixture({ holdsTheReflog: false, },);
            const exitCode = await mainOfThePiPluginsRebuildUnit({
              argv: wordsFor({ fixture, step: '--remove', },),
              run: async function runOneCommand(request: { readonly command: string; readonly words: readonly string[] },) {
                fixture.commands.push(`${request.command} ${request.words.join(' ',)}`,);
                // `which` answers nothing and git names the shared directory, which is the state after a toolchain update.
                if (request.command === 'which') {
                  return { status: 1, stdout: '', stderr: '', };
                }
                // The manager answers every question here with one word of its own, so the removal reads what it holds as nothing.
                if (request.command === 'systemctl') {
                  return { status: 0, stdout: '', stderr: '', };
                }
                return {
                  status: 0,
                  stdout: request.words.includes('--absolute-git-dir',)
                    ? `${fixture.repository}/.git\n`
                    : `${fixture.repository}/.git\n`,
                  stderr: '',
                };
              },
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.commands.some(function asksForTheInterpreter(command,) {
              return command.startsWith('which',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reports with --check that nothing is installed, and exits non-zero',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await mainOfThePiPluginsRebuildUnit({
              argv: wordsFor({ fixture, step: '--check', },),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported[0],).toContain(join(fixture.home, '.config', 'systemd', 'user',),);
            expect(fixture.reported[0],).toContain('--install',);
          },
        },),
        it({
          name: 'reports with --check that every part stands after an install at the same checkout',
          fn: async () => {
            await using fixture = await makeFixture();
            const run = runnerFor({ fixture, });
            function report(line: string,): void {
              fixture.reported.push(line,);
            }
            expect(
              await mainOfThePiPluginsRebuildUnit({ argv: wordsFor({ fixture, step: '--install', },), run, report, },),
            ).toBe(0,);
            expect(
              await mainOfThePiPluginsRebuildUnit({ argv: wordsFor({ fixture, step: '--check', },), run, report, },),
            ).toBe(0,);
            expect(fixture.reported.at(-1,),).toContain('the rebuild on a move of main stands',);
          },
        },),
        //region The checkout the command finds for itself

        it({
          name: 'finds the main checkout when its own code lies in the package folder, where mise starts a package task, and asks git only at that checkout\'s root',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await mainOfThePiPluginsRebuildUnit({
              argv: wordsFoundFor({ fixture, step: '--install', },),
              run: runnerFor({ fixture, }),
              codeFolderOf: function thePackagesSourceFolder() {
                return join(fixture.packageFolder, 'src',);
              },
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            // Every Git question was asked at the checkout's root, which is the only folder the wrapper answers in: the stand-in
            // refuses the question anywhere else with the wrapper's own finding.
            expect(fixture.gitFolders.length,).toBeGreaterThan(0,);
            expect(fixture.gitFolders.filter(function notAtTheRoot(one,) {
              return one !== fixture.repository;
            },),).toEqual([],);
            // The units name the checkout the command's own code belongs to, never the folder mise started it in.
            const installed = await installedUnitTextOf({ fixture, unitName: SERVICE_UNIT_NAME, },);
            expect(installed,).toContain(`WorkingDirectory=${fixture.repository}\n`,);
            expect(installed,).toContain(
              `ExecStart=${NODE} ${join(
                fixture.repository,
                'package',
                'pi-shared',
                'subagent-driver',
                'src',
                'refresh-the-built-files-while-main-moves.ts',
              )} --repository ${fixture.repository}\n`,
            );
          },
        },),
        it({
          name: 'finds the main checkout when its own code lies in a linked worktree of it, and names no path of that worktree',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await mainOfThePiPluginsRebuildUnit({
              argv: wordsFoundFor({ fixture, step: '--install', },),
              run: runnerFor({ fixture, }),
              codeFolderOf: function theWorktreesSourceFolder() {
                return join(
                  fixture.worktreeFolder,
                  'package',
                  'pi-shared',
                  'subagent-driver',
                  'src',
                );
              },
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            // A worktree is removed with the run that works in it, so no unit names one: the checkout the worktree belongs to is
            // what both units describe, and it is where every Git question was asked.
            expect(fixture.gitFolders.length,).toBeGreaterThan(0,);
            expect(fixture.gitFolders.filter(function notAtTheCheckoutsRoot(one,) {
              return one !== fixture.repository;
            },),).toEqual([],);
            const installed = await Promise.all([SERVICE_UNIT_NAME, PATH_UNIT_NAME,].map(async function readOne(unitName,) {
              return await installedUnitTextOf({ fixture, unitName, },);
            },),);
            expect(installed.join('',),).not.toContain(fixture.worktreeFolder,);
            expect(installed.join('',),).toContain(fixture.repository,);
          },
        },),
        it({
          name: 'refuses a start in a folder that lies in no checkout, and names the option that settles it',
          fn: async () => {
            await using fixture = await makeFixture();
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: wordsFoundFor({ fixture, step: '--check', },),
                run: runnerFor({ fixture, }),
                codeFolderOf: function noCheckoutAtAll() {
                  return scratchRoot();
                },
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('--repository',);
            expect(fixture.gitFolders,).toHaveLength(0,);
          },
        },),

        //endregion The checkout the command finds for itself
      ],
    },),
  ],
},);
