/**
 Controls that Pants keeps the per-run folders it writes under its work directory outside the checkout,
 gives each linked worktree its own work directory, and lets two runs at once finish and record each run.
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  existsSync,
} from 'node:fs';
import {
  lstat,
  mkdir,
  readFile,
  readdir,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  dirname,
  join,
  sep,
} from 'node:path';
import {
  text,
} from 'node:stream/consumers';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Constants

/**
 Bound of one Pants run in these tests.
 */
const PANTS_DEADLINE_MS = 120_000;

/**
 Bound of the fixture repository setup and both worktree Pants runs.
 */
const LINKED_WORKTREE_DEADLINE_MS = PANTS_DEADLINE_MS * 2;

/**
 Number of Pants run folders one run writes.
 */
const ONE_RUN_FOLDER = 1;

/**
 Number of Pants run folders two runs write.
 */
const TWO_RUN_FOLDERS = 2;

/**
 Exit status of a successful command.
 */
const SUCCESS_STATUS = 0;

/**
 Relative path of the checkout's work directory link.
 */
const WORKDIR_PATH = join('.pants.d', 'workdir',);

/**
 Name of Pants's per-run tracker folder inside the work directory.
 */
const RUN_TRACKER_FOLDER = 'run-tracker';

/**
 Prefix of the folder Pants creates for one run.
 */
const PANTS_RUN_PREFIX = 'pants_run_';

/**
 Cache folders the Pants launcher extracts and reuses, linked into each disposable home.
 */
const LAUNCHER_CACHE_FOLDERS = ['nce', 'pex',] as const;

//endregion Constants

//region Fixtures

/**
 Find the repository root from a starting directory.

 @param start - directory inside the repository

 @returns absolute repository root
 */
function findMonorepoRoot(start: string,): string {
  /**
   Current directory while walking to the root.
   */
  let current = start;
  while (!existsSync(join(current, 'pants.toml',),)) {
    /**
     Parent directory, equal to current at the filesystem root.
     */
    const parent = dirname(current,);
    if (parent === current) {
      return start;
    }
    current = parent;
  }
  return current;
}

/**
 Create a disposable home with the launcher caches linked to the real ones.

 @param home - disposable home folder

 @param realHome - home folder whose extracted launcher caches are reused
 */
async function makeDisposableHome(home: string, realHome: string,): Promise<void> {
  /**
   Cache folder of the disposable home.
   */
  const cacheFolder = join(home, '.cache',);
  await mkdir(cacheFolder, { recursive: true, },);
  await Promise.all(LAUNCHER_CACHE_FOLDERS.map(async function linkLauncherCache(folder: string,) {
    /**
     Existing cache folder of the real home.
     */
    const source = join(realHome, '.cache', folder,);
    if (existsSync(source,)) {
      await symlink(source, join(cacheFolder, folder,),);
    }
  },),);
}

/**
 Write a minimal Pants checkout whose config is the repository's own pants.toml.

 @param checkout - checkout folder

 @param repositoryRoot - repository holding the config under test
 */
async function writeCheckout(checkout: string, repositoryRoot: string,): Promise<void> {
  await mkdir(checkout, { recursive: true, },);
  /**
   Repository config copied into the fixture checkout.
   */
  const pantsConfig = await readFile(join(repositoryRoot, 'pants.toml',), 'utf8',);
  await Promise.all([
    writeFile(join(checkout, 'pants.toml',), pantsConfig, 'utf8',),
    writeFile(
      join(checkout, 'BUILD',),
      'experimental_workspace_environment(name="workspace")\n',
      'utf8',
    ),
  ],);
}

/**
 Run Pants once with no daemon and read how it ended.

 @param options - checkout, disposable home, store folder and extra arguments

 @returns exit status, standard output and standard error
 */
async function runPants({
  checkout,
  home,
  store,
  args = ['list', '::',],
}: {
  readonly checkout: string;
  readonly home: string;
  readonly store: string;
  readonly args?: readonly string[];
},): Promise<{
  readonly status: unknown;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   Started Pants process.
   */
  const child = spawn(
    'pants',
    ['--no-pantsd', `--local-store-dir=${store}`, ...args,],
    {
      cwd: checkout,
      env: {
        ...process.env,
        HOME: home,
      },
      stdio: ['ignore', 'pipe', 'pipe',],
      timeout: PANTS_DEADLINE_MS,
    },
  );
  /**
   Close event of the process.
   */
  const closed: Promise<readonly unknown[]> = once(child, 'close',);
  /**
   Both streams read while the process runs and its exit status.
   */
  const [stdout, stderr, [status,],] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    closed,
  ],);
  return {
    status,
    stdout,
    stderr,
  };
}

/**
 Run Git once in a fixture checkout and read how it ended.

 @param options - working folder and Git arguments

 @returns exit status, standard output and standard error
 */
async function runGit({
  cwd,
  args,
}: {
  readonly cwd: string;
  readonly args: readonly string[];
},): Promise<{
  readonly status: unknown;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   Started Git process.
   */
  const child = spawn('/usr/bin/git', args, {
    cwd,
    env: process.env,
    stdio: ['ignore', 'pipe', 'pipe',],
    timeout: PANTS_DEADLINE_MS,
  },);
  /**
   Close event of the process.
   */
  const closed: Promise<readonly unknown[]> = once(child, 'close',);
  /**
   Both streams read while the process runs and its exit status.
   */
  const [stdout, stderr, [status,],] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    closed,
  ],);
  return {
    status,
    stdout,
    stderr,
  };
}

/**
 Read the physical work directory a checkout links to and its run folders.

 @param checkout - checkout folder

 @returns resolved work directory and names of its Pants run folders
 */
async function readWorkdirAndRunFolders(checkout: string,): Promise<{
  readonly workdir: string;
  readonly runFolders: readonly string[];
}> {
  /**
   Checkout path of the work directory.
   */
  const linkPath = join(checkout, WORKDIR_PATH,);
  /**
   Resolved physical work directory.
   */
  const workdir = await realpath(linkPath,);
  /**
   Entries of its run tracker folder.
   */
  const entries = await readdir(join(workdir, RUN_TRACKER_FOLDER,),);
  return {
    workdir,
    runFolders: entries.filter(function isRunFolder(name: string,): boolean {
      return name.startsWith(PANTS_RUN_PREFIX,);
    },).toSorted(),
  };
}

/**
 Check that one checkout links its work directory outside itself.

 @param options - checkout, disposable home and expected number of run folders

 @returns resolved physical work directory
 */
async function expectWorkdirOutsideCheckout({
  checkout,
  home,
  runFolders,
}: {
  readonly checkout: string;
  readonly home: string;
  readonly runFolders: number;
},): Promise<string> {
  /**
   Checkout path of the work directory.
   */
  const linkPath = join(checkout, WORKDIR_PATH,);
  /**
   Status of that path.
   */
  const linkStatus = await lstat(linkPath,);
  expect(linkStatus.isSymbolicLink(),).toBe(true,);
  /**
   Physical work directory and run folders.
   */
  const { workdir, runFolders: foundRunFolders, } = await readWorkdirAndRunFolders(checkout,);
  expect(workdir.startsWith(join(home, '.cache', 'pants', 'workdirs',) + sep,),).toBe(true,);
  expect(workdir.startsWith(checkout + sep,),).toBe(false,);
  expect(foundRunFolders,).toHaveLength(runFolders,);
  for (const runFolder of foundRunFolders) {
    /**
     Log file the run tracker wrote for this run.
     */
    const logsPath = join(workdir, RUN_TRACKER_FOLDER, runFolder, 'logs',);
    expect(existsSync(logsPath,),).toBe(true,);
  }
  return workdir;
}

/**
 Require a command to have succeeded and name its streams when it did not.

 @param result - exit status and streams of one Pants run

 @param label - what the run was
 */
function expectSuccess(
  result: {
    readonly status: unknown;
    readonly stdout: string;
    readonly stderr: string;
  },
  label: string,
): void {
  if (result.status !== SUCCESS_STATUS) {
    throw new Error(`${label} ended with ${String(result.status,)}: ${result.stderr}\n${result.stdout}`,);
  }
  expect(result.status,).toBe(SUCCESS_STATUS,);
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'a Pants run with --no-pantsd',
      children: [
        it({
          name: 'keeps its run folder in the work directory outside the checkout',
          fn: async () => {
            /**
             Repository root holding the config under test.
             */
            const repositoryRoot = findMonorepoRoot(process.cwd(),);
            await using directory = await usingTempDirectory({ prefix: 'pants-run-folders-outside-', },);
            /**
             Disposable home for this test.
             */
            const home = join(directory.path, 'home',);
            /**
             Fixture checkout.
             */
            const checkout = join(directory.path, 'checkout',);
            /**
             Fixture local store.
             */
            const store = join(directory.path, 'store',);
            await makeDisposableHome(home, homedir(),);
            await writeCheckout(checkout, repositoryRoot,);
            /**
             Result of the Pants run.
             */
            const result = await runPants({
              checkout,
              home,
              store,
            },);
            expectSuccess(result, 'the no-daemon run',);
            await expectWorkdirOutsideCheckout({
              checkout,
              home,
              runFolders: ONE_RUN_FOLDER,
            },);
          },
          timeout: PANTS_DEADLINE_MS,
        },),
      ],
    },),
    describe({
      name: 'two Pants runs at once',
      children: [
        it({
          name: 'both finish and each writes its own run folder outside the checkout',
          fn: async () => {
            /**
             Repository root holding the config under test.
             */
            const repositoryRoot = findMonorepoRoot(process.cwd(),);
            await using directory = await usingTempDirectory({ prefix: 'pants-two-runs-', },);
            /**
             Disposable home for this test.
             */
            const home = join(directory.path, 'home',);
            /**
             Fixture checkout.
             */
            const checkout = join(directory.path, 'checkout',);
            /**
             Fixture local store.
             */
            const store = join(directory.path, 'store',);
            await makeDisposableHome(home, homedir(),);
            await writeCheckout(checkout, repositoryRoot,);
            /**
             Results of both concurrent Pants runs.
             */
            const results = await Promise.all([
              runPants({ checkout, home, store, },),
              runPants({ checkout, home, store, },),
            ],);
            expectSuccess(results[0], 'the first concurrent run',);
            expectSuccess(results[1], 'the second concurrent run',);
            const { runFolders, } = await readWorkdirAndRunFolders(checkout,);
            const workdir = await expectWorkdirOutsideCheckout({
              checkout,
              home,
              runFolders: TWO_RUN_FOLDERS,
            },);
            /**
             Resolved path of the checkout's work directory link.
             */
            const linkedWorkdir = await realpath(join(checkout, WORKDIR_PATH,),);
            expect(workdir,).toBe(linkedWorkdir,);
            expect(new Set(runFolders,).size,).toBe(TWO_RUN_FOLDERS,);
          },
          timeout: PANTS_DEADLINE_MS,
        },),
      ],
    },),
    describe({
      name: 'a run in a linked worktree',
      children: [
        it({
          name: 'gives the linked worktree a separate work directory outside both checkouts',
          fn: async () => {
            /**
             Repository root holding the config under test.
             */
            const repositoryRoot = findMonorepoRoot(process.cwd(),);
            await using directory = await usingTempDirectory({ prefix: 'pants-linked-worktree-', },);
            /**
             Disposable home shared by both checkouts.
             */
            const home = join(directory.path, 'home',);
            /**
             Main checkout of the fixture repository.
             */
            const mainCheckout = join(directory.path, 'main',);
            /**
             Linked worktree of the fixture repository.
             */
            const linkedCheckout = join(directory.path, 'linked',);
            /**
             Fixture local store.
             */
            const store = join(directory.path, 'store',);
            await makeDisposableHome(home, homedir(),);
            await writeCheckout(mainCheckout, repositoryRoot,);
            /**
             Result of initializing the fixture repository.
             */
            const initialized = await runGit({ cwd: mainCheckout, args: ['init',], },);
            expectSuccess(initialized, 'git init',);
            /**
             Result of staging the fixture files.
             */
            const staged = await runGit({ cwd: mainCheckout, args: ['add', 'pants.toml', 'BUILD',], },);
            expectSuccess(staged, 'git add',);
            /**
             Result of committing the fixture files.
             */
            const committed = await runGit({
              cwd: mainCheckout,
              args: [
                '-c',
                'user.name=Pants Run Folder Test',
                '-c',
                'user.email=pants-run-folder-test@example.invalid',
                'commit',
                '--message',
                'fixture',
              ],
            },);
            expectSuccess(committed, 'git commit',);
            /**
             Result of adding the linked worktree.
             */
            const added = await runGit({
              cwd: mainCheckout,
              args: ['worktree', 'add', '--detach', linkedCheckout, 'HEAD',],
            },);
            expectSuccess(added, 'git worktree add',);
            /**
             Result of Pants in the main checkout.
             */
            const mainResult = await runPants({
              checkout: mainCheckout,
              home,
              store,
            },);
            /**
             Result of Pants in the linked worktree.
             */
            const linkedResult = await runPants({
              checkout: linkedCheckout,
              home,
              store,
            },);
            expectSuccess(mainResult, 'the run in the main checkout',);
            expectSuccess(linkedResult, 'the run in the linked worktree',);
            /**
             Physical work directory of the main checkout.
             */
            const mainWorkdir = await expectWorkdirOutsideCheckout({
              checkout: mainCheckout,
              home,
              runFolders: ONE_RUN_FOLDER,
            },);
            /**
             Physical work directory of the linked worktree.
             */
            const linkedWorkdir = await expectWorkdirOutsideCheckout({
              checkout: linkedCheckout,
              home,
              runFolders: ONE_RUN_FOLDER,
            },);
            expect(mainWorkdir,).not.toBe(linkedWorkdir,);
          },
          timeout: LINKED_WORKTREE_DEADLINE_MS,
        },),
      ],
    },),
  ],
},);
