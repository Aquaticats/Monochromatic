/**
 A folder a test may make throwaway repositories in, with a home of its own, a short runtime directory and a disposer that ends
 every commit service the wrapper started in it before removing the folders.

 A fixture whose child runs the wrapper needs more than the shared Git fixture environment: the wrapper starts its service in
 `XDG_RUNTIME_DIR` and writes the journal under `HOME`, so both are the fixture's own, the runtime directory is short enough for a
 socket path, and the service is asked to leave through the wrapper's own `service stop` before the folders are removed
 (`package/git-policy/cli`, `management_service_stop.rs`).

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  realpath,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { realHomePath, } from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  type CommandOutput,
  errorCodeOf,
} from '../dist/final/node/index.mjs';
import {
  GIT_ENVIRONMENT,
  execFileAsync,
  fixtureGit,
  runProgram,
} from './git-of-a-throwaway-repository-fixture.ts';

/**
 The folders the search for a fixture's repositories does not enter: a Git directory belongs to the worktree that has it, and
 this package's fixtures never put a repository inside a dependency folder.
 */
const SKIPPED_FOLDER_NAMES: ReadonlySet<string> = new Set<string>([
  '.git',
  'node_modules',
]);

/**
 The command a wrapper runs to ask one worktree's commit service to leave, with `service stop` in the words as
 `management_service_stop.rs` names it.
 */
const SERVICE_STOP_WORDS: readonly string[] = [
  'monochromatic-git-policy-cli',
  'service',
  'stop',
];

/**
 The mode of a fixture's own folders, so only this account reads its home and runtime directory.
 */
const FIXTURE_FOLDER_MODE = 0o700;

/**
 What a failed command printed to its standard error, or empty text when it reported none.

 @param failure - what the command threw

 @returns that text, or empty text when it was not one

 @example
 ```ts
 const stderr = stderrOfFailure(caught);
 ```
 */
function stderrOfFailure(failure: unknown,): string {
  if (((typeof failure) !== 'object') || (failure === null)) {
    return '';
  }
  /**
   What the failure holds under its standard error name, which is only a text when it reported one.
   */
  const value: unknown = Reflect.get(
    failure,
    'stderr',
  );
  return ((typeof value) === 'string') ? value : '';
}

/**
 What one Git question of a fixture asks: its words, the folder, and any variable on top of the fixture's own.
 */
export type FixtureGitRequest = {
  /**
   Git's own words.
   */
  readonly words: readonly string[];

  /**
   The folder git is asked from.
   */
  readonly folder: string;

  /**
   Variables set on top of the fixture's, such as `GIT_DIR`.
   */
  readonly environment?: Readonly<Record<string, string>>;
};

/**
 A folder a test may make throwaway repositories in, with a home, a short runtime directory and a disposer that ends every commit
 service the wrapper started in it before removing the folders.
 */
export type ThrowawayGitFolder = {
  /**
   The folder every repository of the test lies in, whose symbolic links are resolved.
   */
  readonly path: string;

  /**
   The home folder the fixture's children are given, which holds the commit service's journal when a wrapper command starts one.
   */
  readonly home: string;

  /**
   The runtime folder the fixture's children are given, short enough for a socket path, which holds the commit service's socket and
   its note.
   */
  readonly runtimeDirectory: string;

  /**
   The variables a child of the fixture is given: its own home and runtime directory, and no session bus address.
   */
  readonly environment: NodeJS.ProcessEnv;

  /**
   Asks the standing Git a question with the fixture's own home, runtime directory and no session bus address.
   */
  readonly git: (request: FixtureGitRequest) => Promise<CommandOutput>;

  /**
   Asks the `git` on this process's `PATH`, which on this machine is the wrapper, with the fixture's own home, runtime directory
   and no session bus address.
   */
  readonly wrapperGit: (request: FixtureGitRequest) => Promise<CommandOutput>;

  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Reads the entries of a folder, answering none for a folder that is not there.

 @param folder - the folder to read

 @returns its entries, or none when it is gone

 @example
 ```ts
 const entries = await entriesOrNothingIn('/fixture/home');
 ```
 */
async function entriesOrNothingIn({ folder, }: { readonly folder: string },): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      folder,
      { withFileTypes: true, },
    );
  }
  catch (caught) {
    if (errorCodeOf(caught,) === 'ENOENT') {
      return [];
    }
    throw caught;
  }
}

/**
 Finds every folder under a fixture root that is a working tree or a bare repository, without following a symbolic link.

 @param root - the fixture's folder

 @returns the repository folders, in sorted order

 @example
 ```ts
 const repositories = await repositoryFoldersIn({ root: '/fixture' });
 ```
 */
async function repositoryFoldersIn({ root, }: { readonly root: string },): Promise<readonly string[]> {
  /**
   The folders still to read, which this walks in one flat loop rather than recursively.
   */
  const pending: string[] = [root,];
  /**
   Every repository folder found so far.
   */
  const found: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each folder read decides which folders are read next, so the walk is one flat loop rather than a recursion */
  while (pending.length > 0) {
    /**
     The next folder to read.
     */
    const folder = pending.pop();
    if (folder === undefined) {
      break;
    }
    /**
     What the folder holds.
     */
    const entries = await entriesOrNothingIn({ folder, },);
    /**
     The names of its entries, which say whether it is a repository without running Git.
     */
    const names = new Set(entries.map(function nameOf(entry,) {
      return entry.name;
    },),);
    /**
     Whether the folder is a working tree or a bare repository, read from the names of its entries.
     */
    const isRepository = names.has('.git')
      || (names.has('HEAD')
        && names.has('objects')
        && names.has('refs'));
    if (isRepository) {
      found.push(folder,);
    }
    for (const entry of entries) {
      if (entry.isDirectory() && (!SKIPPED_FOLDER_NAMES.has(entry.name))) {
        pending.push(join(
          folder,
          entry.name,
        ),);
      }
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  found.sort();
  return found;
}

/**
 Asks the wrapper to end the commit service of one repository folder, with the fixture's own home and runtime directory.

 @param folder - the repository folder the wrapper resolves the worktree from

 @param environment - the fixture's environment, with the wrapper's directory on `PATH`

 @throws Error when the wrapper refuses to stop a service, naming what it printed

 @example
 ```ts
 await stopCommitServiceOf({ folder: '/fixture/checkout', environment: fixture.environment, });
 ```
 */
async function stopCommitServiceOf({
  folder,
  environment,
}: {
  readonly folder: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<void> {
  try {
    await execFileAsync(
      'git',
      [...SERVICE_STOP_WORDS,],
      {
        cwd: folder,
        env: environment,
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
  }
  catch (caught) {
    /**
     What the wrapper printed when it refused, when the failure carries it.
     */
    const printed = stderrOfFailure(caught,);
    throw new Error(
      `the wrapper could not stop the commit service of ${folder}: ${(printed === '') ? String(caught,) : printed}`,
      { cause: caught, },
    );
  }
}

/**
 Makes one fixture folder of its own under the test harness's scratch root, with a home of its own, a short runtime directory
 under `${HOME}/temp/agent`, and a disposer that ends every commit service the wrapper started in it and removes both folders.

 The runtime directory is short because a unix socket's path holds about a hundred and eight bytes
 (`package/git-policy/cli`, `service_instance.rs`, `SOCKET_ADDRESS_BYTES`): a runtime directory under the test scratch root is
 longer than that, so the service would bind an abstract name with no socket file and no note beside it.

 @param prefix - the prefix of the fixture folder's name, so a reader of the scratch root knows what made it

 @returns the folder, its environment, its Git runners and its disposer

 @example
 ```ts
 await using fixture = await makeThrowawayGitFolder({ prefix: 'pi-git-layout-', });
 ```
 */
export async function makeThrowawayGitFolder({
  prefix,
}: {
  readonly prefix: string;
}): Promise<ThrowawayGitFolder> {
  /**
   The folder every repository of the test lies in, with symbolic links resolved so Git's answers and this package's compare equal.
   */
  const path = await realpath(
    await mkdtemp(
      join(
        scratchRoot(),
        prefix,
      ),
    ),
  );
  /**
   The fixture's own home, which holds the commit service's journal when a wrapper command starts one.
   */
  const home = join(
    path,
    'home',
  );
  /**
   The search path this process's environment names.
   */
  const { PATH: pathOfThisProcess, } = process.env;
  /**
   The folder every short runtime directory is made in, in the real home so its path stays short enough for a socket when the
   empty home's own path is longer.
   */
  const agentScratch = realHomePath('temp/agent',);
  await mkdir(
    agentScratch,
    {
      recursive: true,
      mode: FIXTURE_FOLDER_MODE,
    },
  );
  /**
   The fixture's own runtime directory, short enough for a socket path under it.
   */
  const runtimeDirectory = await mkdtemp(join(
    agentScratch,
    's',
  ),);
  await chmod(
    runtimeDirectory,
    FIXTURE_FOLDER_MODE,
  );
  await mkdir(
    home,
    {
      recursive: true,
      mode: FIXTURE_FOLDER_MODE,
    },
  );
  /**
   The variables a Git command of the fixture is given: its own home and runtime directory, and no session bus address, which a
   spawner leaves out when its value is undefined.
   */
  const sharedEnvironment: NodeJS.ProcessEnv = {
    ...fixtureGitEnvironment({ runtimeDirectory, },),
    ...GIT_ENVIRONMENT,
    HOME: home,
    // The empty home gives this process a state folder outside the fixture's home, where the commit service's journal goes.
    XDG_STATE_HOME: join(
      home,
      '.local',
      'state',
    ),
  };
  /**
   The shared environment with every undefined variable left out, ready to pass to `fixtureGit`.
   */
  const gitEnvironment: Record<string, string> = {};
  for (const name of Object.keys(sharedEnvironment,)) {
    /**
     The variable's value, which a spawner leaves out when it is undefined.
     */
    const value = sharedEnvironment[name];
    if (value !== undefined) {
      gitEnvironment[name] = value;
    }
  }
  /**
   The variables a child of the fixture is given.
   */
  const environment: NodeJS.ProcessEnv = {
    ...gitEnvironment,
  };
  /**
   What runs the wrapper's `service stop`: the same home and runtime directory, with this process's `PATH` so plain `git` is the
   wrapper the fixture's commits ran through.
   */
  const serviceEnvironment: NodeJS.ProcessEnv = {
    ...environment,
    PATH: pathOfThisProcess ?? '',
  };
  return {
    path,
    home,
    runtimeDirectory,
    environment,
    async git(request,): Promise<CommandOutput> {
      return await fixtureGit({
        ...request,
        environment: {
          ...gitEnvironment,
          ...request.environment,
        },
      },);
    },
    async wrapperGit(request,): Promise<CommandOutput> {
      return await runProgram({
        program: 'git',
        words: request.words,
        folder: request.folder,
        environment: {
          ...environment,
          ...request.environment,
          PATH: pathOfThisProcess ?? '',
        },
      },);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      /**
       What the fixture's runtime directory holds, which says whether a wrapper command wrote anything there.
       */
      const entries = await entriesOrNothingIn({ folder: runtimeDirectory, },);
      if (entries.length > 0) {
        /**
         Every repository of the fixture, whose commit service may still run.
         */
        const repositories = await repositoryFoldersIn({ root: path, },);
        /* oxlint-disable eslint/no-await-in-loop -- one repository's stop runs after the last, so no two stops race over one service's runtime directory */
        for (const folder of repositories) {
          await stopCommitServiceOf({
            folder,
            environment: serviceEnvironment,
          },);
        }
        /* oxlint-enable eslint/no-await-in-loop */
      }
      // The service goes first: it writes into the fixture's home, so a removal that ran beside a running service would leave the
      // home standing again. The removal retries for the reason `makeFolder` in the Git folders test did: a notice can land while
      // the tree goes.
      await rm(
        path,
        {
          recursive: true,
          force: true,
          maxRetries: 5,
          retryDelay: 200,
        },
      );
      await rm(
        runtimeDirectory,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
